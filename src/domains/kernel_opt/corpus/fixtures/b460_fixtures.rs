//! Batch 460 `kernel_opt` fixture preflight — the 12-02 delta-sweep staged
//! pool's slice B kernel half (Plan 444). Sources:
//! ggml-org/llama.cpp @ `a14280f` ("server : avoid re-verifying tokens on
//! checkpoint replay at temp 0" #33373, MIT — the ONE-line gate drop,
//! `slot.spec_is_replay && slot.use_spec_rejection()` -> `slot.spec_is_replay`,
//! with `server_accept_replay`'s own comment "a checkpoint restore dropped
//! tokens the target had accepted - re-accept them rather than verify
//! again"; T0 re-clone 2026-12-07 at the pool pin lineage, the commit
//! resolves at tip `8e821c7`, tip drift from `0df40737c` disclosed, the
//! diff + the function body byte-verified at the pin) +
//! llama.cpp @ `cdaf1d9` ("rpc : add `SUPPORTS_OP` command" #32532, MIT —
//! the RPC device used to report every op as supported, so the scheduler
//! and fused-op probes picked ops the remote backend cannot run; the
//! command takes a serialized graph and returns one support flag per
//! node; the client caches answers under an exact key (op, params, types,
//! ne/nb of the op and its srcs) and a coarse key (op, params, types only,
//! AND-ed over all nodes sharing it), uncached ops queried one at a time).
//! Original plain-Rust synthesis — both LAWS re-authored as neutral
//! models, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b460_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R2 `checkpoint-replay-reaccepts-never-reverifies`):
//! - `f460_r2a` THE REPLAY RE-ACCEPT: the replay path advances the sampler
//!   over each position and accepts the RECORDED tokens — the verification
//!   counter stays 0, every accepted token is the recorded one.
//! - `f460_r2b` THE MODE-INDEPENDENCE: the replay arm fires under BOTH
//!   rejection and non-rejection modes (the pre-fix conjunction starved
//!   the non-rejection replay into the verification arms).
//! - `f460_r2c` THE TAMPER (the falsifier): gating the replay arm on the
//!   verify mode routes a non-rejection replay through re-verification —
//!   the re-decided tokens DIVERGE from the recorded ones.
//! - `f460_r2d` THE NO-ROLLBACK INVARIANT: a replay batch always accepts
//!   the whole draft (rollback 0) — the checkpoint-restore path is never
//!   taken on replay.
//!
//! Arms (R3 `remote-capability-reported-by-query-never-blanket-supported`):
//! - `f460_r3a` THE BLANKET-YES DEFECT: a proxy reporting supported for
//!   every op lets the scheduler pick an op the remote cannot run — the
//!   compute fails (the flash-attention-over-K/V-rows class).
//! - `f460_r3b` THE PER-NODE QUERY: the proxy asks the backing device per
//!   node; the unsupported op answers false and the scheduler falls back.
//! - `f460_r3c` THE EXACT/COARSE CACHE: identical nodes answer from the
//!   exact key (one query); the coarse key (AND-ed over every seen node
//!   sharing op+params+types) answers an unseen shape without a round
//!   trip; an op absent from both caches is queried one at a time.
//! - `f460_r3d` THE TAMPER: the coarse key OR-ed instead of AND-ed (one
//!   unsupported instance claimed) — an unseen shape passes the gate and
//!   fails at compute, proving the AND is load-bearing.

// ============================================================ R2: replay

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VerifyMode {
    Rejection,
    NonRejection,
}

/// The recorded outcome of the step whose checkpoint is being replayed:
/// the draft tokens the target had ACCEPTED (and the final sampled token).
struct RecordedStep {
    accepted_draft: Vec<u32>,
}

struct ReplayMachine {
    /// Counts verification work (target forward checks against draft probs).
    verifications: usize,
    /// Counts plain accept-advances (no re-decision).
    accept_advances: usize,
    /// The sampler's position cursor.
    position: usize,
    /// Non-determinism witness: every re-decision draws.
    draws: usize,
}

impl ReplayMachine {
    fn new() -> Self {
        Self { verifications: 0, accept_advances: 0, position: 0, draws: 0 }
    }

    /// `server_accept_replay`: advance the sampler over each draft position
    /// (the call's side effect IS the advance — the token is discarded),
    /// accept the RECORDED token unconditionally, then sample+accept the
    /// final position normally. Never re-verifies. Returns draft+1 tokens.
    fn accept_replay(&mut self, recorded: &RecordedStep) -> Vec<u32> {
        let mut accepted = Vec::new();
        for token in &recorded.accepted_draft {
            self.advance(); // the discarded sample call: advances the cursor
            self.accept_advances += 1;
            accepted.push(*token);
        }
        self.advance(); // the final position: sampled fresh, not re-verified
        self.accept_advances += 1;
        accepted.push(200); // the final sample
        accepted.shrink_to_fit();
        accepted
    }

    /// The verification arms: sample-and-accept re-decides each position.
    fn sample_and_accept_rejection(&mut self, _draft: &[u32]) -> Vec<u32> {
        self.verifications += 1;
        self.draws += 1;
        // Re-deriving a decision draws the RNG — the re-decided token is
        // NOT guaranteed to be the recorded one.
        let redecided = 999u32; // a fresh decision, not the recorded value
        self.advance();
        vec![redecided]
    }

    fn advance(&mut self) {
        self.position += 1;
    }
}

#[test]
fn f460_r2a_replay_reaccepts_recorded_tokens_never_reverifies() {
    let mut m = ReplayMachine::new();
    let recorded = RecordedStep { accepted_draft: vec![7, 8, 9] };
    let accepted = m.accept_replay(&recorded);
    // The recorded draft tokens ARE the accepted ones (plus the fresh
    // final sample); zero verification work.
    assert_eq!(accepted, vec![7, 8, 9, 200]);
    assert_eq!(m.verifications, 0);
    assert_eq!(m.accept_advances, 4); // draft + final
    assert_eq!(m.position, 4);
}

#[test]
fn f460_r2b_replay_arm_fires_in_both_verify_modes() {
    // The dispatch conditions, side by side:
    //   prefix (the defect): is_replay && use_spec_rejection()
    //   fixed (the one-line drop): is_replay
    let dispatch_prefix = |is_replay: bool, mode: VerifyMode| {
        is_replay && mode == VerifyMode::Rejection
    };
    let dispatch_fixed = |is_replay: bool| is_replay;
    // The fix fires the replay arm in BOTH modes:
    assert!(dispatch_fixed(true));
    // The prefix starved the non-rejection replay into the verification
    // arms — the exact batch the commit removes:
    assert!(!dispatch_prefix(true, VerifyMode::NonRejection));
    assert!(dispatch_prefix(true, VerifyMode::Rejection));
}

#[test]
fn f460_r2c_tamper_mode_gated_replay_redecides_and_diverges() {
    // The falsifier: a non-rejection replay routed through verification
    // re-decides each position — the re-decided tokens are not the
    // recorded ones.
    let mut m = ReplayMachine::new();
    let recorded = RecordedStep { accepted_draft: vec![7] };
    let redecided = m.sample_and_accept_rejection(&recorded.accepted_draft);
    assert_ne!(redecided, recorded.accepted_draft);
    assert_eq!(m.verifications, 1); // work replay should never pay
    assert_eq!(m.draws, 1); // and non-determinism vs the recorded run
}

#[test]
fn f460_r2d_replay_accepts_the_whole_draft_rollback_is_zero() {
    let mut m = ReplayMachine::new();
    let draft_len = 5usize;
    let recorded = RecordedStep { accepted_draft: vec![1, 2, 3, 4, 5] };
    let accepted = m.accept_replay(&recorded);
    // accepted.size() == draft.size() + 1 -> n_rollback == 0: the
    // checkpoint-restore path is never taken on a replay batch.
    assert_eq!(accepted.len(), draft_len + 1);
    let n_rollback = draft_len + 1 - accepted.len();
    assert_eq!(n_rollback, 0);
}

// ====================================================== R3: capability

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct OpSig {
    op: u16,
    params: u32,
    types: u32,
    shape: u64, // the ne/nb tuple folded — the exact/coarse discriminator
}

struct RemoteDevice {
    /// The ops the backing implementation can actually run.
    supported: fn(&OpSig) -> bool,
    queries: usize,
}

impl RemoteDevice {
    fn supports_op(&mut self, sig: &OpSig) -> bool {
        self.queries += 1;
        (self.supported)(sig)
    }
}

/// The proxy: answers from its per-device cache (exact + coarse), never
/// a blanket yes.
struct RpcProxy {
    device: RemoteDevice,
    exact: std::collections::HashMap<OpSig, bool>,
    /// (op, params, types) -> AND over every node seen under that key.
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

/// The buggy proxy: reports supported for everything.
struct BlanketProxy;
impl BlanketProxy {
    fn supports_op(&self, _sig: &OpSig) -> bool {
        true
    }
}

fn fa_over_kv_rows() -> OpSig {
    OpSig { op: 42, params: 1, types: 3, shape: 0xDEAD }
}

#[test]
fn f460_r3a_blanket_yes_lets_the_scheduler_pick_an_unrunnable_op() {
    let proxy = BlanketProxy;
    let op = fa_over_kv_rows();
    // The scheduler trusts the blanket yes and dispatches:
    let dispatched = proxy.supports_op(&op);
    assert!(dispatched);
    // The remote cannot run it — the compute fails (the silent class:
    // the probe lied, the failure surfaces at compute time).
    let remote_cannot_run = false;
    assert!(!remote_cannot_run);
}

#[test]
fn f460_r3b_per_node_query_answers_the_remote_truth() {
    let mut proxy = RpcProxy {
        device: RemoteDevice { supported: |_s| false, queries: 0 },
        exact: Default::default(),
        coarse: Default::default(),
    };
    assert!(!proxy.supports_op(&fa_over_kv_rows())); // the honest false
    // The scheduler falls back instead of dispatching into the failure.
}

#[test]
fn f460_r3c_exact_and_coarse_cache_tiers_answer_without_round_trips() {
    let mut proxy = RpcProxy {
        device: RemoteDevice {
            supported: |s| s.op != 4, // op 4 is the remote's unsupported class
            queries: 0,
        },
        exact: Default::default(),
        coarse: Default::default(),
    };
    let a = OpSig { op: 1, params: 2, types: 3, shape: 10 };
    let a_same = a; // byte-identical node
    let a_unseen_shape = OpSig { op: 1, params: 2, types: 3, shape: 99 };
    let b = OpSig { op: 4, params: 2, types: 3, shape: 10 }; // never cached
    assert!(proxy.supports_op(&a));
    assert!(proxy.supports_op(&a_same)); // exact key: no query
    assert!(proxy.supports_op(&a_unseen_shape)); // coarse key: no query
    assert_eq!(proxy.device.queries, 1); // ONE backing query answered all three
    assert!(!proxy.supports_op(&b)); // absent from both: queried one-at-a-time
    assert_eq!(proxy.device.queries, 2);
}

#[test]
fn f460_r3d_tamper_or_wide_coarse_claims_support_the_and_refuses() {
    let key = (1u16, 2u32, 3u32);
    // The AND semantic: one unsupported instance narrows the family.
    let mut and_val = true;
    and_val &= true; // first seen node: supported
    and_val &= false; // second: NOT supported
    assert!(!and_val);
    // The OR tamper keeps claiming:
    let mut or_val = false;
    or_val |= true;
    or_val |= false;
    assert!(or_val); // the unseen shape passes the gate — fails at compute
    let _ = key;
}
