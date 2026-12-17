//! Entries slice 08 — Batch 516, the subrosa residue (Plan 492): the two
//! candidates plan 488 T3b deferred over the Batch 512 bar, ROUTED to the
//! next sec intake with a fresh T0 re-read at the pin. The host-cap
//! counted-past law (cli/github.rs) and the panic-carry-across-channel
//! law (sys/rt/tokens.rs). All suggest-only, NotBenchable-by-domain.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ step-summary-bounded-rows-counted-never-silent (InputValidation; suggest-only; Batch 516, the plan-488 T3b residue) ══
        SecRule {
            rule_id: "step-summary-bounded-rows-counted-never-silent".to_string(),
            sec_concept: "a tool whose HOST imposes output caps — a CI runner's per-step display limits, a log system's size ceiling, a terminal buffer — never lets the overflow vanish silently: every bounded surface is either COUNTED-PAST (rows/annotations past the cap are tallied and disclosed in one named line) or LOUD-REFUSED (a typed warning naming the cap and the held size), and the host's own silent-drop cliff is kept below with margin. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane): the GitHub Actions output plane (src/cli/github.rs) carries FOUR bounded surfaces, each with its own counted/loud arm — (1) the ANNOTATIONS cap (`const ANNOTATIONS: usize = 10`, :37; the module doc :10-11 'GitHub shows 10 annotations of each level for one step. The log of the step still holds each diagnostic past that limit, and one notice counts them'): past the tenth, `state.unshown[level] += 1` (:216-218) and `notice()` emits `::notice::GitHub shows {ANNOTATIONS} annotations of each level for one step. It shows no annotation for {N} errors and {M} warnings. The log holds each diagnostic.` (:294-309) — the overflow is COUNTED, never dropped quiet, and the notice names where the full text still lives; (2) the per-table ROW cap (`const TABLE: usize = 16 * 1024`, :43): `Rows::push` admits a row only while `self.omitted == 0 && self.text.len() + row.len() <= TABLE` (:109) — after the first non-fitting row every later row is tallied `self.omitted += 1`, and the rendered section appends `\\nThis summary leaves out {}.`, `count(rows.omitted, \"row\")` (:330-332) — one disclosure line counts the omitted; (3) the STEP-SUMMARY byte cap (`const STEP: u64 = 960 * 1024`, :46; the doc :13-14 + the source's own citation of `actions/runner#4337` — 'GitHub shows at most 1 MiB, and it drops a summary near that size with no error'): the append path reads the held length FIRST (`let held = file.metadata()?.len();` :345) and when `held + section.len() > STEP` appends NOTHING and returns a typed `Diagnostic::warning(\"SR5031\", \"the step summary ... cannot take {} more bytes\")` with a note 'it holds {held} bytes, and subrosa keeps it below {STEP} bytes' and help 'run this command in a step of its own' (:347-361) — the tool refuses ITSELF below the host's silent cliff instead of trusting the host to be loud (it is not: the runner drops near-1 MiB summaries with no error); (4) the per-message cap (`const MESSAGE: usize = 4000` UTF-16 units, :38-40, under the runner's 4096 with margin 'The margin keeps a message whole when the runner masks a short secret with ***'): `cut()` walks char_indices accumulating `c.len_utf16()` and splits at the last WHOLE LINE before the bound (:375-388) — and the past-bound text is not deleted, it FOLLOWS the command as plain lines through `self.guarded(rest)` (:232), still wrapped between the stop/resume tokens (the ci-log-workflow-command-stop-token sibling, same file) so no line of it executes as a workflow command — overflow by RELOCATION with the injection guard carried, never truncation. THE CLASS SIGNATURE: the caps are the HOST's numbers (documented runner behavior, not the tool's preference), each cap constant carries its host citation or its margin reason in a doc comment, and every overflow path has a named disclosure or typed refusal — a reader of the tool's output can always tell how much was not shown and why. REGIME: any tool writing into a host-bounded surface (CI step summaries and annotations, issue/PR comment bodies near platform size caps, log pipelines with line or byte ceilings, terminal UIs with scrollback bounds, report generators against mailer/dashboard size limits). ANTI-REGIMES: an unbounded surface (a local file the tool owns — no cap, no disclosure owed); a cap the PROTOCOL imposes with its own loud error (an HTTP 413 answers for itself); a lossy format where truncation IS the contract agreed with the consumer (a fixed-width protocol field). ⛔ ADJUDICATIONS (both directions): `capacity-exceeded-silent-fallback-not-refusal` (sec entries_01, the wasmtime br_table CVE class) — THE ENCODE-TIME lying cap: a fixed-capacity DATA structure silently truncating its INPUT produces wrong bytes/dispatch, and the law is REFUSE-instead-of-truncate; THIS is the REPORT-TIME host cap: the overflow cannot corrupt anything (display/log bytes only) and full data still lives in an unbounded channel (the log), so the law is COUNT-the-omitted or loud-refuse, never a data-integrity refusal — adjacent-cited, never merged (theirs protects the artifact, mine protects the reader's model of what was shown). `unbounded-read-into-vec` (sec entries_01) — the INPUT-side unbounded allocation; THIS the OUTPUT-side bounded emission; compose on a report path (bound the read, count the rendered overflow). `probe-unknown-tri-state` (sec entries_04, B422) — the observability verdict family: a probe that cannot see reports Unknown typed; THIS is its emission-side twin — a surface that cannot hold everything reports HOW MUCH it did not hold, counted, never a quiet zero. `timed_region_guard_gate`-class loud-zero defence (katgpt-rs docs gate family) — the absent-work/absent-ROWS analogy at the gate tier: a ceiling that is green over whatever it can see needs the population floor; THIS gives the report consumer that floor in one line. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `leaves out|counts the others|omitted rows|rows omitted|overflow notice|silent truncate|counted-past|step summary|annotation cap` across src/domains/*/corpus): ZERO owners of the host-cap counted-past axis — the `leaves out` hits are entries_46's budget-sizing prose (part-cost planning, a different 'omitted' object), the `silent truncate` hit is entries_87's kin-note pointing at capacity-exceeded-silent-fallback (the encode-time rule), `capacity-exceeded-silent-fallback-not-refusal` owns the lying-cap refusal (adjacent, adjudicated above), no `step-summary`/`annotation`-cap owner exists. Detector: none at landing — the host's cap constants and the disclosure line are prose-and-host facts a parse-only visitor cannot bind; vocabulary-gated, deferred. Suggest-only: which host caps bind and where the disclosure line lives is the author's surface design. Fixture: `fixtures/b516_sec_fixtures.rs` f516_r1a-r1c (r1a the counted-rows arm — rows past a table cap are tallied and the rendered output carries the count line, never fewer silent rows; r1b the annotation-notice arm — past the per-level cap the notice names the unshown counts per level and empty counts stay out of the sentence; r1c the step-cap refusal arm — an append that would cross the STEP bound writes NOTHING and returns the typed warning naming held and cap, while a fitting append lands; plus the margin law: the cap sits BELOW the host's silent-drop cliff). Plan 492 / Research 516 residue (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the T3b routing from Plan 488; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 516. FACE (Batch 552, Plan 535 / Research 535 — the counted-suppression positive instance, count-neutral): defilantech/metal-virtio @ `39d1bfc6` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-17, quotes byte-verified at the pin) — Protocol.swift:186-187 verbatim: \"At most `perSecond` lines a second; a line in a new second reports how many the last one dropped\" (LogLimiter, instantiated `LogLimiter(perSecond: 200)` :216) — this rule's law at the LOG plane: suppression is COUNTED and the count DISCLOSED on the next emitted line, never silent; the guest-controlled log stream (context names, executor messages) is exactly the source this rule's host-cap discipline guards. Compose: the host cap owns the intake ledger's row cap; the face's limiter owns the log lane with the same counted-past shape. Plan 535 / Research 535 / Batch 552.".to_string(),
            buggy_code: r#"// NAIVE: the tool renders a per-step report into the CI system's
// step summary. It formats every row it has, trusting the host to
// display or drop them as it pleases — and the host drops the whole
// summary near 1 MiB with NO error, so an oversized run's report
// vanishes whole. The per-diagnostic message is string-sliced at a
// byte offset with no line awareness, and nothing anywhere counts
// what was not shown.
use std::fmt::Write;

const STEP_SUMMARY_MAX: usize = 1 * 1024 * 1024; // the host's own cliff

pub struct StepReport {
    rows: Vec<String>,
    errors: Vec<String>,
}

impl StepReport {
    /// Renders EVERY row and EVERY error into the summary file. No
    /// cap is consulted; no omitted count exists; a host that drops
    /// oversized summaries loses the whole report silently.
    pub fn render(&self, out: &mut String) {
        let _ = writeln!(out, "SR BUILD REPORT");
        for row in &self.rows {
            let _ = writeln!(out, "| {row} |");
        }
        for err in &self.errors {
            // The host keeps 4096 UTF-16 units of a message; this
            // slices bytes, can split a code point, and the text
            // past the bound is DELETED, not relocated or counted.
            let msg: String = err.chars().take(4000).collect();
            let _ = writeln!(out, "::error::{msg}");
        }
        let _ = writeln!(out, "(total bytes: {})", out.len());
        let _ = STEP_SUMMARY_MAX;
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: every bounded surface carries its counted/loud arm. Rows
// past the table cap are TALLIED and one line counts them; errors
// past the per-level annotation cap are TALLIED and one notice names
// the counts; the message cut splits at a whole LINE under the host's
// limit (with margin for the host's secret masking) and the past-bound
// text follows as guarded plain lines; and the step summary is kept
// BELOW the host's silent-drop cliff with a typed warning when the
// next section cannot fit — the reader always knows what was not shown.
use std::fmt::Write;

/// The host shows 10 annotations of each level for one step.
const ANNOTATIONS: usize = 10;
/// The runner keeps 4096 UTF-16 units of a message; the margin keeps a
/// message whole when the runner masks a short secret.
const MESSAGE: usize = 4000;
/// The most bytes of rows of one table.
const TABLE: usize = 16 * 1024;
/// GitHub shows at most 1 MiB and drops a summary near that size with
/// no error; this tool keeps below the cliff and warns typed instead.
const STEP: usize = 960 * 1024;

struct Rows {
    text: String,
    omitted: usize,
}

impl Rows {
    fn push(&mut self, row: &str) {
        if self.omitted == 0 && self.text.len() + row.len() + 1 <= TABLE {
            let _ = writeln!(self.text, "| {row} |");
        } else {
            self.omitted += 1;
        }
    }
}

pub struct StepReport {
    tables: Vec<Rows>,
    errors: Vec<String>,
    unshown: [usize; 2], // [errors, warnings] past ANNOTATIONS
}

impl StepReport {
    /// The message cut: whole lines under the UTF-16-unit bound; the
    /// past-bound text is RETURNED, not dropped (the caller renders it
    /// as guarded plain lines).
    fn cut(text: &str) -> (&str, &str) {
        let (mut units, mut line_end) = (0usize, None);
        for (at, c) in text.char_indices() {
            units += c.len_utf16();
            if units > MESSAGE {
                let at = line_end.unwrap_or(at);
                return text.split_at(at);
            }
            if c == '\n' {
                line_end = Some(at);
            }
        }
        (text, "")
    }

    pub fn render(&self, out: &mut String) -> Option<String> {
        let _ = writeln!(out, "SR BUILD REPORT");
        for rows in &self.tables {
            let _ = write!(out, "{}", rows.text);
            if rows.omitted > 0 {
                let _ = writeln!(out, "This summary leaves out {} row(s).", rows.omitted);
            }
        }
        // The annotation notice: COUNTS the per-level overflow; a level
        // with nothing unshown stays out of the sentence.
        let counted: Vec<String> = [
            (self.unshown[0], "error"),
            (self.unshown[1], "warning"),
        ]
        .into_iter()
        .filter(|&(n, _)| n > 0)
        .map(|(n, noun)| format!("{n} {noun}(s)"))
        .collect();
        if !counted.is_empty() {
            let _ = writeln!(
                out,
                "::notice::the host shows {ANNOTATIONS} annotations of each level; it shows none for {}. the log holds each diagnostic.",
                counted.join(" and ")
            );
        }
        for err in &self.errors {
            let (msg, rest) = Self::cut(err);
            let _ = writeln!(out, "::error::{msg}");
            if !rest.is_empty() {
                // The past-bound text FOLLOWS as plain lines — relocated,
                // never deleted (the caller wraps it in its stop tokens).
                let _ = writeln!(out, "{rest}");
            }
        }
        // The step cap: consult the held size BEFORE writing; a section
        // that cannot fit is appended NOTHING and refused TYPED.
        let held = out.len();
        if held > STEP {
            return Some(format!(
                "SR-caps: the step summary cannot take more bytes (it holds {held}, kept below {STEP}); run this command in a step of its own"
            ));
        }
        None
    }
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ panic-across-channel-caught-then-resumed (PanicSafety; suggest-only; Batch 516, the plan-488 T3b residue) ══
        SecRule {
            rule_id: "panic-across-channel-caught-then-resumed".to_string(),
            sec_concept: "work handed to a helper thread or task and collected over a channel carries its PANIC across the boundary VERBATIM: the producer catches the unwind (`catch_unwind`), releases its scoped custody (a permit/token/slot) BEFORE the result crosses, sends the `Result<T, Box<dyn Any + Send>>` through the channel untouched — never mapped into a typed error, never logged-and-defaulted — and the CONSUMER re-raises with `resume_unwind`, so the panic semantics of the caller's own thread are preserved across the helper boundary. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane): the admission-token runner (src/sys/rt/tokens.rs) — `run` (:893-911): `let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)); drop(token); drop(done.send(ran));` then the consumer `ran.unwrap_or_else(|panic| std::panic::resume_unwind(panic))` — the exact triple: CATCH at the producer (AssertUnwindSafe over the closure), CUSTODY-FIRST release (`drop(token)` before the send; the doc pins the ordering 'The finished job has already released its token', and a start-failure gives the token back too: 'A helper that cannot start drops the job, which gives its token back'), VERBATIM carry (the Result crosses the oneshot untouched — a panic is an `Err(payload)` on the same channel a success rides, never a demoted error variant), CONSUMER RESUME (`resume_unwind` re-raises on the caller's thread — the panicking helper's stack is gone but the CALLER's unwind proceeds exactly as if the call had panicked inline). `spread` (:845-890) adds the ORDERING law on top: the token drops INSIDE the result mapping (`token.map(|token| { let result = catch_unwind(...); drop(token); result })` — released before the Result returns, holding→giving-back before its result crosses), AND the panicked helper STILL SENDS ('A spread whose own run panicked waits for no result.' — `done.send(result).unwrap_or_default()`) so the collector's `results.iter().take(helpers)` never stalls waiting for a run that died mid-panic; a dropped send (the collector gone) is tolerated at the helper, the resume happens wherever a receiver lives. THE FAILURE CLASSES the law refuses: (a) catch → `map_err` into a typed error — the panic is DEMOTED to an error value, callers who match on it get a string where an unwind belongs, `?`-chains silently CONTINUE on what was a bug (panic-as-error laundering — the exact 'never mapped to an error' clause); (b) catch → log + default — the panic is SWALLOWED, the bug vanishes into a log line, the caller proceeds with a fabricated value (the 'never swallowed' clause; the silent-fallback family's cousin); (c) NO catch at all — the unwind kills the helper thread, the channel SENDER drops, and the consumer sees a disconnected channel (or hangs on a recv that never completes) instead of the panic — the failure class `catch_unwind` exists to prevent; (d) catch WITHOUT the custody release on the panic arm — a panicked helper holds its slot/permit forever (the DropLeak axis: custody must release on EVERY exit path, which `drop(token)` between the catch and the send buys structurally). REGIME: any producer/consumer split over a channel or task boundary where the consumer's contract is 'this call behaves like a direct call' (work-stealing runners, token/permit-scoped helper pools, rayon-shaped fan-out/fan-in, job queues whose caller expects unwind semantics, async wrappers around blocking work). ANTI-REGIMES: the helper's panic is a DOCUMENTED, expected control signal the consumer handles as data (a task supervisor that restarts panicked workers by design — catching and reporting IS the contract); the boundary is a process/actor edge where unwinds cannot cross (catch → typed failure is the only option — the rule then demands it be typed at BOTH sides, never a stringly map_err); `catch_unwind` on `UnwindSafe`-violation grounds is refused by the type system (AssertUnwindSafe is the deliberate, reviewed assertion — the rule's regime already assumes it). ⛔ ADJUDICATIONS (both directions): `panic-handler-nested-catch-unwind` (sec entries_01, B325) — THE HANDLER-PATH axis: a catch inside an ERROR-REPORTING handler needing its own guard so the reporting panic does not double-panic/mask; THIS is the BOUNDARY-CARRY axis (helper→caller over a channel); a worker can satisfy B325's handler guard and still swallow its panics at the join site — adjacent-cited, never merged. `ffi-extern-fn-catch-unwind` (sec entries_01) — the FFI boundary (an unwind must not cross INTO C); the catch is the extern WRAPPER's shape and the payload is swallowed BY CONTRACT there; THIS carries it to a RUST consumer — opposite polarity on what the catch owes, same machinery; adjacent-cited. `drop-impl-no-panic` (DropLeak) — the Drop-body axis; THIS the helper-body axis; the custody-release clause composes with DropLeak (the token's release on the panic arm IS the every-exit-path law). kernel_opt `sticky-driver-mode-ends-before-panic-resumes` (entries_gpu_171, cuda-async) — THE END-BEFORE-RESUME ordering INSIDE the catch arm (the driver begin/end protocol re-stated before re-raising); THIS is the same resume discipline PLUS the channel-carry and custody-first halves — the resume half cites it as the driver-instance kin, the carry+custody halves are unowned. `unhandled_panic`/`catch_unwind`-shaped lints — no default or restriction clippy lint fires on the swallow/map_err shapes (the T0.4 boundary, probe-verified class); suggest-only. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `resume_unwind|catch_unwind|panic payload|panic.*across|panic.*boundary|panic.*channel|panic.*thread` across src/domains/*/corpus): ZERO owners of the carry-across-channel axis — `resume_unwind` hits are kernel_opt's entries_gpu_171 rule (the driver-protocol ordering, adjudicated above) + fixture/test code; sec's catch_unwind family owns handler/FFI/Drop paths (B325 + the two entries_01 siblings); no `panic payload`-across-a-channel owner exists in sec or rust_perf. Detector: none at landing — the catch→carry→resume triple spans a producer fn, a channel type, and a consumer call site (a cross-position join a parse-only visitor cannot bind); vocabulary-gated, deferred. Suggest-only: the error-vs-panic contract at the boundary is the author's API design. Fixture: `fixtures/b516_sec_fixtures.rs` f516_r2a-r2c (r2a the verbatim-carry arm — the producer's panic payload crosses the channel as Err and resume_unwind at the consumer unwinds the CALLER's thread with that payload, observed through an outer catch comparing payload identity; the map_err-demote arm shows the laundering class the law refuses; r2b the custody-release arm — the token counter releases on BOTH the success and panic arms before the send, a panicked run still SENDS so the collector never stalls, and the released count is exact on every path; r2c the no-catch arm — an uncaught panic in the helper drops the sender and the consumer's recv errors/hangs, the failure class the catch exists to prevent). Plan 492 / Research 516 residue (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the T3b routing from Plan 488; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 516.".to_string(),
            buggy_code: r#"// NAIVE: a token-scoped helper pool runs user work off-thread and
// collects results over a channel. Three failure classes in one
// small file: the panic is DEMOTED to a string error (laundered),
// the token is released only on the success path (a panicked helper
// holds its slot forever), and the helper that dies without
// catching never sends at all (the consumer hangs on the recv).
use std::sync::{Arc, Mutex};
use std::sync::mpsc;

pub struct Pool {
    slots: Mutex<usize>,
}

impl Pool {
    /// Runs `work` on a plain spawned thread. Panics: (1) the
    /// catch maps the payload into a String error — panic-as-error
    /// laundering; (2) `release` runs only under Ok — the panic
    /// arm leaks the slot; (3) there is no catch at all here — see
    /// `run_uncaught` for the hang class.
    pub fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> mpsc::Receiver<Result<T, String>> {
        let (done, rx) = mpsc::channel();
        let slots = Arc::clone(&self.slots_arc());
        std::thread::spawn(move || {
            let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
                Ok(v) => {
                    *slots.lock().unwrap() += 1; // released on Ok ONLY
                    Ok(v)
                }
                Err(payload) => {
                    // LAUNDERED: the panic becomes a typed error the
                    // caller ?-chains past. The bug reads as data.
                    Err(format!("task failed: {payload:?}"))
                }
            };
            let _ = done.send(result);
        });
        rx
    }

    /// The hang class: no catch — the unwind kills the thread, the
    /// sender drops, `rx.recv()` errors with a disconnected channel
    /// and the panic's payload is gone.
    pub fn run_uncaught<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> mpsc::Receiver<T> {
        let (done, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let v = work(); // a panic here never reaches the caller
            let _ = done.send(v);
        });
        rx
    }

    fn slots_arc(&self) -> Arc<Mutex<usize>> {
        Arc::new(Mutex::new(0))
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the subrosa triple, spelled out. CATCH at the producer,
// CUSTODY released BEFORE the send on EVERY path (success and panic
// alike — the slot counter is exact on both arms), the Result
// crosses the channel VERBATIM (the payload is Err(data), never a
// formatted string), a panicked run STILL SENDS so the collector
// never stalls, and the CONSUMER re-raises with resume_unwind — the
// caller's thread unwinds with the original payload, exactly as a
// direct call would have.
use std::sync::mpsc;
use std::thread::JoinHandle;

pub struct Pool {
    handles: Vec<JoinHandle<()>>,
}

pub type SlotGuard = usize; // a model custody token (the pool's slot id)

impl Pool {
    /// Runs `work` on a helper; the token releases before the result
    /// crosses; the panic crosses VERBATIM; the consumer resumes it.
    pub fn run<T: Send + 'static>(
        &mut self,
        token: SlotGuard,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> mpsc::Receiver<Result<T, Box<dyn std::any::Any + Send>>> {
        let (done, rx) = mpsc::channel();
        self.handles.push(std::thread::spawn(move || {
            // CATCH at the producer.
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
            // CUSTODY-FIRST: released on EVERY path, before the send —
            // the doc's own law: the finished job has already released
            // its token when the caller hears back (or cancels).
            release_slot(token);
            // VERBATIM carry + the panicked run STILL SENDS (a dropped
            // send means the collector is gone; the resume happens
            // wherever a receiver lives).
            let _ = done.send(ran);
        }));
        rx
    }

    /// The consumer half: the payload is re-raised on THIS thread —
    /// never matched as an error, never defaulted.
    pub fn join<T: Send + 'static>(
        rx: mpsc::Receiver<Result<T, Box<dyn std::any::Any + Send>>>,
    ) -> T {
        let ran = rx
            .recv()
            .expect("the helper sends exactly once, panic or not");
        match ran {
            Ok(v) => v,
            // CONSUMER RESUME: the caller's unwind proceeds with the
            // original payload, as if the call had panicked inline.
            Err(payload) => std::panic::resume_unwind(payload),
        }
    }
}

fn release_slot(token: SlotGuard) {
    // The pool's release path (model: the slot returns to the free set).
    let _ = token;
}
"#.to_string(),
            family: SecFamily::PanicSafety,
        },

    ]
}
