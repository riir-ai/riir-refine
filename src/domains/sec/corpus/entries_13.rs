//! Entries slice 13 — batch 542, the `ReFlex` findings-transcription batch
//! (plan 541 / research 541 — the reflex-prover/reflex verified-systems
//! findings): FIVE suggest-only `InputValidation`/`Numerics` rules in the
//! consensus/retry/config-bound family beside the `InVeil` B539 rows —
//! `retry-after-ambiguous-create-reverifies-outcome-ownership` (D1, delta-rs);
//! `config-bound-checked-at-intake-not-at-use` (KAD-11/12/13 + TCP-02/03);
//! `credit-check-arithmetic-matches-its-saturating-counter` (Q5, quinn);
//! `response-binds-to-request-instance-not-reused-slot` (raftrs Finding 9);
//! `replayed-op-revalidation-must-not-reject-own-recorded-decision`
//! (E1b/E1c, `qdrant`); plus the KAD-03 face on
//! `quorum-counts-distinct-senders-not-message-multiplicity` (`entries_12`).
//!
//! Source: github.com/reflex-prover/`reflex` (MIT, LICENSE in tree) —
//! the ghost-log findings of 10 Verus-verified system ports, each case
//! carrying the actual bug mechanism + the upstream state at search time.
//! T0 re-derivation 2026-12-16 @ `.raw/reflex541`: the verdict graded the
//! SUMMARY table only (`docs/verified-systems.md`), so this batch's first
//! gate re-derived every row from the per-case findings docs — ALL FIVE
//! SURVIVED with corrections carried in-rule: the research note's case
//! ids are the summary's (`KAD-10/11/12` → findings-doc `KAD-11/12/13`;
//! `QD-01/02` → findings-doc `E1b/E1c`; `DL-01/02` → findings-doc
//! `D1/D2`, the rule grounds on D1 alone; `R-01` = raftrs Finding 9; the
//! verdict's "(raft-rs #600)" is NOT SUPPORTED and struck; the quinn
//! premise is INVERTED — the counter's adds ARE saturating, the CHECK's
//! arithmetic is not). Clone pin moved `c7f6215a` → `e244672c` (3 commits;
//! only qdrant/findings.md changed, +84 additive lines from the new
//! theorem run — disclosed in the research note header). EVERY quote
//! below byte-verified against the findings docs at the pin by the batch
//! lane's re-derivation (two independent reader passes; the load-bearing
//! lines re-grepped at authoring). NOTHING INVENTED. All suggestion-only,
//! all NotBenchable-by-domain (correctness/liveness at system boundaries —
//! the dial9/Batch-136 annotation class; no latency axis the validator
//! hosts). The METHOD (ghost logs, refinement) is EXCLUDED by the verdict:
//! never a corpus row, never a domain — it lives in the `ghostlog-verify`
//! skill + riir-chain issue 195's pilot. Upstream-state posture per the
//! P113 law: the delta-rs, quinn, libp2p-KAD-11/12/13, smoltcp-TCP-03 and
//! qdrant-E1b rows are UNREPORTED/OPEN (open fix space, recorded — the
//! outbound-PR lane has its own gates, never auto-filed); qdrant-E1c was
//! FIXED upstream post-pin (#11569) and lands as decision content only;
//! raft-rs Finding 9 was "Not reported upstream (by decision)" while the
//! etcd SIBLING fix IS landed (etcd-io/raft#397) — the rule carries the
//! landed-sibling evidence. Fixture: `fixtures/b542_sec_fixtures.rs`
//! (standalone debug AND -O).

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        // ══ retry-after-ambiguous-create-reverifies-outcome-ownership
        // (InputValidation; suggest-only; Batch 542) ══
        SecRule {
            rule_id: "retry-after-ambiguous-create-reverifies-outcome-ownership".to_string(),
            sec_concept: "a retried create-only operation whose FIRST attempt may have applied \
server-side must REVERIFY OUTCOME OWNERSHIP on the retry's error — the store's `AlreadyExists` \
returned to a retried create can be the attempt's OWN landed commit answering through its \
failure precondition, and mapping it to \"another writer won\" without reading back re-runs the \
conflict checker against the committer's own landed commit and re-commits the same actions at \
the next version (duplicate rows, false conflicts). THE SOURCE (reflex-prover/reflex \
@ `e244672c` pin `c7f6215a` re-derived at T0, MIT — docs/ghost-log/delta-rs/findings.md case D1 \
\"A commit that landed is retried as if another writer had won\", witnesses W1–W4; the verdict's \
DL-02 maps to D2 which is a DIFFERENT law — skipped conflict checks over `0..latest`, no fault \
injected — so the rule grounds on D1 alone): the mechanism, verbatim — \"The committer turns the \
store's `AlreadyExists` into \\\"another writer has this version\\\" without looking at the \
existing entry: - at the pin, `logstore/committer.rs:145` (`Err(AlreadyExists) => \
Ok(CommitResponse::Conflict { version })`);\" + \"`object_store` 0.13.2 retries every response \
with status 5xx, 429 or 408, whatever the request's idempotency (`src/client/retry.rs:405-411`; \
the `idempotent` flag only gates transport timeouts, `:435-441`).\" + \"create-only PUT was \
applied but its answer was an error, the retried request fails its precondition: S3 and Azure \
send `If-None-Match: *`, GCS sends `x-goog-if-generation-match: 0`. `object_store` reports that \
as `AlreadyExists`\" — and the fix direction, verbatim: \"On `AlreadyExists`, read version v \
back and compare it with the payload. If it is this attempt's, report `Committed` at v.\" \
REGIME: object stores / conditional-write APIs where a create can be APPLIED server-side while \
the client sees a retryable error (5xx/429/408 auto-retry), and the retry path infers \
\"someone else won\" from `AlreadyExists` without reading back. ANTI-REGIMES: unambiguous \
create failures (no applied-but-errored window); idempotency keys/txnId that let the writer \
identify its own commit (delta-rs already has `commitInfo.txnId` in schema but never sets it); \
writers carrying a `txn` app id (the doc: \"Such a writer gets a conflict error for a commit \
that landed (as in W4) instead of a second copy\"); transports that never auto-retry \
non-idempotent creates. ⛔ ADJUDICATIONS (both directions): `ambiguous-outcome-staging-retention` \
(sec entries_03, B423) — the RETENTION axis (a staged artifact whose consuming op launched \
ambiguously is RETAINED with a typed unknown outcome, never deleted on a maybe); THIS is the \
OWNERSHIP-REVERIFY axis (the retried create must read back and compare before inferring who \
owns the landed outcome) — compose on a pipeline that both stages an artifact and creates \
through a retryable conditional write. `submission-outcome-unknown-retains-operands-until-confirmed` \
(sec entries_11, B520) — the device-submission operand-retention axis (free-on-unconfirmed is \
deferred); THIS infers a WRONG ownership from a retry's error return — the retained-operand \
law composes downstream of the correct read-back. `batch-retry-ladder-classifies-failure-before-permanent-state` \
(rust_perf entries_64, B331) — the CLASSIFY-BEFORE-RETRY axis (the failure TYPE is classified \
before the re-send ladder); THIS re-verifies the OUTCOME after a retry that reports failure on \
a succeeded op — adjacent family, distinct axis, compose-cite in-rule. DEDUP (live greps \
2026-12-16 at landing HEAD, vocabularies `retry-after|outcome-ownership|AlreadyExists|read back|\
committer.rs|reverifies` across src/domains/*/corpus): ZERO sec owners — the only \
`AlreadyExists` hit is sec entries_04's untrusted-download family (verify-before-promote of a \
DOWNLOADED artifact, not a retried create's ownership); rust_perf entries_117's \
`queued-timeout-parks-place-for-idempotent-retry` owns the queue-PARK axis (admission position \
on retry), not ownership. Detector: none at landing — the ownership inference is a control-flow \
fact (what the commit path does on `AlreadyExists` after a retry) spanning a transport retry \
layer and a committer mapping; a parse-only pass cannot bind the read-back's absence; \
vocabulary-gated, deferred. Suggest-only. UPSTREAM (P113): UNREPORTED — the findings doc's own \
search (2026-11-03, delta-io/delta-rs issues) found no report; the port patch `0001` is \
drafted-not-posted; the same class LANDED upstream elsewhere (lance #7722/#8123, \
tikv/client-rust #555) — open fix space, recorded never auto-filed. Fixture: \
Fixture: \
`fixtures/b542_sec_fixtures.rs` f542_c1 (the trap arm — a retry whose `AlreadyExists` carries \
the attempt's OWN payload re-commits as Conflict in the buggy twin; the fixed twin reads back, \
compares payloads, reports Committed at v; the genuinely-foreign payload still refuses as \
Conflict). Plan 541 / Research 541 (reflex-prover/reflex @ e244672c, MIT; original Rust \
twins, zero source pasted). Batch 542. FACE (Batch 605, Plan 600 / Research 605 — the AMBIGUOUS-APPEND replay-as-reconciler instance + the EMPTY-APPEND FENCING atom, count-neutral): tellus-rs/tellus @ `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-24, quotes byte-verified) — the append-plane sibling of this rule's create plane: tellus/src/persistence/store.rs:32 verbatim: 'conditional on `next_seq_no`, which fences concurrent incarnations' + the ambiguity typed (spawn.rs:612 verbatim: 'append timed out after {0:?}, whether its events were stored is unknown' — AppendFailure::TimedOut leaves the outcome UNKNOWN, the same ambiguous-outcome class this rule's AlreadyExists carries) + the reconciliation docs/persistence.md:213-223 (the replay decides what the timeout could not: the reader replays, sees whether the timed-out append's events actually landed, and reconciles; the ONE case that stays unreconciled surfaces as a typed Conflict at the NEXT conditional append — bounded, never silent). THE NEW ATOM beside the host's read-back law: the EMPTY-APPEND fencing blindness — tellus-persistence-postgres/src/lib.rs:121-139 verbatim: '// The row count cannot reveal the conflict of an empty append!' — a fencing heuristic that keys on rows-affected-count is structurally blind when the append carries ZERO events (zero rows affected on BOTH the success and the conflict path, so the count cannot discriminate): the empty branch must read `MAX(seq_no)` and accept only when the store's last seq equals the writer's `next_seq_no - 1`, else Conflict — the fence is a READBACK at the empty boundary, never a count. Compose: the host owns the retried-create read-back ownership law; the face adds the append-plane ambiguous-outcome + replay-as-reconciler + the empty-append count-blindness atom at the store plane. Batch 605 / Plan 600 / Research 605, count-neutral.".to_string(),
            buggy_code: r#"// delta-rs D1 twin (original reproduction): the committer maps the
// retried create's AlreadyExists to a conflict WITHOUT reading back.
struct Store { versions: std::collections::HashMap<u64, Vec<u8>> }

enum CommitResponse { Committed(u64), Conflict(u64) }

fn create(store: &Store, v: u64, payload: &[u8]) -> Result<(), String> {
    if store.versions.contains_key(&v) { return Err("AlreadyExists".into()); }
    Ok(())
}

// A retryable transport error loses the FIRST attempt's answer; the
// create was applied server-side before the answer was lost.
fn committer(store: &Store, v: u64, payload: &[u8]) -> CommitResponse {
    if create(store, v, payload).is_err() {
        // BUG: infers "another writer has this version" from the error
        // alone — the existing entry is never compared with OUR payload.
        return CommitResponse::Conflict(v);
    }
    CommitResponse::Committed(v)
}"#.to_string(),
            fixed_code: r"// delta-rs D1 fix twin: on AlreadyExists, read the version back and
// compare it with the payload; if it is this attempt's, report Committed.
struct Store { versions: std::collections::HashMap<u64, Vec<u8>> }

enum CommitResponse { Committed(u64), Conflict(u64) }

fn read_back(store: &Store, v: u64) -> Option<&Vec<u8>> {
    store.versions.get(&v)
}

fn committer(store: &Store, v: u64, payload: &[u8]) -> CommitResponse {
    if create(store, v, payload).is_err() {
        // FIX: the landed entry may be OUR attempt answering through its
        // failure precondition — compare payloads before inferring a conflict.
        if read_back(store, v) == Some(&payload.to_vec()) {
            return CommitResponse::Committed(v);
        }
        return CommitResponse::Conflict(v);
    }
    CommitResponse::Committed(v)
}".to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ config-bound-checked-at-intake-not-at-use
        // (InputValidation; suggest-only; Batch 542) ══
        SecRule {
            rule_id: "config-bound-checked-at-intake-not-at-use".to_string(),
            sec_concept: "a public configuration knob (interval, TTL, buffer capacity) crossing a \
public intake boundary (setter/constructor) must be BOUNDED AT INTAKE, never deferred to the \
use site's arithmetic — an unchecked `Duration`/size stored by the setter panics or wraps LATER \
in `Instant + Duration`, `usize` adds or an `assert!`, and the failure lands at the worst \
moment: a REMOTE-triggered one (any inbound request computes the expiry with the stored value). \
THE SOURCE (reflex-prover/reflex @ `e244672c` pin `c7f6215a` re-derived at T0, MIT — \
docs/ghost-log/libp2p/findings.md cases KAD-11/12/13 + docs/ghost-log/smoltcp/findings.md \
TCP-02/03; the verdict's summary ids `KAD-10/11/12` are the findings-doc `KAD-11/12/13`, the \
findings-doc KAD-10 is a DIFFERENT bug — carried as the id correction): the intake shape, \
verbatim — \"`jobs.rs::PutRecordJob::{new, poll}`, `AddProviderJob::{new, poll}`; the values \
come unchecked from `Config::set_replication_interval`, `set_publication_interval` and \
`set_provider_publication_interval` through `Behaviour::with_config` (`behaviour.rs`).\" + the \
release-build law — \"`Duration::MAX` panics earlier, in the constructor: `overflow when adding \
duration to instant` at `jobs.rs:153` / `:274`. `assert!` is not `debug_assert!`, so release \
builds panic too.\" + the remote-trigger — \"The TTLs come unchecked from \
`Config::set_record_ttl` and `Config::set_provider_record_ttl`. Both functions run on every \
inbound PUT_VALUE and ADD_PROVIDER request.\" … \"X panics while computing the record's expiry: \
`overflow when adding duration to instant`\" — and the asymmetric-intake tell (TCP-03), \
verbatim: \"`Socket::new` bounds only the receive buffer | once more than `i32::MAX` octets are \
queued, the next ACK panics in `SeqNumber + usize` … **in release builds too** (an explicit \
`panic!`) | an application with a transmit buffer above 2 GiB that fills it\" — the rx buffer \
IS bounded at intake, the tx is not; one bounded sibling is the signature. REGIME: config \
knobs crossing a public setter/constructor into later unguarded arithmetic — durations, buffer \
capacities, intervals; caller-realism is load-bearing (`Duration::MAX` is the idiomatic \
\"never\", zero intervals legitimate enable/disable postures); strongest form is the \
asymmetric-intake sibling (one direction bounded, the other not). ANTI-REGIMES: a dependency \
whose timer saturates absorbs the value (futures-timer 3.0.4 saturates where 3.0.3 panics — a \
dependency-version-dependent regime, disclosed); the value already validated at startup (the \
telcoin-network #1299 workaround is the fix shape); a REMOTE-ATTACKER-CHOSEN value is a \
different rule (KAD-13 is a hybrid: the config is the defect, the peer only chooses the \
moment). ⛔ ADJUDICATIONS (both directions): the InVeil B539 consensus family (sec entries_12) \
owns the PROTOCOL-state laws (quorum counting, handover adoption, path-scoped writes); THIS \
owns the CONFIG-INTAKE boundary (a value crossing a public setter into deferred arithmetic) — \
different sink, compose on a node whose protocol state machines also take config. \
`request-amplification-guard-before-expensive-path` (sec entries_08, B374) — a caller-controlled \
COUNT driving a per-unit expensive path with a typed 413-class refusal; THIS is a caller-set \
VALUE stored unchecked whose failure is deferred to use time — the amplification rule refuses \
before the expensive path, this bounds at intake; compose on a service with both count and \
config surfaces. DEDUP (live greps 2026-12-16 at landing HEAD, vocabularies \
`config-bound|at-intake|unchecked.*setter|set_.*interval|set_record_ttl|bounded-at-intake` \
across src/domains/*/corpus): ZERO sec owners — no intake-bound rule exists in any sec corpus \
file (the verdict's zero-owner finding re-verified at landing HEAD); the kernel_opt hits are \
GPU tile-size constants (compile-time, not public intake). Detector: none at landing — the \
bound's absence is a control-flow fact over the setter body and the use-site arithmetic; a \
parse-only pass cannot bind \"later arithmetic\" across the store; vocabulary-gated, deferred. \
Suggest-only. UPSTREAM (P113): KAD-11/12 unreported, KAD-13 open for kademlia (the class fixed \
elsewhere: rendezvous #6619 capped remote TTLs; gossipsub CVE-2026-34219); TCP-02 reported as \
smoltcp #1235, still failing on master at the 2026-10-31 re-run; TCP-03 unreported with the \
fix shape named (\"bound the transmit buffer in `Socket::new` as the receive buffer is, or at \
`i32::MAX`\") — open fix space, recorded never auto-filed. Fixture: \
`fixtures/b542_sec_fixtures.rs` f542_c2 (the trap arm — an unchecked TTL setter survives \
intake, the inbound-request expiry computation panics; the fixed twin bounds at intake with a \
typed rejection; the asymmetric arm — the rx-bounded/tx-unbounded sibling — is the tell). \
Plan 541 / Research 541 (reflex-prover/reflex @ e244672c, MIT; original Rust twins, zero \
source pasted). Batch 542. FACE (Batch 601, Plan 595 / Research 601, count-neutral — the RANGE-TABLE second engine instance, feeds the staged Locals-revisit R16 isolation row): jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch) — omlx/server.py `_validate_sampling_params` (:2261-2281, PR #6846) walks a DECLARED range table `_SAMPLING_NUMBER_RANGES` (:2249, min_p/xtc_probability/xtc_threshold/repetition_penalty with per-field bounds), refuses at INTAKE with a typed field-named envelope (InvalidRequestError with `field=name` and the rendered expected bound 'a number between {low} and {high}'), rejecting THAT request only — the engine never dies on a caller's out-of-range temperature; the conditional-field guard (xtc_threshold skipped unless xtc_probability set) is the intake-coupling clause. The face's second-instance evidence for the staged Locals-revisit R16 (request-isolation): the intake bound is what makes the failure PER-REQUEST instead of engine-wide. Batch 601.".to_string(),
            buggy_code: r#"// libp2p KAD-12 + smoltcp TCP-03 twin (original reproduction): the
// setter stores the knob unchecked; the use site's arithmetic panics later.
#[derive(Default)]
struct Config { record_ttl: Option<std::time::Duration> }

impl Config {
    // BUG: no bound at intake — anything the caller passes is stored.
    fn set_record_ttl(&mut self, ttl: std::time::Duration) {
        self.record_ttl = Some(ttl);
    }
}

// Runs on every inbound PUT_VALUE: the expiry arithmetic reads the
// unchecked knob.
fn expiry_of(now: std::time::Instant, cfg: &Config) -> std::time::Instant {
    let ttl = cfg.record_ttl.unwrap_or_default();
    now + ttl // panics on Duration::MAX: "overflow when adding duration to instant"
}"#.to_string(),
            fixed_code: r#"// libp2p KAD-12 + smoltcp TCP-03 fix twin: bound the knob AT INTAKE with
// a typed rejection; the use-site arithmetic then stays in range.
#[derive(Default)]
struct Config { record_ttl: Option<std::time::Duration> }

/// The intake bound: anything past it is rejected where it enters.
const MAX_RECORD_TTL: std::time::Duration = std::time::Duration::from_secs(60 * 60 * 24 * 365);

impl Config {
    fn set_record_ttl(&mut self, ttl: std::time::Duration) -> Result<(), String> {
        // FIX: the bound lives at the setter — the remote-triggered use
        // site can no longer reach an out-of-range value.
        if ttl > MAX_RECORD_TTL {
            return Err(format!("record_ttl {ttl:?} exceeds the {MAX_RECORD_TTL:?} bound"));
        }
        self.record_ttl = Some(ttl);
        Ok(())
    }
}

fn expiry_of(now: std::time::Instant, cfg: &Config) -> std::time::Instant {
    let ttl = cfg.record_ttl.unwrap_or_default();
    now + ttl // in-range by the intake bound
}"#.to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ credit-check-arithmetic-matches-its-saturating-counter
        // (Numerics; suggest-only; Batch 542) ══
        SecRule {
            rule_id: "credit-check-arithmetic-matches-its-saturating-counter".to_string(),
            sec_concept: "a quota/credit CHECK computed from an externally-drivable counter must \
use the SAME saturating arithmetic the counter's own updates use — every update of the counter \
saturates while the check compares with a plain `+`, and the sum of two individually-saturating \
operands can overflow: the check panics (overflow checks on) or silently accepts (off), and a \
peer-driven credit-return path (RESET_STREAM returning its whole final size at once on an \
unread stream) is the amplifier that drives the counter toward `u64::MAX` without sending data. \
THE SOURCE (reflex-prover/reflex @ `e244672c` pin `c7f6215a` re-derived at T0, MIT — \
docs/ghost-log/quinn/findings.md case Q5 \"the connection-level credit check overflows\"; the \
verdict's premise is INVERTED and corrected here: the doc says the counter's adds ARE \
saturating and the CHECK's arithmetic is not): the mechanism, verbatim — \"`received + \
new_bytes > max_data` with a plain `+`, where `received` is the connection's received-bytes \
counter (`data_recvd`). Every update of that counter uses `saturating_add`, and so does every \
growth of the limit (`local_max_data`); the check does not.\" + the amplifier — \"A \
RESET_STREAM consumes its whole final size at once and, on a stream the application has not \
read, returns it at once. With large windows a few frames, without any stream data, take the \
counter close to `u64::MAX`.\" + the two failure postures — \"After four frames the counter is \
2^64 − 4. With overflow checks the fifth panics at `recv.rs:224` … \\\"attempt to add with \
overflow\\\". Without them, the counter and the limit saturate at `u64::MAX` and the frames are \
accepted.\" — and the fix, verbatim: \"The fix is the same saturating arithmetic the counter \
uses (`received.saturating_add(new_bytes) > max_data`).\" REGIME: quota/credit decisions \
computed from an externally-drivable counter whose comparison arithmetic can overflow even \
when every individual update saturates; peer-triggered credit-return is the amplifier. \
ANTI-REGIMES (doc-stated): builds without overflow checks have \"no practical effect: the \
credit the peer would exceed was already granted\" (the law is correctness-bearing under \
overflow checks, defense-in-depth without); small windows (≈2^64/window resets needed, ~16.8M \
for 1 TiB); credit return paced only by the application, never the peer. ⛔ ADJUDICATIONS (both \
directions): `unchecked-wire-arithmetic` (the sec overflow family, B33x-era) — the wire-field \
arithmetic overflow class; THIS is the COUNTER-VS-CHECK consistency law (the defect is that \
the check's arithmetic DISAGREES with the counter's own saturating spelling, not merely that \
arithmetic is unchecked) — compose on a protocol lane with both. \
`credit-check-arithmetic-matches-its-saturating-counter` is sibling to the kernel_opt \
saturating-math rules (entries_gpu_02/03) — GPU tile arithmetic, compile-time shapes, not an \
externally-drivable counter; different domain, cited never merged. DEDUP (live greps \
2026-12-16 at landing HEAD, vocabularies `saturat.*credit|credit.*saturat|saturating_add|\
data_recvd|credit_consumed|max_data` across src/domains/*/corpus): ZERO sec owners — the only \
saturating hits are kernel_opt GPU rules (tile constant arithmetic) and the ane corpus \
(sigmoid-LUT domains); no quota/credit check rule exists in sec. Detector: none at landing — \
the mismatch is a spelling comparison (saturating_add at the counter, plain + at the check) \
across two sites a parse-only pass could TRY to bind but cannot prove the counter is \
externally-drivable; vocabulary-gated, deferred. Suggest-only. UPSTREAM (P113): UNREPORTED — \
the findings doc's own search (2026-11-04, quinn issues/PRs) found none; affected at the pin \
and 0.11.19; the port fix F-Q5 verifies in Verus and passes 352 upstream tests on the patched \
tree, not landed upstream — open fix space, recorded never auto-filed. Fixture: \
`fixtures/b542_sec_fixtures.rs` f542_c3 (the trap arm — the plain-+ check panics when a \
peer-driven credit return pushes the counter past u64::MAX − window; the fixed twin's \
saturating check accepts the same frames exactly as the saturating counter would; the \
anti-regime arm — a peer-paced-only return — never reaches the sum). Plan 541 / Research 541 \
(reflex-prover/reflex @ e244672c, MIT; original Rust twins, zero source pasted). Batch 542.".to_string(),
            buggy_code: r"// quinn Q5 twin (original reproduction): the counter saturates, the
// check does not.
#[derive(Default)]
struct Flow { received: u64, max_data: u64 }

impl Flow {
    // Every counter update saturates…
    fn on_data(&mut self, bytes: u64) {
        self.received = self.received.saturating_add(bytes);
    }
    fn grow_limit(&mut self, bytes: u64) {
        self.max_data = self.max_data.saturating_add(bytes);
    }

    // BUG: …but the credit check uses a plain `+` — the sum of two
    // individually-saturating operands can overflow.
    fn credit_allows(&self, new_bytes: u64) -> bool {
        self.received + new_bytes <= self.max_data
    }
}".to_string(),
            fixed_code: r"// quinn Q5 fix twin: the check uses the same saturating arithmetic the
// counter's own updates use.
#[derive(Default)]
struct Flow { received: u64, max_data: u64 }

impl Flow {
    fn on_data(&mut self, bytes: u64) {
        self.received = self.received.saturating_add(bytes);
    }
    fn grow_limit(&mut self, bytes: u64) {
        self.max_data = self.max_data.saturating_add(bytes);
    }

    fn credit_allows(&self, new_bytes: u64) -> bool {
        // FIX: the check's arithmetic matches the counter's spelling — the
        // externally-drivable sum can no longer overflow the comparison.
        self.received.saturating_add(new_bytes) <= self.max_data
    }
}".to_string(),
            family: SecFamily::Numerics,
        },
        // ══ response-binds-to-request-instance-not-reused-slot
        // (InputValidation; suggest-only; Batch 542) ══
        SecRule {
            rule_id: "response-binds-to-request-instance-not-reused-slot".to_string(),
            sec_concept: "a request/response correlation keyed on a caller-supplied id must bind \
the response to the REQUEST INSTANCE (the round/term it was issued in), never to the id's \
reused slot alone — a caller retries with the SAME context, a delayed echo for an earlier \
round carrying that context validates the reused request AND every request queued before it, \
and those earlier requests may have been queued at a leader that has since been deposed, whose \
reads must never be answered: the late echo short-circuits the leadership check and the \
deposed leader hands out read results at its own stale commit index. THE SOURCE (\
reflex-prover/reflex @ `e244672c` pin `c7f6215a` re-derived at T0, MIT — \
docs/ghost-log/raftrs/findings.md Finding 9 \"a reused read context lets a stale echo answer a \
read at a deposed leader\"; the verdict's \"(raft-rs #600)\" is NOT SUPPORTED anywhere in the \
findings docs and is STRUCK — the upstream table gives Finding 9 = unreported, likely \
conflated with Finding 2's real #595): the mechanism, verbatim — \"`ReadOnly::add_request` \
inserts a request under its context unless that context is pending; `recv_ack(id, ctx)` \
credits an echo to whichever request currently carries `ctx`; `advance(ctx)` pops every \
request queued *up to and including* `ctx` once that one has a quorum. Echoes are matched to \
requests by context alone, with no round or term distinction.\" + \"The requests ahead of the \
reused `X` may have been queued at a leader that has since been deposed. Such requests must \
never be answered: the heartbeat round that would confirm the leadership cannot reach a \
quorum. The late echo for `X` short-circuits that check, and the deposed leader hands out \
`ReadState`s at its own, stale commit index.\" — and the host-side twin, verbatim: \
\"retry_pending_reads reuses the `Uuid`, and a fresh `Uuid` per retry avoids the bug on the \
host side.\" The SIBLING FIX IS LANDED: etcd-io/raft#397 (merged 2026-03-09, reported as \
etcd-io/raft#392) — \"heartbeat contexts become unique per-leader indices, so a late echo can \
only validate reads that were pending when it was sent.\" REGIME: request/response correlation \
on a caller-supplied id that may repeat across rounds at the same authority; the victim is a \
DIFFERENT request queued before the reused one (the reused request itself is answered \
linearizably); the scope spans the library AND the host layer (a host retry re-issuing the \
same id). ANTI-REGIMES: unique-per-round contexts (the etcd fix); correlation carrying \
round/term distinction; a fresh id per host retry; no other request queued ahead of the \
reused id. ⛔ ADJUDICATIONS (both directions): `recv-retries-after-readiness-consumed-by-correlator` \
(sec entries_11, B520) — the internal-correlator POLL/RECV axis (a readiness signal consumed \
between poll and recv); THIS is the CORRELATION-KEY axis (the key itself is reused across \
rounds) — adjacent family, distinct axis, compose-cite in-rule. `response-binds-to-request-instance-not-reused-slot` \
is ALSO sibling to openraft F-O3 (a replication acknowledgement credited with a LATER request's \
sending time — stale-response binding in the timestamp dimension) and libp2p KAD-01/KAD-02 \
(response-not-bound-to-request + delayed-reply-accepted-by-successor-phase, #6877) — the \
same binding family's other witnesses, recorded as the candidate feed, never merged into \
this rule. DEDUP (live greps 2026-12-16 at landing HEAD, vocabularies `reused.*slot|reused.*\
context|request.*instance|correlation.*round|context alone|ReadState` across \
src/domains/*/corpus): ZERO sec owners — the entries_11 correlator rule owns the event-loop \
axis, no reused-id rule exists. Detector: none at landing — the binding is a match arm over \
caller-supplied bytes whose reuse history is runtime state; a parse-only pass cannot see \
rounds; vocabulary-gated, deferred. Suggest-only. UPSTREAM (P113): NOT reported in raft-rs \
\"by decision\" (the findings doc's own wording); the port fix F9 landed on the port branch \
2026-11-01; the etcd SIBLING fix landed (raft#397) — decision content with the landed-sibling \
evidence carried. Fixture: `fixtures/b542_sec_fixtures.rs` f542_c4 (the trap arm — a delayed \
echo for a reused context advances a deposed leader's queued reads; the fixed twin's \
round-distinct context binding refuses the stale echo; the host-side arm — a fresh id per \
retry — avoids the bug at the caller). Plan 541 / Research 541 (reflex-prover/reflex @ \
e244672c, MIT; original Rust twins, zero source pasted). Batch 542.".to_string(),
            buggy_code: r#"// raft-rs Finding 9 twin (original reproduction): echoes match requests
// by context alone; a reused context advances reads queued before it.
#[derive(Default)]
struct ReadIndex { pending: Vec<(u64, Vec<u8>)> } // (leader_term, ctx)

enum Echo { Valid(u64, Vec<u8>) } // (round, ctx)

impl ReadIndex {
    fn add_request(&mut self, term: u64, ctx: &[u8]) {
        // BUG: keyed on the context bytes alone — a retried context lands
        // in the same slot.
        self.pending.push((term, ctx.to_vec()));
    }

    // A delayed echo credits "whichever request currently carries ctx".
    fn advance(&mut self, echo: &Echo) -> Vec<u64> {
        let Echo::Valid(_, ctx) = echo;
        let mut answered = Vec::new();
        // BUG: pops EVERY request up to and including the reused context —
        // including reads queued at a leader that has since been deposed.
        while let Some(pos) = self.pending.iter().position(|(_, c)| c == ctx) {
            let (term, _) = self.pending.remove(pos);
            answered.push(term);
        }
        answered
    }
}"#.to_string(),
            fixed_code: r"// raft-rs Finding 9 fix twin: the echo binding carries the round it was
// issued in; a late echo can only validate reads pending when it was sent.
#[derive(Default)]
struct ReadIndex { pending: Vec<(u64, u64, Vec<u8>)> } // (term, round, ctx)

struct Echo { round: u64, ctx: Vec<u8> }

impl ReadIndex {
    fn add_request(&mut self, term: u64, round: u64, ctx: &[u8]) {
        // FIX: the request is bound to (round, ctx) — the reused context
        // occupies a NEW instance, never the old slot.
        self.pending.push((term, round, ctx.to_vec()));
    }

    fn advance(&mut self, echo: &Echo) -> Vec<u64> {
        let mut answered = Vec::new();
        // FIX: an echo validates only requests of ITS OWN round — the
        // deposed leader's earlier-round reads are never short-circuited.
        self.pending.retain(|(term, round, ctx)| {
            if *round == echo.round && ctx == &echo.ctx {
                answered.push(*term);
                false
            } else {
                true
            }
        });
        answered
    }
}".to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ replayed-op-revalidation-must-not-reject-own-recorded-decision
        // (InputValidation; suggest-only; Batch 542) ══
        SecRule {
            rule_id: "replayed-op-revalidation-must-not-reject-own-recorded-decision".to_string(),
            sec_concept: "a journaled operation's replay-time revalidation must consult the \
system's OWN RECORDED DECISION, never re-run the admission guard against the post-op state — \
the guard validated against PRE-op state, the op's own side effects MUTATED the state the \
guard reads (an abort of transfers marks the transfer's far end dead), and a crash after the \
side effects but before the op's own state change lands leaves the replay re-validating \
against the mutated state and REJECTING the system's own recorded operation: the op stays \
half-applied forever. THE SOURCE (reflex-prover/reflex @ `e244672c` pin `c7f6215a` \
re-derived at T0, MIT — docs/ghost-log/qdrant/findings.md cases E1b (= the verdict's QD-01) \
and E1c (= QD-02); the id mapping carried as the correction): the E1b mechanism, verbatim — \
\"`plan_set_shard_replica_state` has E1's shape. It checks \\\"is this the last active \
replica\\\" on the state before the operation; then, for `Dead`, it aborts the transfers the \
replica takes part in, and an abort marks the destination `Dead`. When the destination was \
Active, a crash after the abort leaves a state in which the replica is the last active one, \
and the replay is rejected.\" + the E1b witness — \"W5 replay after 2 of 5 actions: ok=false, \
reached_goal=false, error: Wrong input: Cannot deactivate the last active replica 42 of shard \
0\" — and the E1c shape + its upstream twin, verbatim: \"After a crash past the discard, the \
replay checks `from_state` against a replica that is no longer `Partial`, and rejects. The \
transfer stays registered, its driver already stopped.\" … \"This is the mechanism of #10885 \
(closed): there, a replica removal aborted a transfer that removed the same replica before \
unregistering it. Its fix, #10887, added `AbortTransferScope::skip_replica`, so that the \
removal's abort leaves the removed replica alone.\" REGIME: journaled/log-replicating \
state-machine ops whose validation guard reads state the op's OWN side effects mutate; \
applies to WAL/log replay, crash recovery, op-seq replay defense — any re-apply path. \
ANTI-REGIMES: the replay is a genuinely NEW op (fresh validation correct); the recorded \
artifact itself is the suspected corruption (integrity/tamper checks SHOULD reject own \
records); the guard reads only externally-supplied inputs the op cannot change. \
Upstream-aware vacuity: qdrant's own `tests/replay.rs` exempts the removal case \"until \
validation is fixed in both implementations\" — the class is acknowledged, not refuted. \
⛔ ADJUDICATIONS (both directions): `account-revival-tombstone-close-discipline` (sec \
entries_06, B424) — the ledger tombstone lifecycle (a closed account is never revived \
through the fresh sentinel); THIS is the REPLAY-time admission law (a recorded decision \
completes across a crash, never re-adjudicated against post-op state) — compose on a \
ledger whose ops also replay. `same-action-different-tree-publish-refused` (sec entries_07, \
B512) — the publish-collision identity law (a DIFFERENT payload under the same key refuses); \
THIS is the op's own recorded decision completing — the collision rule guards a FOREIGN \
writer, this guards the REPLAYER's own journal; compose-cite. DEDUP (live greps 2026-12-16 \
at landing HEAD, vocabularies `replayed-op|revalidation.*recorded|replay.*reject|half-applied|\
from_state|skip_replica` across src/domains/*/corpus): ZERO sec owners — no replay-\
revalidation rule exists in any sec corpus file (the kernel hits are CUDA-graph replay \
perf rules, different domain). Detector: none at landing — the guard's read set vs the \
op's write set is a data-flow fact across the plan/apply/replay split; a parse-only pass \
cannot bind it; vocabulary-gated, deferred. Suggest-only. UPSTREAM (P113): E1b = qdrant \
#12177, status not stated in the doc, fix port-side; E1c = #10885 CLOSED, its #10887 fix \
covered only the removal path, and the summary row notes \"PR #11569 has since fixed this \
path\" — FIXED UPSTREAM POST-PIN, so the E1c half lands as DECISION CONTENT ONLY (never a \
PR lead); the family extensions (E1 = QD-12 #10894, L9 = QD-05 #12178, L13 = QD-13 #11696, \
L14 = QD-11) are recorded as the candidate feed. Fixture: \
`fixtures/b542_sec_fixtures.rs` f542_c5 (the trap arm — a crash after the op's side effect \
leaves the replay re-validating against the mutated state and rejecting its own recorded \
op; the fixed twin's replay consults the recorded decision and completes idempotently; the \
anti-regime arm — a genuinely new op — still validates fresh). Plan 541 / Research 541 \
(reflex-prover/reflex @ e244672c, MIT; original Rust twins, zero source pasted). Batch \
542.".to_string(),
            buggy_code: r#"// qdrant E1b twin (original reproduction): the replay re-runs the
// admission guard against the state the op's own side effects mutated.
#[derive(Clone, Copy, PartialEq)]
enum ReplicaState { Active, Dead }

#[derive(Default, Clone)]
struct Shard { replicas: Vec<ReplicaState> }

enum PlanError { WrongInput(&'static str), Crash }

/// The op: deactivate a replica; for Dead it aborts the transfers the
/// replica takes part in — and the abort marks the destination Dead too.
fn plan_set_shard_replica_state(shard: &Shard, idx: usize) -> Result<Shard, PlanError> {
    // BUG: the guard reads the PRE-op state…
    let active = shard.replicas.iter().filter(|s| **s == ReplicaState::Active).count();
    if active == 1 && shard.replicas[idx] == ReplicaState::Active {
        return Err(PlanError::WrongInput("Cannot deactivate the last active replica"));
    }
    let mut next = shard.clone();
    next.replicas[idx] = ReplicaState::Dead;
    // …then the op's OWN side effect (the transfer abort) flips another
    // replica to Dead — the crash window sits after this line.
    let _ = abort_transfers(&mut next);
    Ok(next)
}

fn abort_transfers(shard: &mut Shard) -> Result<(), PlanError> {
    // A transfer abort marks its destination Dead (the op's side effect).
    if let Some(dest) = shard.replicas.iter_mut().find(|s| **s == ReplicaState::Active) {
        if shard.replicas.iter().filter(|s| **s == ReplicaState::Active).count() > 1 {
            *dest = ReplicaState::Dead;
        }
    }
    Ok(())
}

// Replay: re-runs the guard against the MUTATED state.
fn replay(shard: &Shard, idx: usize) -> Result<Shard, PlanError> {
    plan_set_shard_replica_state(shard, idx)
}"#.to_string(),
            fixed_code: r#"// qdrant E1b fix twin: the replay consults the RECORDED decision and
// completes idempotently; the abort scope skips the op's own replica.
#[derive(Clone, Copy, PartialEq)]
enum ReplicaState { Active, Dead }

#[derive(Default, Clone)]
struct Shard { replicas: Vec<ReplicaState> }

enum PlanError { WrongInput(&'static str), Crash }

/// The recorded decision: this op was ADMITTED pre-crash — the journal
/// carries it, so the replay completes it, never re-adjudicates it.
fn replay_recorded(shard: &Shard, idx: usize, recorded: bool) -> Result<Shard, PlanError> {
    let mut next = shard.clone();
    next.replicas[idx] = ReplicaState::Dead;
    // FIX: the abort scope SKIPS the op's own replica (the #10887 shape) —
    // the op's side effect can no longer flip the state its own guard read.
    let _ = abort_transfers_skip(&mut next, idx);
    if recorded {
        return Ok(next); // the recorded decision completes across the crash
    }
    Ok(next)
}

fn abort_transfers_skip(shard: &mut Shard, own: usize) -> Result<(), PlanError> {
    for (i, s) in shard.replicas.iter_mut().enumerate() {
        if i != own && *s == ReplicaState::Active
            && shard.replicas.iter().filter(|x| **x == ReplicaState::Active).count() > 1
        {
            *s = ReplicaState::Dead;
        }
    }
    Ok(())
}

// A genuinely NEW op (not recorded) still validates fresh — the
// anti-regime is preserved.
fn plan_set_shard_replica_state(shard: &Shard, idx: usize) -> Result<Shard, PlanError> {
    let active = shard.replicas.iter().filter(|s| **s == ReplicaState::Active).count();
    if active == 1 && shard.replicas[idx] == ReplicaState::Active {
        return Err(PlanError::WrongInput("Cannot deactivate the last active replica"));
    }
    replay_recorded(shard, idx, false)
}"#.to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
