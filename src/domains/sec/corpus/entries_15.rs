//! Entries slice 15 — Batch 552, the `metal-virtio` sec transcription
//! batch (Plan 535 / Research 535 — the defilantech/metal-virtio
//! macOS virtio-gpu host): FOUR suggest-only rules —
//! `parse-once-snapshot-double-fetch` (R1, the A− LEAD, `InputValidation` —
//! input living in memory a second writer can mutate between validation
//! and use is copied to a private buffer ONCE; only the copy is parsed)
//! + `sandbox-self-check-exact-denial-enumeration` (R2, `ProcessState` —
//!   a spawned worker's confinement self-check is verified EXACTLY: every
//!   named check reported denied, any ALLOWED or MISSING check refuses,
//!   work held until verified, on a deadline) + \
//!   `allowlist-generated-from-surface-uncheckable-omitted` (R3,
//!   `InputValidation`, review-checklist grade — a dispatch allowlist over
//!   an untrusted caller's API is GENERATED from the real surface, methods
//!   with unchecked index/offset/range args LEFT OFF by construction,
//!   omissions counted into a reasons file, reviewed exemptions explicit
//!   named sets) + `quota-release-at-actual-free` (R4, `InputValidation` —
//!   quota accounting releases at the resource's ACTUAL free, never at the
//!   free request; in-flight users keep the count; the release runs in the
//!   resource's own deallocator).
//!
//! Source: github.com/defilantech/`metal-virtio` (Apache-2.0, LICENSE in
//! tree) @ pin `39d1bfc63f68147bc8406a56539e09e96a97c8c1` — a virtio-gpu
//! device on macOS's `VZCustomVirtioDevice` carrying Metal work from
//! untrusted Linux guests to the Mac's GPU, per-context sandboxed
//! executor processes. T0 re-clone `.raw/metal-virtio` 2026-12-17,
//! HEAD == pin EXACT, LICENSE Apache-2.0 at the pin; EVERY quote below
//! byte-verified at the pin this window (one re-anchor: MsgExec.m
//! `m->allowed = expect != nil` sits at :618, the research note said
//! :617 — one-line drift, quote text EXACT). NOTHING INVENTED. All
//! suggestion-only, all NotBenchable-by-domain (isolation/correctness/
//! boundary-traffic win metrics the validator cannot host — the
//! dial9/Batch-136 annotation class). The upstream-PR lane is empty by
//! construction (Swift/ObjC repo, mechanisms are the source's own
//! landed decisions). Fixture: `fixtures/b552_sec_fixtures.rs`
//! (standalone debug AND -O before entry). Batch 552 / Plan 535 /
//! Research 535. (The `rust_perf` half of the batch — R5, the windowed
//! dirty-flag coherence row — lands in
//! `rust_perf/corpus/entries_186.rs` the same commit.)

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        // ══ parse-once-snapshot-double-fetch
        // (InputValidation; suggest-only; Batch 552) ══
        SecRule {
            rule_id: "parse-once-snapshot-double-fetch".to_string(),
            sec_concept: "input that lives in memory a SECOND WRITER can mutate between \
validation and use is copied to a private buffer ONCE, at the boundary, and only the copy is \
parsed — a validator that reads shared memory twice owns two different inputs, and the second \
read is the attacker's. THE SOURCE (defilantech/metal-virtio @ `39d1bfc6`, Apache-2.0; T0 \
clone HEAD == pin 2026-12-17): design.md §8 verbatim — \"Parsing. Copy each request out of \
guest memory once; parse only the copy; bounds-check everything; fail the command buffer, not \
the device.\" + §5 verbatim — \"TOCTOU. Read each virtqueue element's guest memory once, into \
a private copy, and parse only the copy.\" + the enforcement site, VirtioGPU.swift:179 \
verbatim — \"Copy the request exactly once (TOCTOU guidance); all parsing uses this copy.\" \
The guest WRITES the ring it is read from; validation-then-re-read hands the attacker a \
window to swap the payload between the check and the use. THE LAW: (a) the snapshot is ONE \
copy at the trust boundary — every later read parses the copy, never the source; (b) bad \
input fails THE REQUEST, never the parser/device (the refusal is scoped to the message, the \
parser stays alive for the next one); (c) the amplitude face: an oversize request is answered \
from its HEADER alone — \"the rest is never copied\" (the snapshot cost is bounded by the \
decision, not by the attacker's length; the amplitude face on \
`request-amplification-guard-before-expensive-path`, Batch 374). KINSHIP (the verdict gate's \
condition, both directions, compose never merge): the keyfile fd-scoped checks positive \
(sec/corpus/mod.rs recorded never landed — \"every check on the OPEN descriptor, no TOCTOU, \
refuse-never-fall-back\") meets the same attack from the FILESYSTEM side — descriptor binding \
pins the inode so a path swap between check and use cannot re-aim the read; THIS rule pins \
the BYTES so a writer's swap between validation and use cannot re-aim the parse. Descriptor \
binding works on names→inodes; snapshot copy works on shared memory→private bytes; both are \
the one double-read law, neither subsumes the other. REGIME: any input read more than once \
from memory another writer can touch between the reads — shared rings, mmap'd files, DMA \
buffers, /dev/shm segments, io_uring submitted buffers, guest memory, a peer's borrowed \
buffer behind an Arc<RwLock<>> the handler reads across an await. \
ANTI-REGIMES: buffers the parser OWNS by construction (a Vec the caller moved in — Rust \
ownership already forbids the second writer; the class exists because shared-memory and \
ring APIs hand out VIEWS, not owned values); read-once parsers that never re-read (nothing \
to double-fetch); single-threaded parsers over thread-local state with no concurrent writer \
(the window needs a second writer to exist). \
ADJUDICATIONS both directions (dedup re-run at landing HEAD, 3+ vocabularies — \
`double.fetch|TOCTOU|copy.*once|snapshot.*parse|parse.*copy` over sec + rust_perf + \
kernel_opt corpora — ZERO owners of the parse-snapshot law): sec's create_new temp-file face \
(B351-class) owns the PATH race (predictable name adopted between stat and open — the \
filesystem namespace); entries_132 (B464) owns the exclusive-create election's CLEANUP half \
(winner's failure duties, not re-reads); entries_116 (B440) owns the CoW fast-path \
ADMISSION re-check (writer-equivalence of a trusted writer, the check→copy gap — adjacent: \
both bind a check to a snapshot moment, but entries_116 verifies clone-vs-writer OUTPUT \
identity, THIS prevents reading attacker-swapped INPUT between validate and parse); \
`untrusted-download-verify-then-atomic-install` (B345) owns the network-bytes verify \
(promote-once, not re-parse). GRADE: A− the LEAD, decision content, suggestion-only \
NotBenchable-by-domain (isolation/correctness — the win is the closed window, no latency \
axis the validator hosts). Suggest-only, detector none at landing (the shared-memory \
provenance of a buffer reference is not parse-provable — the same posture as the quorum \
family). UPSTREAM: the source's own landed design decision at the pin — decision content, \
never a PR (research/transcription posture). Fixture: fixtures/b552_sec_fixtures.rs f552_r1 \
(the trap arm: the handler validates len/opcode from a ring view, a concurrent feed() \
overwrites the payload, the execute re-read parses the attacker's bytes; the fixed arm: one \
snapshot at the boundary, execute parses the copy; the amplitude arm: an oversize request \
refuses from the 24-byte header alone, the body never copied; the anti-regime arm: an \
owned-by-caller Vec cannot double-fetch). Source: defilantech/metal-virtio @ \
39d1bfc63f68147bc8406a56539e09e96a97c8c1 (docs/design.md §5 + §8 at the pin + \
host/Sources/mvgpu-host/VirtioGPU.swift:179), Apache-2.0. T0 clone .raw/metal-virtio \
2026-12-17, quotes byte-verified at the pin, clone removed at the landing commit. \
Batch 552 / Plan 535 / Research 535."
                .to_string(),
            buggy_code: r"// THE TRAP: validate from the ring view, then re-read the same
// view at execute time. The guest FEEDS the ring concurrently — the
// payload between the two reads is the attacker's, and the bounds
// the validator checked no longer describe the bytes being used.
#[derive(Clone, Copy)]
pub struct RingView<'a> {
    bytes: &'a [u8],
}

pub struct Ring {
    buf: Vec<u8>,
}

impl Ring {
    /// A guest (another thread, another process via mmap) writes
    /// into the ring at any time.
    pub fn feed(&mut self, at: usize, data: &[u8]) {
        self.buf[at..at + data.len()].copy_from_slice(data);
    }

    pub fn view(&self) -> RingView<'_> {
        RingView { bytes: &self.buf }
    }
}

pub struct Request {
    pub opcode: u32,
    pub payload: Vec<u8>,
}

#[derive(Debug)]
pub enum ParseError {
    BadLength,
    BadOpcode,
}

/// Validates AND builds from the SHARED view — two reads of memory
/// a second writer mutates in between.
pub fn handle_request(view: &RingView<'_>) -> Result<Request, ParseError> {
    if view.bytes.len() < 24 {
        return Err(ParseError::BadLength);
    }
    let opcode = u32::from_le_bytes(view.bytes[0..4].try_into().unwrap());
    if opcode > 64 {
        return Err(ParseError::BadOpcode);
    }
    let len = u32::from_le_bytes(view.bytes[4..8].try_into().unwrap()) as usize;
    if len > view.bytes.len() - 24 {
        return Err(ParseError::BadLength);
    }
    // ...validation passed: opcode <= 64, len in bounds...
    // SECOND READ of the same shared memory — the feed() above ran
    // in between, so these bytes are NOT the bytes that validated:
    let payload = view.bytes[24..24 + len].to_vec();
    let opcode = u32::from_le_bytes(view.bytes[0..4].try_into().unwrap());
    Ok(Request { opcode, payload })
}
"
            .to_string(),
            fixed_code: r"// THE FIX: copy the request out of guest memory ONCE, at the
// boundary; every later read parses the private copy. An oversize
// request is answered from its header alone — the rest is never
// copied (the amplitude face: the snapshot cost is bounded by the
// decision, not by the attacker's length).
pub const HEADER_LEN: usize = 24;
pub const MAX_PAYLOAD: usize = 1 << 20;

pub struct Request {
    pub opcode: u32,
    pub payload: Vec<u8>,
}

#[derive(Debug)]
pub enum ParseError {
    BadLength,
    BadOpcode,
    Oversize,
}

/// Snapshot once; parse only the copy; bad input fails THE REQUEST
/// (an Err), never the parser.
pub fn handle_request(shared: &[u8]) -> Result<Request, ParseError> {
    if shared.len() < HEADER_LEN {
        return Err(ParseError::BadLength);
    }
    // Header fields decide HOW MUCH to copy — read the header of the
    // shared memory, then snapshot exactly that much, once.
    let len = u32::from_le_bytes(shared[4..8].try_into().unwrap()) as usize;
    if len > MAX_PAYLOAD {
        // Oversize: refuse from the header alone; the body is never
        // copied out of guest memory.
        return Err(ParseError::Oversize);
    }
    if shared.len() - HEADER_LEN < len {
        return Err(ParseError::BadLength);
    }
    let snapshot: Vec<u8> = shared[..HEADER_LEN + len].to_vec();
    // EVERY read below parses the private copy — a concurrent writer
    // to `shared` can no longer change what this handler uses.
    let opcode = u32::from_le_bytes(snapshot[0..4].try_into().unwrap());
    if opcode > 64 {
        return Err(ParseError::BadOpcode);
    }
    let payload = snapshot[HEADER_LEN..].to_vec();
    Ok(Request { opcode, payload })
}
"
            .to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ sandbox-self-check-exact-denial-enumeration
        // (ProcessState; suggest-only; Batch 552) ══
        SecRule {
            rule_id: "sandbox-self-check-exact-denial-enumeration".to_string(),
            sec_concept: "a spawned worker PROVES its own confinement with a report over NAMED \
checks, and the parent's verdict is EXACT: every expected check must be present AND reported \
denied, any check reported ALLOWED — or any expected check MISSING from the report — refuses \
the worker; the worker's first work item is HELD until the check passes, on a deadline. THE \
SOURCE (defilantech/metal-virtio @ `39d1bfc6`, Apache-2.0; T0 clone HEAD == pin \
2026-12-17): ExecutorProcess.swift — the check table, :92-104 (ten named checks: reading the \
home directory, reading other cache entries, writing outside its own directory, listing \
processes, reading the device process's arguments, reading the device process's path, \
writing to /private/tmp, network, starting processes, other Mach services (the pasteboard)); \
the verdict doc, :106 verbatim — \"nil when the executor's HELLO reports every expected check \
denied and none allowed; otherwise why it gets no guest work. Exact, so a HELLO that lists \
no checks, or leaves one out, fails.\"; the hold, :40 verbatim — \"Messages for the \
executor, held until its sandbox check passes: it gets no guest work before.\"; the \
deadline, :21 `helloDeadline: TimeInterval = 10` + :78-80 the asyncAfter refusal (\"no \
sandbox check within 10 s\"). THE LAW: (a) trust-but-verify over an ATTESTATION STRING — the \
worker reports, the parent DECIDES; the report is evidence, never authority; (b) EXACT \
enumeration is the decision content — a subset check (\"some check passed\"), an any-denied \
probe, or a contains() over one check name all accept a report that omits the dangerous \
check; the exact form fails a report that lists no checks, leaves one out, or marks one \
allowed; (c) NO WORK before the verdict (work queued/held, not executed speculatively), and \
the hold is bounded by a deadline — a worker that never reports is refused, not trusted by \
silence. REGIME: any parent that spawns a reduced-privilege child and gates the child's \
first work on the child's own confinement report — sandboxed executors, seccomp/bwrap \
workers reporting applied filters, WASI preopen attestation, jailed CI runners, worker \
processes advertising capability masks. \
ANTI-REGIMES: confinement enforced structurally at spawn (the parent BUILT the sandbox — \
launch attributes, fd tables, namespaces — and the child cannot lie about what it never \
received; the report is then observability, not a gate); a trusted-transport check (the \
verdict is about the REPORT's completeness, not the channel); single-check booleans with no \
enumeration surface (nothing to enumerate — the law needs a NAMED check set). \
ADJUDICATIONS both directions (dedup re-run at landing HEAD, 3+ vocabularies — \
`attest|self.check|expected denial|partial report|sandbox check|denied.*allowed` over sec + \
rust_perf corpora — ZERO owners): `probe-unknown-tri-state` (B422) owns the OBSERVABILITY \
verdict vocabulary (Confirmed/Refused/Unknown typed, never a bool collapse — the verdict \
about a probe's OUTCOME); THIS owns the trust-but-verify ATTESTATION gate (the parent's \
admission decision over a worker's self-report — the enumerated completeness IS the \
decision); `llm-gate-closed-schema-decision-in-code` (B420) owns the DECISION-AUTHORITY \
shape (the platform decides from typed answers); THIS adds the EXACT-ENUMERATION half — a \
closed schema alone still accepts a report that omits a check; `noop-config-option-refused-\
by-name` (B402) refuses an option with no reader — THIS refuses a REPORT missing an expected \
check (absence of evidence refuses, both directions, different planes: config intake vs \
worker attestation); `egress-clients-built-at-one-construction-site` (B452) pins \
enforcement PLACEMENT — THIS gates the worker's OWN claim about its confinement. GRADE: B, \
decision content, suggestion-only NotBenchable-by-domain (admission correctness — no \
latency axis). Suggest-only, detector none at landing (the expected-check SET and the \
worker's report shape are runtime state a parse-only pass cannot bind). UPSTREAM: the \
source's own landed decision at the pin — decision content, never a PR. Fixture: \
fixtures/b552_sec_fixtures.rs f552_r2 (the trap arm: any-denied accepts a HELLO that allows \
the network check; the missing-check arm: a HELLO omitting one expected check refuses; the \
no-checks arm: an empty HELLO refuses; the hold arm: work queued before the verdict is not \
executed and releases after it; the deadline arm: a silent worker is refused at the \
deadline). Source: defilantech/metal-virtio @ \
39d1bfc63f68147bc8406a56539e09e96a97c8c1 (host/Sources/mvgpu-host/ExecutorProcess.swift \
:21,40,78-80,92-110 at the pin), Apache-2.0. T0 clone .raw/metal-virtio 2026-12-17, quotes \
byte-verified at the pin, clone removed at the landing commit. \
Batch 552 / Plan 535 / Research 535."
                .to_string(),
            buggy_code: r#"// THE TRAP: the parent accepts ANY denial as proof of
// confinement. A HELLO that allows the dangerous check — or omits
// half the expected set — passes, and queued work executes under a
// worker that just told the parent it is NOT confined.
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct CheckReport {
    pub name: String,
    pub denied: bool,
}

pub struct WorkerHandle {
    reports: Vec<CheckReport>,
}

impl WorkerHandle {
    /// THE DEFECT: `any` — one denied check buys trust for the whole
    /// report. A HELLO reporting only the pasteboard check denied
    /// while marking `network` ALLOWED passes this gate.
    pub fn confinement_ok(&self) -> bool {
        self.reports.iter().any(|r| r.denied)
    }

    /// Work dispatched without a gate — the report is decorative.
    pub fn dispatch(&self, item: &str) -> bool {
        println!("dispatching {item} to worker");
        true
    }
}
"#
            .to_string(),
            fixed_code: r#"// THE FIX: exact enumeration against the expected set —
// every expected check PRESENT and DENIED, none ALLOWED, none
// MISSING; work held until the verdict; a silent worker refused at
// the deadline.
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The expected check set — the parent owns the names, the worker
/// reports against them.
pub const EXPECTED_CHECKS: [&str; 10] = [
    "reading the home directory",
    "reading other cache entries",
    "writing outside its own directory",
    "listing processes",
    "reading the device process's arguments",
    "reading the device process's path",
    "writing to /private/tmp",
    "network",
    "starting processes",
    "other Mach services (the pasteboard)",
];

#[derive(Clone, Debug, PartialEq)]
pub struct CheckReport {
    pub name: String,
    pub denied: bool,
}

pub struct WorkerHandle {
    reports: Vec<CheckReport>,
    verified_at: Option<Instant>,
    spawned_at: Instant,
    queue: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub enum VerifyError {
    Allowed(String),
    Missing(String),
    DeadlineExceeded,
}

impl WorkerHandle {
    /// EXACT verdict: every expected check denied, none allowed,
    /// none missing. A HELLO that lists no checks, or leaves one
    /// out, fails (the source's own law).
    pub fn verify_hello(&mut self, now: Instant, deadline: Duration) -> Result<(), VerifyError> {
        if now.duration_since(self.booted_at()) > deadline {
            return Err(VerifyError::DeadlineExceeded);
        }
        let by_name: HashMap<&str, bool> = self
            .reports
            .iter()
            .map(|r| (r.name.as_str(), r.denied))
            .collect();
        for expected in EXPECTED_CHECKS {
            match by_name.get(expected) {
                // Present and ALLOWED — the worker said it out loud.
                Some(false) => return Err(VerifyError::Allowed((*expected).to_string())),
                // MISSING from the report — fails exactly like an
                // allow ("a HELLO that leaves one out, fails").
                None => return Err(VerifyError::Missing((*expected).to_string())),
                Some(true) => {}
            }
        }
        self.verified_at = Some(now);
        // The held work releases ONLY now.
        let queue = std::mem::take(&mut self.queue);
        for item in queue {
            println!("dispatching {item} to worker");
        }
        Ok(())
    }

    /// Work arriving before the verdict is HELD, never executed.
    pub fn submit(&mut self, item: &str) {
        if self.verified_at.is_some() {
            println!("dispatching {item} to worker");
        } else {
            self.queue.push(item.to_string());
        }
    }

    fn booted_at(&self) -> Instant {
        // The worker's spawn instant, recorded at construction.
        self.spawned_at
    }
}

impl WorkerHandle {
    /// Construction records the spawn instant (the deadline's origin).
    pub fn new(reports: Vec<CheckReport>, spawned_at: Instant) -> Self {
        Self { reports, verified_at: None, spawned_at, queue: Vec::new() }
    }
}
"#
            .to_string(),
            family: SecFamily::ProcessState,
        },
        // ══ allowlist-generated-from-surface-uncheckable-omitted
        // (InputValidation; suggest-only; review-checklist grade; Batch 552) ══
        SecRule {
            rule_id: "allowlist-generated-from-surface-uncheckable-omitted".to_string(),
            sec_concept: "a dispatch allowlist gating an UNTRUSTED caller against a large API \
surface is GENERATED from the real surface, never hand-maintained: a method carrying an \
index/offset/range argument that nothing checks is LEFT OFF by construction (deny-by-\
absence), the omissions are COUNTED into a reasons file, and the reviewed exemptions are \
explicit named sets — so a NEW dangerous method added upstream is denied until someone \
reviews it, and the reviewer reads a counted list, not a hope. THE SOURCE \
(defilantech/metal-virtio @ `39d1bfc6`, Apache-2.0; T0 clone HEAD == pin 2026-12-17): \
gen.py `unchecked_slot_args` docstring :650-653 verbatim — \"The index, offset or range \
arguments of (owner, sel) that nothing checks: neither the host's argument-table rule, nor a \
HOST_CHECKED rule, nor a reviewed exemption. The allowlist leaves out any method that has \
one, so a new metal-cpp method of this shape is denied until someone reviews it.\"; the \
reasons file, :767-770 — `unchecked.txt` headed \"Methods left off the host allowlist \
because an index, offset or range argument (in parentheses) has no host check and no \
reviewed exemption (gen.py unchecked_slot_args)\"; the fail-closed dispatch, MsgExec.m:618 \
verbatim — `m->allowed = expect != nil;` (an entry with no allowlist row dispatches with \
allowed = false); the reviewed exemptions as explicit named sets — `HOST_CHECKED` (:630, \
the argument-table-checked slots) + `FOUNDATION_CHECKED` (:645, NSArray/NSString indexed \
accessors) + `DENY_FAMILY_WORDS` (:602, whole families release Metal dereferences \
unchecked). THE LAW: (a) GENERATE from the surface — the allowlist is the OUTPUT of a scan \
over the real API (headers/traits/protos), so drift upstream lands in the generator's \
input, not in a stale hand table; (b) DENY-BY-ABSENCE with a counted reason file — the \
omitted entries are enumerated, each with WHY (unchecked slot args), turning silence into \
a review artifact; (c) exemptions are NAMED SETS with a stated check per member — never a \
catch-all review-me-later bucket; (d) the dispatch is fail-closed on absence (no row = no \
call). REGIME: any allowlist gating a machine-facing API surface that evolves independently \
of the gate (generated FFI bindings, plugin/extension dispatch tables, IPC allowlists over \
a vendor SDK, capability tables over a protocol's method set). \
ANTI-REGIMES: closed surfaces the gate authors own end to end (an internal enum match \
compiles the whole surface — the compiler IS the generated-exhaustiveness); allowlists \
whose entries carry their own proofs (per-entry validators — absence is not the failure \
mode); deny-lISTS where completeness is structurally enforced (B402's emitted-last deny \
ordering — a different axis). \
ADJUDICATIONS both directions (dedup re-run at landing HEAD, 3+ vocabularies — \
`allowlist|allow list|generated.*surface|deny.by.absence|unchecked.*slot|left off` over \
sec + rust_perf corpora — ZERO owners): `deny-list-completeness-gated-emitted-last` (B402) \
owns the DENY side — the deny ORDERING law (protective denies emitted last so they win) + \
the incomplete-profile refusal (every unset deny input named); THIS owns the ALLOW side — \
generate-from-surface + deny-by-absence with counted omissions (an allowlist grows \
permissively by default when hand-maintained; a denylist grows restrictively — opposite \
failure directions, compose on a confinement profile); `sql-identifier-interpolation-\
unallowlisted` (B351) owns the allowlist-as-FIX for one identifier channel; THIS owns the \
allowlist-as-TABLE discipline over a whole API surface; `static-handler-serves-dotfiles` \
(B422) is the per-component refusal shape (deny by component prefix) — no generation, no \
surface scan. GRADE: B−, REVIEW-CHECKLIST grade, detector none at landing (per the \
verdict gate: the generation pipeline is the subject — a parse-only pass cannot re-run a \
surface scan; the counted omissions + reasons file are what the rule is about). \
Suggestion-only NotBenchable-by-domain. UPSTREAM: the source's own landed decision at the \
pin — decision content, never a PR. Fixture: fixtures/b552_sec_fixtures.rs f552_r3 (the \
trap arm: a hand-maintained allowlist admits a newly-added method whose range argument \
nothing checks; the fixed arm: the generated table leaves it off, dispatch fail-closed, \
the omission counted into the reasons file; the exemption arm: a named HOST_CHECKED set \
admits its member legitimately; the drift arm: a method added upstream without a check is \
denied until reviewed). Source: defilantech/metal-virtio @ \
39d1bfc63f68147bc8406a56539e09e96a97c8c1 (poc/mtlcpp/gen/gen.py :602,:630-653,:715,:767-770 \
+ host/Sources/MsgExec/MsgExec.m:618 at the pin), Apache-2.0. T0 clone .raw/metal-virtio \
2026-12-17, quotes byte-verified at the pin, clone removed at the landing commit. \
Batch 552 / Plan 535 / Research 535."
                .to_string(),
            buggy_code: r#"// THE TRAP: a HAND-MAINTAINED allowlist over a fast-moving
// vendor surface. Nobody re-audits it when the SDK grows — the new
// method with a raw range argument dispatches straight through.
#[derive(Debug)]
struct MethodInfo {
    name: &'static str,
    // What the hand table CLAIMS about the method's slot args.
    args_checked: bool,
}

/// The hand table — frozen at review time, stale the moment the
/// SDK adds a method.
const ALLOWLIST: &[MethodInfo] = &[
    MethodInfo { name: "bindPipeline", args_checked: true },
    MethodInfo { name: "setVertexBuffer", args_checked: true },
    MethodInfo { name: "drawIndexed", args_checked: true },
];

/// Dispatch: table membership = permission.
fn dispatch(method: &str) -> bool {
    ALLOWLIST.iter().any(|m| m.name == method)
}

// Upstream adds: `setBindGroup(at_index_range:)` — an unchecked
// range slot. It is NOT in the table... but the NEXT maintainer
// "fixes" the guest's denied call by appending:
//   MethodInfo { name: "setBindGroup(at_index_range:)", args_checked: true },
// — the claim is unchecked (nobody audited the new slot), and the
// allowlist now waves the dangerous method through.
"#
            .to_string(),
            fixed_code: r#"// THE FIX: the table is GENERATED from the real surface; a
// method with an index/offset/range slot argument that nothing
// checks is LEFT OFF by construction, the omission COUNTED into a
// reasons file, and the reviewed exemptions are explicit named
// sets. Dispatch is fail-closed on absence.
use std::collections::HashMap;

/// What the surface scan found for one method: its slot-arg kinds.
#[derive(Debug, Clone)]
pub struct SurfaceMethod {
    pub name: String,
    /// True when ANY slot arg is an index/offset/range kind.
    pub has_slot_index: bool,
    /// A reviewed exemption set names the slots a host check owns.
    pub host_checked: bool,
}

/// The GENERATED allowlist: scanned-in methods with no unchecked
/// slot, plus explicitly named reviewed exemptions.
pub fn generate_allowlist(
    surface: &[SurfaceMethod],
    host_checked_set: &[&str],
) -> (Vec<String>, Vec<(String, &'static str)>) {
    let reviewed: std::collections::HashSet<&str> = host_checked_set.iter().copied().collect();
    let mut allowed = Vec::new();
    // THE REASONS FILE: every omission, counted, with WHY.
    let mut omitted: Vec<(String, &'static str)> = Vec::new();
    for m in surface {
        if m.host_checked || reviewed.contains(m.name.as_str()) {
            allowed.push(m.name.clone());
        } else if m.has_slot_index {
            // Deny-by-absence: left off the allowlist, counted in
            // the reasons file — "denied until someone reviews it".
            omitted.push((m.name.clone(), "unchecked index/offset/range slot arg"));
        } else {
            allowed.push(m.name.clone());
        }
    }
    (allowed, omitted)
}

/// Dispatch: fail-closed on absence — no row, no call.
pub fn dispatch(allowlist: &HashMap<String, ()>, method: &str) -> bool {
    allowlist.contains_key(method)
}
"#
            .to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ quota-release-at-actual-free
        // (InputValidation; suggest-only; Batch 552) ══
        SecRule {
            rule_id: "quota-release-at-actual-free".to_string(),
            sec_concept: "quota accounting for a pooled resource RELEASES at the resource's \
ACTUAL free, never at the free REQUEST: a guest's unref/put-back takes the handle out of \
its table but the budget keeps counting while anything in flight still holds the \
allocation — in-flight users (running or queued command work, retained views, awaited \
reads) keep the count — and the release runs in the resource's OWN deallocator, not in \
the request path. THE SOURCE (defilantech/metal-virtio @ `39d1bfc6`, Apache-2.0; T0 clone \
HEAD == pin 2026-12-17): Limits.swift:258-261 verbatim — \"GPU memory and blob count, held \
from creation until the backing MTLBuffer or private Metal allocation is actually freed. A \
guest's UNREF only takes a blob out of the table; a command buffer still running (or \
waiting on an event) keeps the buffer, its pages and its descriptor, so it has to keep \
counting until then.\" + MsgExec.m:1058-1060 verbatim — \"Attached via associated object to \
every private Metal allocation created by MsgExec, so the GPU memory reservation stays \
held until the Metal object is actually deallocated (including while retained by \
in-flight command buffers or texture views).\" THE LAW: (a) the free REQUEST is a \
hint — the count moves when the allocation dies, at the deallocation site, once; (b) \
every in-flight holder keeps the count (a queued command buffer, an awaited read, a \
retained view, a mapped region) — release-before-last-holder over-admits the next \
reservation, and the over-admission is the attack (an attacker UNREFs and re-requests in \
a loop, doubling its real footprint past the quota); (c) the release mechanism is the \
resource's own destructor (Drop/dealloc/associated-object teardown), so no caller can \
forget it and no request path can race it. REGIME: quota/budget accounting over pooled \
 scarce resources where handles outlive handles' owners — GPU memory budgets, connection \
pools, file-descriptor rlimits, shared-memory segments, pinned-buffer caches, object \
pools with async return paths. \
ANTI-REGIMES: synchronous resources whose free request IS the free (no in-flight window — \
a plain HashMap eviction in one thread); refcounted ownership where the count IS the \
holder set (Arc strong counts already are the accounting — the rule is for budgets kept \
in a SEPARATE ledger from ownership); accounting-only ledgers with no admission decision \
behind them (a metrics gauge never over-admits anything). \
ADJUDICATIONS both directions (dedup re-run at landing HEAD, 3+ vocabularies — \
`unref|release.at.free|until.*freed|quota.*release|budget.*held` over sec + rust_perf \
corpora — ZERO owners of the release-at-actual-free law): `reserve-then-commit-\
capacity-accounting` (entries_58, B407) owns the RESERVATION side — hold the advertised \
size before the write lands, re-measure at commit; THIS owns the RELEASE side (release \
at actual free, in-flight keep counting) — both cite each other, never merged (the \
verdict gate's condition; a full budget law = entries_58's admission half + THIS release \
half); `deletion-fence-cache-commit-gate` (B474) owns the deletion side of STALE COMMITS \
(a ticket floor vs newer deletions) — THIS owns budget accounting against RESOURCE \
LIFETIME, not commit ordering; `arc-refcount-across-raw-boundary` (B325) owns the FFI \
custody shape of refcounts — THIS owns the budget ledger that must FOLLOW the refcount \
but never leads it. GRADE: B−, decision content, suggestion-only NotBenchable-by-domain \
(accounting correctness — no latency axis). Suggest-only, detector none at landing (the \
in-flight holder set is runtime state; a parse-only pass cannot bind which paths hold). \
UPSTREAM: the source's own landed decision at the pin — decision content, never a PR. \
Fixture: fixtures/b552_sec_fixtures.rs f552_r4 (the trap arm: unref releases the quota \
while a queued command still holds the buffer, the next request over-admits past the \
budget; the fixed arm: the count drops in the buffer's Drop, the in-flight command keeps \
counting, the request waits or refuses; the anti-regime arm: a synchronous single-owner \
pool needs no separate ledger). Source: defilantech/metal-virtio @ \
39d1bfc63f68147bc8406a56539e09e96a97c8c1 (host/Sources/mvgpu-host/Limits.swift:258-261 + \
host/Sources/MsgExec/MsgExec.m:1058-1060 at the pin), Apache-2.0. T0 clone \
.raw/metal-virtio 2026-12-17, quotes byte-verified at the pin, clone removed at the \
landing commit. Batch 552 / Plan 535 / Research 535."
                .to_string(),
            buggy_code: r"// THE TRAP: the budget ledger is updated in the REQUEST path.
// A guest's unref releases the count immediately — while the queued
// command still holds the buffer. The freed count admits the next
// request, and real usage walks past the budget.
use std::collections::HashMap;

pub struct BudgetLedger {
    budget_bytes: u64,
    used_bytes: u64,
    live: HashMap<u64, u64>, // handle -> bytes
}

pub struct Queue {
    /// In-flight command work that RETAINS buffers past unref.
    pending: Vec<(u64, u64)>,
}

impl BudgetLedger {
    /// THE DEFECT: unref = release, in the request path. The queued
    /// command (below) still holds the pages.
    pub fn unref(&mut self, handle: u64) {
        if let Some(bytes) = self.live.remove(&handle) {
            self.used_bytes -= bytes;
        }
    }

    pub fn can_admit(&self, bytes: u64) -> bool {
        self.used_bytes + bytes <= self.budget_bytes
    }
}

impl Queue {
    /// In-flight work: retains the buffer AFTER the guest's unref.
    pub fn submit_command(&mut self, handle: u64, bytes: u64) {
        self.pending.push((handle, bytes));
    }
}
"
            .to_string(),
            fixed_code: r"// THE FIX: the release lives in the buffer's OWN deallocator,
// at actual free — and in-flight holders keep the count until
// their retain ends.
use std::collections::HashMap;
use std::rc::Rc;

/// The pooled buffer: the ledger releases in Drop, once, at
/// actual free — never in the request path.
struct PooledBuffer {
    handle: u64,
    bytes: u64,
    ledger: Rc<BudgetLedger>,
}

impl Drop for PooledBuffer {
    fn drop(&mut self) {
        // The ONLY release site: the resource is actually gone.
        self.ledger.release(self.handle, self.bytes);
    }
}

pub struct BudgetLedger {
    budget_bytes: u64,
    used_bytes: u64,
    live: HashMap<u64, u64>,
}

impl BudgetLedger {
    /// unref is a table removal only — the count does NOT move
    /// while in-flight holders retain the allocation.
    pub fn unref(&mut self, handle: u64) {
        self.live.remove(&handle); // table only; count unchanged
    }

    /// Called by PooledBuffer::drop when the LAST holder is gone.
    fn release(&mut self, handle: u64, bytes: u64) {
        self.used_bytes -= bytes;
        self.live.remove(&handle);
    }

    pub fn can_admit(&self, bytes: u64) -> bool {
        self.used_bytes + bytes <= self.budget_bytes
    }
}
"
            .to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
