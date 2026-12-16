//! Entries slice 12 — Batch 539, the `InVeil` sec transcription batch
//! (Plan 536 / Research 536 — the PBFT + Tenderbake published-model
//! violations): THREE suggest-only `InputValidation` rules in the
//! consensus/ledger state-machine family beside the B424 lean-svm/
//! percolator rows —
//! `quorum-counts-distinct-senders-not-message-multiplicity` (R1, the
//! B− LEAD — a quorum check that counts MESSAGES fills two slots from
//! one Byzantine sender; the fix projects onto the sender key before
//! counting) + `authority-transition-adopts-latest-committed-state`
//! (R2 — a handover that re-derives its next sequence number from its
//! own stale log reuses committed sequence numbers; adopt the latest
//! committed prefix AND advance the replay floor before serving) +
//! `effect-write-scoped-to-canonical-handling-path` (R3, T0-CONDITIONAL
//! — a state write guarded inside ONE handling path of a message kind
//! while sibling paths receive the same effect-bearing kind; a reader
//! later builds a decision from the never-written state).
//!
//! Source: github.com/verse-lab/`InVeil` (Apache-2.0, LICENSE in tree) +
//! arXiv:2612.22330v1 — published TLA+ protocol models with in-tree
//! counterexample evidence confirmed by the specification authors
//! ("the flaws are in the models, and both had no prior proofs").
//! T0 re-clone `.raw/InVeil` 2026-12-15 @ pin `42ff1c9eada0d81597257
//! 7d3b9ce71c5009b5c23` — HEAD == pin EXACT, origin/main unmoved
//! (two-pin diff 0); EVERY quote below byte-verified at the pin,
//! including the research's project-page-sourced Tenderbake passage
//! (the R3 gate PASSED — `updateEndorsable` found verbatim in
//! `results/counterexamples/tenderbake-counterexamples/counterexamples/
//! README.md`). NOTHING INVENTED. All suggestion-only, all
//! NotBenchable-by-domain (protocol safety/liveness correctness — the
//! dial9/Batch-136 annotation class, no latency axis the validator
//! hosts). Honest-yield note: the temptation to split R1 into
//! "quorum counting" + "Byzantine duplicate messages" is REFUSED —
//! one law, one entry (plan 536). T0.4 sweep finds ONE extra atom the
//! verdict scope did not carry — Tenderbake issue 2 (the pQC check
//! comparing the WRONG predecessor anchor + requiring a certificate's
//! FORMATION round to equal the carrying message's round — a progress
//! defect) — RECORDED never landed (anti-yield-inflation); it stages
//! a future candidate. Fixture: `fixtures/b539_sec_fixtures.rs`
//! (standalone debug AND -O; R3's fixture demonstrates the effect
//! landing on ONE handling path and NOT another — the Tenderbake
//! shape, plan T3.2).

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        // ══ quorum-counts-distinct-senders-not-message-multiplicity
        // (InputValidation; suggest-only; Batch 539) ══
        SecRule {
            rule_id: "quorum-counts-distinct-senders-not-message-multiplicity".to_string(),
            sec_concept: "a QUORUM check must count distinct AUTHORITIES, never messages — count \
the sender set of the collected messages, not the messages themselves, or one Byzantine sender \
fills two quorum slots with two different messages for the same view and two honest replicas \
execute different requests at the same sequence number. THE SOURCE (verse-lab/InVeil @ \
`42ff1c9e`, Apache-2.0 — the published PBFT TLA+ model's in-tree counterexample, confirmed by \
the specification authors; arXiv:2612.22330v1): the violation cause, verbatim — \"Counting \
messages, not senders. `NewView` and `AcceptNewView` (and `AcceptViewChange`'s `< 2*F` cap) \
count view-change messages rather than distinct senders. In the paper, the primary waits for \
\\\"2f valid view-change messages for view v+1 from other replicas\\\". A Byzantine replica can \
send two different view-change messages for the same view and fill two quorum slots.\" The \
consequence (the same README, byte-verified): two honest replicas execute different requests at \
the same sequence number — the 44-step trace uses BOTH deviations; the Byzantine replica's two \
view-change messages complete the view-2 quorum. THE UPSTREAM FIX (\
`benchmark/bft/pbft/reference/tlc/counterexample/senders_viewchange.diff`, byte-verified — all \
THREE quorum sites get the same shape): `Cardinality({vcm \\in mlogs[i].viewchange : vcm.v = \
views[i] + 1})` becomes `Cardinality({vcm.i : vcm \\in {vcm \\in mlogs[i].viewchange : vcm.v = \
views[i] + 1}})` — the set-builder PROJECTS ONTO THE SENDER KEY `.i` before counting. THE RUST \
SHAPE: `votes.iter().filter(|v| v.view == expected).count() >= quorum` (counts duplicates — two \
messages from one author pass) vs the distinct-author form \
`votes.iter().filter(|v| v.view == expected).map(|v| v.author).collect::<HashSet<_>>().len() >= \
quorum` — the projection is the whole fix; the predicate (view filter, validity check) is \
unchanged. THE LAW: (a) every quorum/threshold decision over a MULTI-SENDER message set \
projects onto the authority identity (sender, signer, validator id) BEFORE the count — a \
signature check does not do this (a signature authenticates a message; it does not deduplicate \
its authority); (b) the projection is a SET of identities, not a count of unique-looking fields \
on messages — two DIFFERENT messages from one sender are exactly the attack; (c) every \
threshold site gets the projection, not just the primary one (the source fixed THREE sites: the \
NewView quorum, the AcceptNewView quorum, and the AcceptViewChange `< 2*F` cap — a partial fix \
leaves the cap bypassable). REGIME: quorum/threshold decisions over messages collected from \
mutually distrusting parties (consensus view-change/commit certificates, validator-set votes, \
multi-sig collections, ack/fan-in quorums, raft vote counting) — anywhere \"2f+1 messages\" is \
read as \"2f+1 authorities\". \
ANTI-REGIMES: single-authority channels where the transport already deduplicates (one message \
per peer per slot, enforced below the decision); quorums over STATE entries keyed by id (the \
key IS the projection — a map keyed by authority cannot double-count); local threshold checks \
with no adversarial sender model (a progress bar, a retry counter). \
ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies — \
'quorum|view.?change|sender|multiplicit|authority count|distinct sender' over all domains' \
corpora — ZERO owners): `shard-record-binds-plan-digest-exactly-one` (B512, entries_07) owns \
the IDENTITY-BINDING axis (a verification record binds the FULL plan digest and enforces \
EXACTLY ONE matching record — identity of one artifact) — THIS owns the AUTHORITY-COUNTING \
axis (how many distinct authorities endorse) — distinct, compose never merge; the webhook \
raw-bytes signature rule (B352-class, authenticity = verify over the exact bytes sent) owns \
the AUTHENTICITY axis (is this message genuine) — a quorum of AUTHENTIC messages from ONE \
Byzantine sender is exactly what THIS refuses; the B424 ledger-state-machine family \
(division-rounds / tombstone / depositor / aliasing, entries_03) owns ledger ARITHMETIC and \
lifecycle axes — none counts authorities. GRADE: B− the LEAD, decision content, suggestion-only \
NotBenchable-by-domain (protocol safety correctness; no latency axis). Suggest-only, detector \
none at landing (quorum semantics are protocol-level; a parse-only pass cannot bound the \
message-authority relation safely). UPSTREAM: the source's own fix diff at the pin — decision \
content, never a PR (research/transcription posture). Fixture: fixtures/b539_sec_fixtures.rs \
f539_r1 (the trap arm: one Byzantine author's two distinct messages fill two slots and the \
quorum passes at 3 distinct-authority bar with only 2 honest; the fixed arm: the sender-set \
projection refuses — 2 < 3; the third-site arm: the `< cap` check counts distinct senders too; \
the anti-regime arm: a map-keyed vote table cannot double-count). Source: verse-lab/InVeil @ \
42ff1c9eada0d815972577d3b9ce71c5009b5c23 \
(results/counterexamples/pbft-counterexamples/counterexamples/README.md lines 22-24 + \
benchmark/bft/pbft/reference/tlc/counterexample/senders_viewchange.diff at the pin), \
Apache-2.0 + arXiv:2612.22330v1. T0 clone .raw/InVeil 2026-12-15, quotes byte-verified at the \
pin, clone removed at the landing commit. Batch 539 / Plan 536 / Research 536. ⛔ KAD-03 FACE \
(Batch 542, reflex-prover/reflex @ `e244672c`, MIT — docs/ghost-log/libp2p/findings.md \
KAD-03, the SECOND domain instance of this law, OPPOSITE failure direction): the same law — \
count DISTINCT principals, never entry/message multiplicity — keyed on the DESTINATION-ENTRY \
multiset instead of the sender set: libp2p `put_record_to` with `[P, P]` and `Quorum::All` \
derives `required=2` from the duplicate-ENTRY destination list while the contacted reality \
is the distinct set (one peer, once), so \"Even its matching acknowledgement leaves \
`quorum_all_succeeded=false`\" — a genuine quorum is made IMPOSSIBLE (a liveness hole) where \
the PBFT duplicates make a forged quorum EASIER (a safety hole); the fix deduplicates \
destinations BEFORE computing quorum (\"deduplicate destinations before computing quorum and \
reuse that buffer for the iterator. The witness has `required=1` and \
`quorum_all_succeeded=true`\"). The direction split is the face's content: sender-id keying (PBFT, \
count-MESSAGES) vs destination-entry keying (KAD-03, count-REQUIRED-from-multiset) — one law, \
two keying surfaces, opposite holes. Upstream: libp2p issue #6882 OPEN (per the summary row); \
the port fix landed on the `libp2p-kad-fixes` branch with a regression test that fails on \
upstream. Face fold: count-neutral — this note only, no new rule (Batch 542 / Plan 541 / \
Research 541)."
                .to_string(),
            buggy_code: r"// THE TRAP: the quorum counts MESSAGES. One Byzantine
// replica sends two different view-change messages for the same
// view — both valid, both signed — and fills two quorum slots.
// Three honest replicas exist (quorum = 2*F+1 = 3 for F=1); the
// count reaches 3 with only two honest senders.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewChange {
    pub view: u64,
    pub author: u64,
}

pub struct NewViewState {
    pub collected: Vec<ViewChange>,
}

impl NewViewState {
    pub fn quorum_reached(&self, next_view: u64, f: usize) -> bool {
        // Counts messages, not senders — the PBFT-model defect.
        self.collected
            .iter()
            .filter(|vc| vc.view == next_view)
            .count()
            >= 2 * f + 1
    }

    // The `< cap` site has the same defect: a Byzantine replica
    // gets both slots past the cap with two messages.
    pub fn within_cap(&self, next_view: u64, f: usize) -> bool {
        let n = self.collected.iter().filter(|vc| vc.view == next_view).count();
        n < 2 * f
    }
}
"
            .to_string(),
            fixed_code: r"// THE FIX (the upstream senders_viewchange.diff shape):
// project onto the SENDER KEY before counting, at EVERY
// threshold site. `Cardinality({vcm.i : vcm \in ...})`.
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct ViewChange {
    pub view: u64,
    pub author: u64,
    pub stable_checkpoint: u64,
}

pub struct NewViewState {
    pub collected: Vec<ViewChange>,
}

impl NewViewState {
    /// Distinct AUTHORITIES for `next_view`, not messages.
    pub fn quorum_reached(&self, next_view: u64, f: usize) -> bool {
        let senders: HashSet<u64> = self
            .collected
            .iter()
            .filter(|vc| vc.view == next_view)
            .map(|vc| vc.author)
            .collect();
        senders.len() >= 2 * f + 1
    }

    // Same projection at the cap site — a partial fix leaves
    // the cap bypassable (the source fixed three sites).
    pub fn within_cap(&self, next_view: u64, f: usize) -> bool {
        let senders: HashSet<u64> = self
            .collected
            .iter()
            .filter(|vc| vc.view == next_view)
            .map(|vc| vc.author)
            .collect();
        senders.len() < 2 * f
    }
}
"
            .to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ authority-transition-adopts-latest-committed-state
        // (InputValidation; suggest-only; Batch 539) ══
        SecRule {
            rule_id: "authority-transition-adopts-latest-committed-state".to_string(),
            sec_concept: "an authority HANDOVER must ADOPT the latest committed/durable prefix \
and advance the replay-protection floor (checkpoint, low-water mark, sequence floor) BEFORE \
serving new requests — a new authority that re-derives its next sequence number from its own \
stale local log reuses a sequence number at or below the committed checkpoint, and honest \
peers see the same sequence number carry two different payloads across the handover. THE \
SOURCE (verse-lab/InVeil @ `42ff1c9e`, Apache-2.0 — the SAME published PBFT model's SECOND \
violation cause; the 47-step trace uses ONLY this one): verbatim — \"The new view ignores the \
latest stable checkpoint. `NewView` and `AcceptNewView` compute `min-s` (in `GenerateO`) but \
do not adopt that checkpoint, so `sCheckpoint` and the low water mark `h` stay where they were \
(there is a `TODO: checkpoint and GC mlogs` at `NewView`). The new primary takes its next \
sequence number from its own pre-prepare log (`NextN`). When `O` is empty and that log holds \
nothing at or above `min-s`, it reuses a sequence number at or below the checkpoint: in both \
traces, sequence 1, which honest replicas executed in the previous view.\" THE UPSTREAM \
REFERENCE (the same README, citing the paper): \"In the paper (Section 4.4), the primary \
\\\"inserts the proof of stability for the checkpoint with sequence number min-s in its \
log\\\", and a backup \\\"adds the new information to its log as described for the primary\\\", \
so `h` becomes `min-s` and a backup accepts only sequence numbers above it.\" THE RUST SHAPE: \
on leader/primary/epoch handover, the incoming authority (a) reads the collective latest \
committed prefix (the `min-s` analogue: the newest checkpoint/stable watermark its peers \
certified), (b) INSTALLS it — commits it into its own durable state and advances its \
replay-protection floor to it, (c) only then derives its next sequence number STRICTLY ABOVE \
that floor — never from a pre-handover local log that may hold nothing at or above the \
floor. THE LAW: (a) handover COMPUTES the newest committed bound (`min-s`) — computing it \
without installing it is the defect (the source's `TODO` marks exactly the missing half); \
(b) the replay-protection floor MOVES with the adopted checkpoint (duplicates below the floor \
refuse; new sequence numbers start above it); (c) the next-sequence source is the ADOPTED \
floor, not the new authority's own stale log; (d) backups/peers apply the same adoption on \
AcceptNewView-class transitions — they advance their own accept-floors to the adopted \
checkpoint, else they keep accepting (and the primary keeps re-deriving) stale numbers. \
REGIME: leader election / primary handover / epoch rotation / failover in any ordered, \
deduplicated stream (consensus sequence numbers, WAL/checkpoint handover, queue offset \
ownership, shard-primary failover, chain proposer rotation). \
ANTI-REGIMES: handovers where the successor provably cannot serve stale sequence numbers — \
a FRESH log by construction (the successor builds its log from the shared committed state, \
never from a private stale copy — there is no stale source to re-derive from); single-writer \
systems with no handover (the floor never moves between writers); idempotent operations \
where a reused sequence number carries the same payload (re-execution is safe). \
ADJUDICATIONS both directions (the R2-vocabulary dedup re-run at THIS batch's HEAD — \
'checkpoint|low.?water|adopt|handover|sequence floor|replay floor' — ZERO owners): the \
nonce/replay-floor vocabulary at home (`predictable-rng-for-secret-material` owns nonce \
GENERATION entropy, not floor advancement — distinct; the sec corpus carries no \
replay-floor rule) — THIS owns the HANDOVER-ADOPTION axis; `account-revival-tombstone-\
close-discipline` (B424, entries_03) owns the ledger ACCOUNT lifecycle (a permanent tombstone \
distinct from every live magic) — THIS the sequence-floor lifecycle across an authority \
change — distinct, compose; the quiescence/transfer family (B461 `never-release-inflight-\
write-handle`, B465 `failed-transfer-release-deferred-behind-quiescence-event`) owns \
IN-FLIGHT write custody at handover — THIS the COMMITTED-prefix adoption that complements \
it (quiescence stops new writes; adoption moves the floor over the writes that committed) — \
compose both directions, never merge; `shard-record-binds-plan-digest-exactly-one` the \
identity axis, distinct. Lane intel at home (recorded, never an in-rule claim): riir-chain's \
catchup/warm-tier restore lanes and neuron-db's standby replay cursor are the natural \
consumers of this law. GRADE: B−/C+ decision content, suggestion-only NotBenchable-by-domain \
(protocol safety across handover; no latency axis). Suggest-only, detector none at landing \
(handover semantics are protocol-level; the compute-vs-adopt distinction is not parseable). \
UPSTREAM: the paper's Castro–Liskov §4.4 fix — decision content, never a PR. Fixture: \
fixtures/b539_sec_fixtures.rs f539_r2 (the trap arm: a handover that computes min-s but \
never installs it — the new primary derives next_seq from its own stale log and reuses \
sequence 1, already committed in the previous view; the fixed arm: adopt installs the \
checkpoint, the floor advances, next_seq derives above it; the accept-side arm: a peer \
advances its own floor on the handover and refuses the stale duplicate; the anti-regime \
arm: a successor built from the shared committed state has no stale source — byte-identical \
acceptance). Source: verse-lab/InVeil @ 42ff1c9eada0d815972577d3b9ce71c5009b5c23 \
(results/counterexamples/pbft-counterexamples/counterexamples/README.md lines 11-20 at the \
pin), Apache-2.0 + arXiv:2612.22330v1. T0 clone .raw/InVeil 2026-12-15, quotes byte-verified \
at the pin, clone removed at the landing commit. Batch 539 / Plan 536 / Research 536."
                .to_string(),
            buggy_code: r#"// THE TRAP: the handover COMPUTES the newest committed
// checkpoint (min_s) but never ADOPTS it — s_checkpoint and the
// low-water floor stay where they were. The new primary takes
// its next sequence number from its OWN stale log, which holds
// nothing at or above min_s: it reuses sequence 1, committed
// in the previous view. (The source marks the missing half
// with `TODO: checkpoint and GC mlogs`.)
#[derive(Clone, Debug)]
pub struct PrimaryState {
    pub own_log_max_seq: u64,
    pub s_checkpoint: u64,
    pub low_water: u64,
    pub next_seq: u64,
}

pub struct Handover {
    pub newest_committed: u64,
}

impl PrimaryState {
    pub fn become_primary(&mut self, handover: &Handover) {
        let min_s = handover.newest_committed; // computed...
        // ...and dropped. The floor never moves.
        let _ = min_s;
        // Next sequence from the OWN pre-handover log:
        self.next_seq = self.own_log_max_seq + 1; // reuses seq 1!
    }

    pub fn accept_payload(&mut self, seq: u64, _payload: &[u8]) -> Result<(), String> {
        if seq < self.low_water {
            return Err("below low water".into());
        }
        self.next_seq = self.next_seq.max(seq + 1);
        Ok(())
    }
}
"#
            .to_string(),
            fixed_code: r#"// THE FIX: ADOPT the computed checkpoint — install it,
// advance the replay floor to it, derive the next sequence
// STRICTLY ABOVE the floor. Peers do the same on the accept
// side (h becomes min-s; a backup accepts only sequence
// numbers above it).
#[derive(Clone, Debug)]
pub struct PrimaryState {
    pub own_log_max_seq: u64,
    pub s_checkpoint: u64,
    pub low_water: u64,
    pub next_seq: u64,
}

pub struct Handover {
    pub newest_committed: u64,
}

impl PrimaryState {
    pub fn become_primary(&mut self, handover: &Handover) {
        // Adopt: install the committed prefix and move BOTH floors.
        self.s_checkpoint = self.s_checkpoint.max(handover.newest_committed);
        self.low_water = self.low_water.max(handover.newest_committed);
        // Next sequence strictly above the adopted floor — the
        // stale log is never the source of truth.
        self.next_seq = self.next_seq.max(self.low_water + 1);
    }

    pub fn accept_payload(&mut self, seq: u64, _payload: &[u8]) -> Result<(), String> {
        if seq <= self.low_water {
            return Err("at or below the adopted floor".into());
        }
        self.next_seq = self.next_seq.max(seq + 1);
        Ok(())
    }
}
"#
            .to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ effect-write-scoped-to-canonical-handling-path
        // (InputValidation; suggest-only; Batch 539) ══
        SecRule {
            rule_id: "effect-write-scoped-to-canonical-handling-path".to_string(),
            sec_concept: "a state write that an effect REQUIRES must fire on EVERY handling \
path that can receive the effect-bearing message — not only the canonical path's phase/kind \
arm. A write scoped inside one `match` arm while sibling arms receive the same message kind \
leaves readers of that state deciding from state that was never written: the downstream \
consumer builds its answer from the lock/flag the early path silently skipped. THE SOURCE \
(verse-lab/InVeil @ `42ff1c9e`, Apache-2.0 — the published Tenderbake TLA+ model's in-tree \
counterexample, confirmed by the specification authors; arXiv:2612.22330v1; the R3 T0 GATE \
PASSED at THIS batch — the quote is in-tree at the pin, the research had carried it \
project-page-sourced only): verbatim — \"A process can collect an endorsement quorum without \
having locked a value: `updateEndorsable` locks only when it handles an Endorse message in \
phase `E` or `E_`, but Endorse messages can also be handled earlier (by an observer in phase \
`P_`, or by a committee member before it reaches `E`). When the process then advances, \
`get_decision` builds the decided block from its lock, `locked_round[p] = 0` and \
`locked_value[p] = NULL`, rather than from the value and round that the endorsements are \
for.\" The 26-step trace needs NO faulty action: an OBSERVER handles the proposal and the \
three Endorse messages in phase `P_` (the early path), moves forward, advances — and its \
chain holds a block the process's own certificate does not justify (`Validity` violated; \
plain BFS finds it at depth 9 on a 2-correct-process instance). THE RUST SHAPE: \
`match phase { Phase::E | Phase::E_ => { self.locked_value = Some(v); } _ => {} } \
self.record_quorum(...)` — the quorum bookkeeping fires on every path but the LOCK (the \
state the decision reader consumes) fires only in the canonical arms; the fix moves the \
effect write OUT of the phase-gated arm into the shared handling routine that every path \
receiving the kind executes (or proves the early paths cannot carry the effect and refuses \
them). THE LAW: (a) enumerate every handler that receives the effect-bearing kind — the \
write belongs in the SHARED layer all of them reach, never in one arm of the phase/kind \
dispatch; (b) the decision reader's state and the effect write must be covered by the same \
path set — if a path can receive the kind but not the write, that path must refuse to \
advance (fail-closed), not silently proceed on unwritten state; (c) a guard that scopes a \
REQUIRED write by phase/kind is a finding, not a design (the source's phase gate `E or E_` \
is exactly the bug); the scoping survives only where the early paths PROVABLY cannot carry \
the effect (and then the reader's guard and the write's guard must be the SAME predicate). \
REGIME: message/event handlers where one message kind arrives through multiple dispatch \
paths (phases, observer vs participant roles, fast-path vs slow-path, sync vs async \
arrival) and downstream readers consume state the handlers write. \
ANTI-REGIMES: message kinds that genuinely differ per path (different kinds, not the same \
kind early — the write legitimately differs); single-path handlers (one dispatch, no \
siblings); reads local to the arm that wrote (the reader and the writer share the path). \
ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies — \
'handling path|kind.?scoped|phase.?guard|effect write|match arm write' — ZERO owners): the \
B424 lean-svm/percolator family — `account-pair-aliasing-distinct-key` owns PAIR-IDENTITY \
(two accounts aliased through one key), `account-revival-tombstone-close-discipline` owns \
ACCOUNT lifecycle closings, `share-pool-first-depositor-boundary-states` owns \
BOUNDARY-STATE arithmetic, `cpi-callee-id-unpinned` owns CALLEE-ID pinning at dispatch \
(the caller must pin WHO it calls) — THIS owns EFFECT-WRITE COVERAGE across a kind's \
handling paths (the callee/writer must fire everywhere the effect arrives) — \
producer-side write coverage vs consumer-side dispatch identity, distinct axes, cite \
never merge; `new-quant-mode-refused-where-kernels-absent` (B444, kernel_opt gpu_178) owns \
the DISPATCH-COMPLETENESS axis consumer-side (a new mode refuses where its kernels are \
absent — refusing what cannot serve) — THIS the producer-side complement (the write must \
fire everywhere the kind serves) — cite both directions, never merge; \
`noop-config-option-refused-by-name` (B515, entries_09) owns accepted-but-UNREAD options \
(a promise the engine does not keep, refused by name) — the reader-side cousin of the \
same coverage law at a config surface, distinct surface, compose. GRADE: B−/C+ decision \
content, suggestion-only NotBenchable-by-domain (protocol validity correctness; no \
latency axis). Suggest-only, detector none at landing (path coverage is a control-flow \
fact a parse-only pass cannot bound safely). UPSTREAM: the source's own in-tree \
counterexample — decision content, never a PR. Fixture: fixtures/b539_sec_fixtures.rs \
f539_r3 — THE T3.2 LAW: the fixture demonstrates the effect landing on ONE handling path \
and NOT another (an observer-phase handler receives the same Endorse kind, skips the \
lock, advances; a canonical-phase handler locks) — a fixture that only shows \\\"kind X \
writes state\\\" does not carry the law (plan 536 T3.2). Source: verse-lab/InVeil @ \
42ff1c9eada0d815972577d3b9ce71c5009b5c23 \
(results/counterexamples/tenderbake-counterexamples/counterexamples/README.md, the \
`updateEndorsable` cause passage + the MC_trace 26-step observer trace at the pin), \
Apache-2.0 + arXiv:2612.22330v1. T0 clone .raw/InVeil 2026-12-15, quotes byte-verified \
at the pin (the R3 gate), clone removed at the landing commit. Batch 539 / Plan 536 / \
Research 536."
                .to_string(),
            buggy_code: r"// THE TRAP: `update_endorsable` writes the LOCK only in
// the canonical phase arms (E / E_), but the SAME Endorse kind
// arrives on the observer path (P_) too. The observer collects
// the quorum, advances — and `get_decision` later builds the
// decided block from a lock that was never written
// (locked_value = None), producing an unjustified decision.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    P,
    P_,
    PE,
    PE_,
    E,
    E_,
}

#[derive(Clone, Debug)]
pub struct Process {
    pub phase: Phase,
    pub locked_value: Option<u64>,
    pub locked_round: u64,
    pub endorse_quorum: Vec<u64>,
}

pub struct EndorseMsg {
    pub value: u64,
    pub round: u64,
    pub from: u64,
}

impl Process {
    /// Both the canonical and the observer path dispatch here —
    /// but only the canonical arms write the lock.
    pub fn handle_endorse(&mut self, msg: &EndorseMsg) {
        match self.phase {
            // The canonical handling path: locks.
            Phase::E | Phase::E_ => {
                self.endorse_quorum.push(msg.from);
                if self.endorse_quorum.len() >= 3 {
                    self.locked_value = Some(msg.value);
                    self.locked_round = msg.round;
                }
            }
            // The early path: the SAME kind, no lock written.
            _ => {
                self.endorse_quorum.push(msg.from);
            }
        }
    }

    /// The decision reader — builds from the lock.
    pub fn get_decision(&self) -> Option<(u64, u64)> {
        self.locked_value.map(|v| (v, self.locked_round))
    }

    /// The process advances on the early path too.
    pub fn advance(&mut self) {
        self.phase = match self.phase {
            Phase::P => Phase::P_,
            Phase::P_ => Phase::PE_,
            Phase::PE_ => Phase::E_,
            other => other,
        };
    }
}
"
            .to_string(),
            fixed_code: r"// THE FIX: the required effect write moves OUT of the
// phase-gated arm into the shared handling routine every
// path receiving the kind executes. The phase gate scopes
// nothing the effect requires; the observer path now locks
// exactly like the canonical path, so `get_decision` reads
// state that was actually written.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    P,
    P_,
    PE,
    PE_,
    E,
    E_,
}

#[derive(Clone, Debug)]
pub struct Process {
    pub phase: Phase,
    pub locked_value: Option<u64>,
    pub locked_round: u64,
    pub endorse_quorum: Vec<u64>,
}

pub struct EndorseMsg {
    pub value: u64,
    pub round: u64,
    pub from: u64,
}

impl Process {
    pub fn handle_endorse(&mut self, msg: &EndorseMsg) {
        // Shared: EVERY path that receives the kind records the
        // endorsement AND takes the required effect write.
        self.endorse_quorum.push(msg.from);
        if self.endorse_quorum.len() >= 3 {
            self.locked_value = Some(msg.value);
            self.locked_round = msg.round;
        }
        // Phase-specific extras may still live per arm — but
        // never a REQUIRED effect write.
    }

    pub fn get_decision(&self) -> Option<(u64, u64)> {
        self.locked_value.map(|v| (v, self.locked_round))
    }

    pub fn advance(&mut self) {
        self.phase = match self.phase {
            Phase::P => Phase::P_,
            Phase::P_ => Phase::PE_,
            Phase::PE_ => Phase::E_,
            other => other,
        };
    }
}
"
            .to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
