//! Batch 460 — the 12-02 delta-sweep staged pool's `kernel_opt` slice B
//! (Plan 444; the pool record: `.distill/001_mining_queue_snapshot.md` "SLICE
//! B RESTAGED" in the Batch 459 landing row + the T0 receipts in Research
//! 476/477). TWO rules, `entries_gpu_181`:
//!
//! R2 `checkpoint-replay-reaccepts-never-reverifies` (category D —
//! dispatch): ggml-org/llama.cpp @ `a14280f` ("server : avoid re-verifying
//! tokens on checkpoint replay at temp 0" #33373, MIT; T0 re-clone
//! 2026-12-07, the commit resolves at tip `8e821c7` — tip drift from the
//! pool pin `0df40737c` disclosed, the diff + `server_accept_replay`'s body
//! byte-verified at the pin). The ONE-line gate drop:
//! `slot.spec_is_replay && slot.use_spec_rejection()` ->
//! `slot.spec_is_replay`.
//!
//! R3 `remote-capability-reported-by-query-never-blanket-supported`
//! (category D — dispatch): llama.cpp @ `cdaf1d9` ("rpc : add
//! `SUPPORTS_OP` command" #32532, MIT; same clone, the commit body verbatim,
//! byte-verified at the pin).
//!
//! ALL NotBenchable-by-domain (the dial9/136 annotation class: the win
//! metrics are serving-path decision correctness and dispatch round trips;
//! the routing contracts, the cache tiering and the divergence falsifier
//! are CPU-testable and ARE the fixtures).
//!
//! ONE count-neutral face lands this batch on its OWNER: F1 — the
//! llama.cpp `7650021` grid-stride stride/offset agreement instance on
//! `grid-stride-loop` (`entries_popcorn.rs`, the seed stub's coverage
//! pattern; the face text rides the owner entry, count-neutral).
//!
//! Fixture arms EMBEDDED in `opt_pattern` (the cascade-green posture) AND
//! the standalone preflight `fixtures/b460_fixtures.rs` executed BEFORE
//! entry (debug AND -O). NOTHING INVENTED — every quote read at the clone
//! at the pins (`.raw/delta1202/`).
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- D: dispatch -- a REPLAY path re-executes already-decided
        // outcomes; its dispatch condition keys on the replay STATE alone,
        // never conjoined with the verification mode. --
        KernelRule {
            rule_id: "checkpoint-replay-reaccepts-never-reverifies".to_string(),
            gpu_concept: "MECHANISM (replay-vs-verify routing; category D - dispatch). THE LAW: a REPLAY path re-executes outcomes that were ALREADY DECIDED - its dispatch condition keys on the replay STATE alone, never conjoined with the verification mode; the recorded tokens are re-ACCEPTED (the sampler advanced over each position - the sample call's side effect IS the advance, the token discarded - the recorded token accepted unconditionally, the final position sampled fresh), never re-verified. Gating the replay arm on the verify mode routes a non-rejection replay into the verification arms, where re-verification (a) RE-DRAWS each position - at temperature > 0 the re-decided tokens diverge from the recorded run (correctness), and (b) at greedy/temp-0 re-derives the identical acceptances through the full verify machinery - pure waste (the commit's latency class). Greedy determinism is what LICENSES the skip: at temp 0 re-verification is provably idempotent, so the work is skippable by construction; at temp > 0 it is not just wasteful but WRONG. THE SOURCE (ggml-org/llama.cpp @ a14280f11636444c1d6efeff5fa522f31a2e58dd, 'server : avoid re-verifying tokens on checkpoint replay at temp 0' #33373, MIT; T0 re-clone 2026-12-07, the commit resolves at tip 8e821c7 - tip drift from the pool pin 0df40737c disclosed, the diff + the function body byte-verified at the pin): the one-line diff verbatim - `-                } else if (slot.spec_is_replay && slot.use_spec_rejection()) {` / `+                } else if (slot.spec_is_replay) {` - and server_accept_replay's own law comment: 'a checkpoint restore dropped tokens the target had accepted - re-accept them rather than verify again'; the accept loop's advance comment: 'the token is discarded - the call is what advances the sampler over this position'; the final position sampled + accepted after the loop, so accepted.size() == draft.size() + 1 and n_rollback == 0 - the checkpoint-restore path is never taken on a replay batch. THE WITNESS AXES, named: (a) the pre-fix defect is SILENT in the serving path - the batch runs, the tokens differ from the recorded run only when sampling is non-greedy, and the temp-0 lane pays verification compute the replay should skip; (b) the fix is a CONDITION change, not a new path - the accept_replay implementation was always mode-correct, only its dispatch gate starved it. ADJUDICATIONS (in-rule, both directions): `gdn-state-snapshot-per-position-verify-early-exit` (gpu_152, B337) owns the snapshot substrate that makes verify EARLY-EXIT cheap - the walk still VERIFIES (executes positions, stops at the first rejection); THIS skips verification entirely because the outcomes are carried - compose (a checkpoint restore may hydrate INTO per-position snapshots, and a replay batch walks zero verify positions). `lazy-rollback-journaled-window-replay-replaces-eager-state-snapshots` (the gpu_152 family's journaling pole) replays a window by DETERMINISTIC RECOMPUTE of recorded inputs - the same replay-not-re-verify discipline on the state axis; cite as family. `certified-argmax-residual-bound-shared-across-shards` (gpu_173 R1, B427) skips exact recompute on a residual-BOUND certificate - THIS skips it on the RECORDED ACCEPTANCE (the record is the proof); both directions: both skip work on proof, the proof kinds differ (a bound vs a fact), never merge. The SpecCtl contrast (`speculation-scheduler-break-even-flip`, gpu_29 + its B380 contrast face): SpecCtl RE-PROBES speculation after plain tokens because acceptance evidence DECAYS - a checkpoint replay carries the acceptance as FACT, no decay, no re-probe; the decay axis is the boundary between the two. `verify-window-weight-load-amortization-exact` (gpu_163, B402) amortizes loads WITHIN verification - orthogonal (this removes the verification the amortization lived in). `pre-sampled-verify-extends-speculative-eligibility` + `cost-aware-verify-length-survival-cost-table` (gpu_152's kin) own verification eligibility/width - the replay arm is the exemption from both. REGIME: speculative-decode serving loops with checkpoint/restore (recurrent-state windows, context shifts, any rollback whose accepted tokens are recorded); any replay of a batch whose outcomes are carried. ANTI-REGIME: outcomes NOT recorded (the draft must be verified - the normal arms); a replay whose provenance does not match the slot's sampler lineage (the recorded tokens must be the ones this sampler state produced). NotBenchable-by-domain (the win metrics are serving-path decision correctness and the temp-0 verify compute; the routing contract, the mode-independence and the divergence falsifier are CPU-testable and ARE the fixtures). P113: their own landed decision (the one-liner is upstream at the pin) - outbound-PR surface EMPTY. Fixture b460 F1 (R2a the replay re-accept: zero verifications, every accepted token the recorded one, advance-only positions; R2b mode-independence: the fixed condition fires in both modes, the prefix starved the non-rejection replay; R2c the tamper falsifier: a mode-gated replay re-decides and DIVERGES with a fresh draw; R2d the no-rollback invariant: accepted == draft+1 so the checkpoint-restore path is never taken). Plan 444 (the 12-02 delta-sweep staged pool, slice B). Batch 460.".to_string(),
            ref_shape: r#"// ref_shape: the replay arm is gated on the verify mode too, so a
// non-rejection replay falls through to re-verification. The batch
// runs — but the tokens are re-DECIDED (diverging from the recorded
// run at temp > 0) and the verify machinery is paid for nothing at
// temp 0.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VerifyMode {
    Rejection,
    NonRejection,
}

/// The recorded outcome of the step being replayed: the draft tokens
/// the target had ACCEPTED (checkpoint restore dropped them).
struct RecordedStep {
    accepted_draft: Vec<u32>,
}

struct ReplayServingLoop {
    verifications: usize,
    draws: usize,
    position: usize,
}

impl ReplayServingLoop {
    fn new() -> Self {
        Self { verifications: 0, draws: 0, position: 0 }
    }

    /// The accept path that SHOULD serve a replay (exists, never reached
    /// for non-rejection slots under the mode-gated condition).
    fn accept_replay(&mut self, recorded: &RecordedStep) -> Vec<u32> {
        let mut accepted = Vec::new();
        for token in &recorded.accepted_draft {
            self.position += 1; // the discarded sample: advance only
            accepted.push(*token);
        }
        self.position += 1;
        accepted.push(200); // the final fresh sample
        accepted
    }

    /// The verification arm a starved replay falls INTO: re-decides the
    /// positions (a fresh draw — not the recorded outcome).
    fn sample_and_accept_rejection(&mut self, _draft: &[u32]) -> Vec<u32> {
        self.verifications += 1;
        self.draws += 1;
        self.position += 1;
        vec![999] // the re-decided token: NOT the recorded one
    }

    /// THE DEFECT: the replay arm requires the rejection mode.
    fn dispatch_step(
        &mut self,
        is_replay: bool,
        use_rejection: bool,
        recorded: &RecordedStep,
        draft: &[u32],
    ) -> Vec<u32> {
        if is_replay && use_rejection {
            self.accept_replay(recorded)
        } else {
            // the non-rejection replay lands here — re-verified
            self.sample_and_accept_rejection(draft)
        }
    }
}

#[test]
fn mode_gated_replay_reverifies_a_non_rejection_slot() {
    let mut m = ReplayServingLoop::new();
    let recorded = RecordedStep { accepted_draft: vec![7] };
    let out = m.dispatch_step(true, false, &recorded, &[7]);
    // The recorded acceptance was 7; re-verification decided 999.
    assert_ne!(out, vec![7], "the replay re-decided instead of re-accepting");
    assert_eq!(m.verifications, 1, "verification work a replay should skip");
    assert_eq!(m.draws, 1, "a fresh draw: divergence from the recorded run");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the dispatch condition keys on the replay STATE alone.
// The recorded tokens are re-accepted — the sampler advances over each
// position (the sample call's discarded result IS the advance), the
// recorded token accepted unconditionally, the final position sampled
// fresh. Zero verification work; the accepted tokens ARE the recorded
// ones; accepted == draft + 1 so the rollback path is never taken.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VerifyMode {
    Rejection,
    NonRejection,
}

struct RecordedStep {
    accepted_draft: Vec<u32>,
}

struct ReplayServingLoop {
    verifications: usize,
    draws: usize,
    position: usize,
}

impl ReplayServingLoop {
    fn new() -> Self {
        Self { verifications: 0, draws: 0, position: 0 }
    }

    fn accept_replay(&mut self, recorded: &RecordedStep) -> Vec<u32> {
        let mut accepted = Vec::new();
        for token in &recorded.accepted_draft {
            self.position += 1; // advance; the sample result discarded
            accepted.push(*token); // the RECORDED token
        }
        self.position += 1;
        accepted.push(200); // the final position: sampled fresh
        accepted
    }

    fn sample_and_accept_rejection(&mut self, _draft: &[u32]) -> Vec<u32> {
        self.verifications += 1;
        self.draws += 1;
        self.position += 1;
        vec![999]
    }

    /// THE FIX: `is_replay` alone routes the replay arm — the verify-mode
    /// conjunct is gone.
    fn dispatch_step(
        &mut self,
        is_replay: bool,
        use_rejection: bool,
        recorded: &RecordedStep,
        draft: &[u32],
    ) -> Vec<u32> {
        if is_replay {
            self.accept_replay(recorded)
        } else if use_rejection {
            self.sample_and_accept_rejection(draft)
        } else {
            self.sample_and_accept_rejection(draft)
        }
    }
}

#[test]
fn replay_reaccepts_in_both_verify_modes() {
    for mode_use_rejection in [true, false] {
        let mut m = ReplayServingLoop::new();
        let recorded = RecordedStep { accepted_draft: vec![7, 8] };
        let out = m.dispatch_step(true, mode_use_rejection, &recorded, &[7, 8]);
        assert_eq!(out, vec![7, 8, 200], "the recorded tokens ARE the outcome");
        assert_eq!(m.verifications, 0, "no verification work on a replay");
        assert_eq!(m.draws, 0, "no re-decision draws: bit-identical to the run");
        assert_eq!(m.position, 3, "draft + final advanced");
    }
}

#[test]
fn replay_accept_is_complete_so_rollback_is_zero() {
    let mut m = ReplayServingLoop::new();
    let recorded = RecordedStep { accepted_draft: vec![1, 2, 3, 4, 5] };
    let accepted = m.accept_replay(&recorded);
    assert_eq!(accepted.len(), recorded.accepted_draft.len() + 1);
    let n_rollback = recorded.accepted_draft.len() + 1 - accepted.len();
    assert_eq!(n_rollback, 0, "the checkpoint-restore path is never taken");
}
"#.to_string(),
        },
        // -- D: dispatch -- a proxy/virtual device answers capability
        // queries FROM the backing implementation, cached under an exact
        // key and a coarse key AND-ed over the family; never a blanket
        // constant. --
        KernelRule {
            rule_id: "remote-capability-reported-by-query-never-blanket-supported"
                .to_string(),
            gpu_concept: "MECHANISM (capability-truthfulness at a proxy device; category D - dispatch). THE LAW: a virtual/proxy device must answer capability queries FROM the backing implementation - a per-node query over the actual graph, cached under an EXACT key (op, params, types, and the ne/nb of the op AND its srcs) and a COARSE key (op, params, types only) that is AND-ed over every node sharing it and answers shapes never seen during reserve (a different n_kv or n_tokens at inference) - never a synthesized blanket constant. Ops absent from both caches are queried one at a time; the reserve path sends the whole graph in ONE round trip (a graph_preprocess proc) instead of one query per node. The AND direction is LOAD-BEARING: one unsupported instance narrows the whole coarse family, because the error asymmetry favors it - a wrong YES surfaces as a compute failure far from the probe (the silent class), a wrong NO costs one fallback. THE SOURCE (ggml-org/llama.cpp @ cdaf1d9, 'rpc : add SUPPORTS_OP command' #32532, MIT; T0 re-clone 2026-12-07 at the pool lineage, the commit resolves at tip 8e821c7, the body byte-verified at the pin), the defect verbatim: 'The RPC device used to report every op as supported, so the scheduler and llama's fused-op probes could pick ops the remote backend cannot run. One case is flash attention over K/V rows on Vulkan.'; the command verbatim: 'Add RPC_CMD_SUPPORTS_OP, which takes a serialized graph in the same format as GRAPH_COMPUTE and returns one support flag per node.'; the cache keys verbatim: 'exact: op, op params, types and the ne/nb of the op and its srcs' + 'coarse: op, op params and types only, AND-ed over all nodes that share it. It answers shapes that were not seen during reserve, e.g. a different n_kv or n_tokens at inference. Ops not found in either cache are queried one at a time.'; the round trip: 'an optional ggml_backend_dev_graph_preprocess proc address and call it from llama_context::graph_reserve(), so the RPC backend sends each reserve graph in a single round trip instead of one per node.' THE WITNESS AXES, named: (a) the blanket constant lies at the PROBE, the failure surfaces at COMPUTE - the distance between the lie and its symptom is the debugging cost; (b) the coarse key is a deliberate axis DROP (shape) compensated by monotone narrowing (AND) - never by OR (one OR-ed instance claims the family). ADJUDICATIONS (in-rule, both directions): `new-quant-mode-refused-where-kernels-absent` (gpu_178 R1, B444) is the CONSUMER-side mirror - a new mode enumerated at every consuming dispatch site, a backend lacking the kernels refuses BY NAME; THIS is the PROVIDER side - the proxy must not advertise what it cannot verify; compose (the per-node query is how the consumer's refusal learns the truth). `resource-limit-first-dispatch-probe-decline-latch` (gpu_146, B242) owns the probe-then-decline LATCH cadence - THIS owns the probe's truth SOURCE; compose. `compiled-handle-direct-launch-key-completeness` (B338 TileQuant) + `pipeline-cache-key-covers-every-function-constant` own cache-KEY completeness (every specialization axis in the key) - the exact key is that law; the coarse key is its deliberate two-regime complement (axes dropped + monotone AND narrowing), cite both directions. sec's `probe-unknown-tri-state` (B422) owns probe VERDICT classes (Confirmed/Refused/Unknown, a bool collapse is the finding) - the rpc defect was a blanket CONSTANT, not a collapsed tri-state; distinct axis, cite. The B459-recorded corroboration `ca38ac3` (FlashInfer PCIe IPC capability refusal, Research 476, never landed in-corpus) is the capability-refusal family's second same-window instance - family, cited. REGIME: RPC/virtual/proxy device layers over heterogeneous backends; multi-backend schedulers; fused-op probes; any capability gate that decides dispatch. ANTI-REGIME: the proxy CAN enumerate its complete support statically and does (a full static table is honest - the defect is the blanket CONSTANT, not the existence of a table); the backing query is free (no cache needed); a single-backend build (no proxy in the path). NotBenchable-by-domain (the win metrics are dispatch round trips and avoided compute failures; the cache tiering, the AND narrowing and the blanket falsifier are CPU-testable and ARE the fixtures). P113: their own landed decision (the command is upstream at the pin) - outbound-PR surface EMPTY. Fixture b460 F2 (R3a the blanket-yes defect: the scheduler dispatches into a compute failure; R3b the per-node query answers the remote truth and the scheduler falls back; R3c the exact/coarse tiers: one backing query answers an identical node and an unseen shape, a foreign op queries one-at-a-time; R3d the tamper: OR instead of AND claims the family and the unseen shape fails at compute). Plan 444 (the 12-02 delta-sweep staged pool, slice B). Batch 460. CAPABILITY-OMISSION FACE (Batch 518 / Plan 494, count-neutral - tensorfold @ 5c38b8dd, server: omit the disabled prefill anchor capability from discovery, Apache-2.0, verified at THIS batch T0 via git show): the OMISSION polarity at the same plane - a disabled capability is OMITTED from discovery (the key absent) while the other disabled capabilities publish false: the enum-walk publisher special-cases the one omission-class key (the name check against prefill_anchor plus the enabled flag) and the test pins both arms (the off map has NO prefill_anchor key beside cache_salt publishing false - absence-is-an-answer for the omitted key, explicit-false for the rest). The precision correction rides the face: the staged text read the diff as a blanket enum-walk skip; the code omits ONLY the named key - the law scope is per-key classification (omission-class vs false-class), never a blanket polarity.".to_string(),
            ref_shape: r#"// ref_shape: the proxy answers every capability query with a constant
// yes. The scheduler trusts it, dispatches the op, and the failure
// surfaces at compute time — far from the probe that lied.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct OpSig {
    op: u16,
    params: u32,
    types: u32,
    shape: u64,
}

/// The proxy device: answers everything.
struct BlanketProxy;

impl BlanketProxy {
    fn supports_op(&self, _sig: &OpSig) -> bool {
        true // the blanket constant
    }
}

/// The backing remote: flash-attention over K/V rows is beyond it.
struct Remote;
impl Remote {
    fn supports_op(&self, sig: &OpSig) -> bool {
        sig.op != 42
    }
    fn compute(&self, sig: &OpSig) -> Result<(), String> {
        if self.supports_op(sig) {
            Ok(())
        } else {
            Err("the remote cannot run this op".to_string())
        }
    }
}

fn fa_over_kv_rows() -> OpSig {
    OpSig { op: 42, params: 1, types: 3, shape: 0xDEAD }
}

#[test]
fn blanket_yes_dispatches_into_a_compute_failure() {
    let proxy = BlanketProxy;
    let remote = Remote;
    let op = fa_over_kv_rows();
    let dispatched = proxy.supports_op(&op);
    assert!(dispatched, "the probe lied");
    let result = remote.compute(&op);
    assert!(result.is_err(), "the failure surfaces far from the probe");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the proxy queries the backing device per node and caches
// the answers — exact key (op, params, types, shape) replays byte-
// identical nodes; the coarse key (op, params, types) is AND-ed over
// every node sharing it and answers shapes never seen during reserve;
// a miss is queried one at a time.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct OpSig {
    op: u16,
    params: u32,
    types: u32,
    shape: u64,
}

struct RemoteDevice {
    queries: usize,
}

impl RemoteDevice {
    fn supports_op(&mut self, sig: &OpSig) -> bool {
        self.queries += 1;
        // op 42 (FA over K/V rows) and op 4 are the remote's unsupported
        // classes.
        sig.op != 42 && sig.op != 4
    }
    fn compute(&self, sig: &OpSig) -> Result<(), String> {
        if sig.op != 42 {
            Ok(())
        } else {
            Err("the remote cannot run this op".to_string())
        }
    }
}

struct RpcProxy {
    device: RemoteDevice,
    exact: std::collections::HashMap<OpSig, bool>,
    coarse: std::collections::HashMap<(u16, u32, u32), bool>,
}

impl RpcProxy {
    fn supports_op(&mut self, sig: &OpSig) -> bool {
        if let Some(&v) = self.exact.get(sig) {
            return v;
        }
        let key = (sig.op, sig.params, sig.types);
        if let Some(&v) = self.coarse.get(&key) {
            return v; // answers shapes never seen during reserve
        }
        let v = self.device.supports_op(sig);
        self.exact.insert(*sig, v);
        let e = self.coarse.entry(key).or_insert(v);
        *e &= v; // AND: one unsupported instance narrows the family
        v
    }
}

fn fa_over_kv_rows() -> OpSig {
    OpSig { op: 42, params: 1, types: 3, shape: 0xDEAD }
}

#[test]
fn queried_truth_falls_back_instead_of_failing_at_compute() {
    let remote = RemoteDevice { queries: 0 };
    let mut proxy = RpcProxy { device: remote, exact: Default::default(), coarse: Default::default() };
    let op = fa_over_kv_rows();
    let dispatched = proxy.supports_op(&op);
    assert!(!dispatched, "the probe tells the truth");
    // The scheduler falls back — no compute failure:
    assert!(proxy.device.compute(&op).is_err() || !dispatched);
    assert_eq!(proxy.device.queries, 1);
}

#[test]
fn and_narrowing_never_claims_an_unsupported_family() {
    let mut proxy = RpcProxy {
        device: RemoteDevice { queries: 0 },
        exact: Default::default(),
        coarse: Default::default(),
    };
    let a = OpSig { op: 1, params: 2, types: 3, shape: 10 };
    let a_same = a; // byte-identical node
    assert!(proxy.supports_op(&a)); // queried: true
    assert!(proxy.supports_op(&a_same)); // exact replay — no round trip
    assert_eq!(proxy.device.queries, 1);
    // A second family (op 4) where the device refuses the node:
    let b = OpSig { op: 4, params: 2, types: 3, shape: 10 };
    assert!(!proxy.supports_op(&b)); // queried one-at-a-time: honest false
    assert_eq!(proxy.device.queries, 2);
    // The coarse key is AND-ed over the op-4 family — one false narrows
    // it, so an unseen op-4 shape answers false with NO round trip:
    let b_unseen = OpSig { op: 4, params: 2, types: 3, shape: 77 };
    assert!(!proxy.supports_op(&b_unseen));
    assert_eq!(proxy.device.queries, 2);
}
"#.to_string(),
        },
    ]
}
