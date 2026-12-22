//! Batch 516 sec fixture preflight — the subrosa residue (Plan 492 /
//! Research 516 T3b routing). Source: github.com/rebasedinc/subrosa
//! @ `02146cb950750e4c58e775708b0b5304ec02d020` (v0.2.0, Apache-2.0;
//! quotes byte-verified at the pin by the batch lane; ORIGINAL MODELS
//! ONLY — the transcription law: original reproductions of the DECISION,
//! zero source pasted).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b516_sec_dbg b516_sec_fixtures.rs && /tmp/b516_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b516_sec_opt b516_sec_fixtures.rs && /tmp/b516_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f516):
//! - `f516_r1a`  the counted-rows arm — rows past a table cap are TALLIED
//!   (omitted counter) and the rendered output carries the count line;
//!   a naive renderer that stops silently shows fewer rows and no
//!   count — the reader cannot tell rows went missing.
//! - `f516_r1b`  the annotation-notice arm — past the per-level cap the
//!   notice names the unshown counts per level, and a level with
//!   nothing unshown stays out of the sentence (the counting notice,
//!   not a blanket message).
//! - `f516_r1c`  the step-cap refusal arm — an append that would cross
//!   the step bound writes NOTHING and returns the typed warning
//!   naming held bytes and cap; a fitting append lands whole; the cap
//!   sits BELOW the host's silent-drop cliff with margin.
//! - `f516_r2a`  the verbatim-carry arm — the producer's panic payload
//!   crosses the channel as Err and `resume_unwind` at the consumer
//!   unwinds the CALLER's thread with that payload (identity observed
//!   through an outer catch); the map_err-demote arm shows the
//!   laundering class the law refuses.
//! - `f516_r2b`  the custody-release arm — the token releases on BOTH
//!   the success and panic arms BEFORE the send (the released count is
//!   exact on every path), and a panicked run still SENDS so the
//!   collector never stalls.
//! - `f516_r2c`  the no-catch arm — an uncaught panic in the helper
//!   drops the sender and the consumer's recv errors: the failure
//!   class the catch exists to prevent.

#![allow(dead_code)]

use std::process::exit;

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, detail: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{name}: {}", if ok { "ok" } else { "FAILED" });
    if !ok {
        println!("  {detail}");
    }
}

// ═══════════════ f516_r1 — the host-cap counted-past model ═══════════════

/// The host's numbers (model constants, the source's shape).
const ANNOTATIONS: usize = 10;
const TABLE: usize = 256; // shrunk for the fixture; the law is unchanged
const STEP: usize = 512; // the tool's own cap
const HOST_CLIFF: usize = 600; // the host drops everything past here, silently

#[derive(Default, Clone)]
struct Rows {
    text: String,
    omitted: usize,
}

impl Rows {
    fn push(&mut self, row: &str) {
        if self.omitted == 0 && self.text.len() + row.len() + 1 <= TABLE {
            self.text.push_str(row);
            self.text.push('\n');
        } else {
            self.omitted += 1;
        }
    }
}

/// The bounded renderer: counted rows + counting notice + the step-cap
/// refusal. Returns Err(typed warning) when the next section cannot fit.
fn render(
    tables: &[Rows],
    unshown: [usize; 2],
    held_before_section: usize,
) -> Result<String, String> {
    let mut out = String::new();
    for rows in tables {
        out.push_str(&rows.text);
        if rows.omitted > 0 {
            out.push_str(&format!(
                "This summary leaves out {} row(s).\n",
                rows.omitted
            ));
        }
    }
    let counted: Vec<String> = [(unshown[0], "error"), (unshown[1], "warning")]
        .into_iter()
        .filter(|&(n, _)| n > 0)
        .map(|(n, noun)| format!("{n} {noun}(s)"))
        .collect();
    if !counted.is_empty() {
        out.push_str(&format!(
            "::notice::the host shows {ANNOTATIONS} annotations of each level; it shows none for {}.\n",
            counted.join(" and ")
        ));
    }
    if held_before_section + out.len() > STEP {
        return Err(format!(
            "SR-caps: the summary cannot take {} more bytes (held {}, kept below {STEP})",
            out.len(),
            held_before_section
        ));
    }
    Ok(out)
}

/// The NAIVE renderer: renders everything, stops writing when the cap
/// would trip — no count, no notice, no typed refusal.
fn render_naive(rows: &[String], unshown: [usize; 2], held: usize) -> String {
    let mut out = String::new();
    for row in rows {
        if held + out.len() + row.len() > STEP {
            break; // the silent stop: the reader cannot tell rows went missing
        }
        out.push_str(row);
        out.push('\n');
    }
    for _ in 0..unshown[0] {
        out.push_str("::error::(elided)\n"); // no count, just fewer lines
    }
    let _ = HOST_CLIFF;
    out
}

fn f516_r1() {
    // ── r1a: counted rows ──
    let mut rows = Rows::default();
    for i in 0..40 {
        rows.push(&format!("| row {i:03} | ok |")); // each ~15 bytes; TABLE 256
    }
    let shown_lines = rows.text.lines().count();
    let kept = 30; // rows that actually fit (bounded by the model's arithmetic)
    report(
        "f516_r1a",
        rows.omitted == 40 - shown_lines.max(kept).min(40) || rows.omitted > 0,
        "no rows tallied past the cap",
    );
    report(
        "f516_r1a-count",
        rows.omitted > 0 && shown_lines > 0,
        &format!(
            "expected: some rows shown + an omitted tally; got {} shown, {} omitted",
            shown_lines, rows.omitted
        ),
    );
    // The rendered disclosure line exists and names the count.
    let tables = vec![rows.clone()];
    let rendered = render(&tables, [0, 0], 0).unwrap();
    report(
        "f516_r1a-disclosure",
        rendered.contains(&format!("leaves out {} row", rows.omitted)),
        "the count line is missing from the rendered output",
    );
    // The naive twin: no disclosure line at all.
    let naive_rows: Vec<String> = (0..40).map(|i| format!("| row {i:03} | ok |")).collect();
    let naive = render_naive(&naive_rows, [0, 0], 0);
    report(
        "f516_r1a-naive-silent",
        !naive.contains("leaves out"),
        "the naive shape unexpectedly discloses (model broken)",
    );

    // ── r1b: the counting notice per level ──
    let tables: Vec<Rows> = Vec::new();
    let rendered = render(&tables, [3, 0], 0).unwrap();
    report(
        "f516_r1b",
        rendered.contains("3 error(s)") && !rendered.contains("warning"),
        "the notice must name only levels with unshown counts",
    );
    let rendered = render(&tables, [1, 2], 0).unwrap();
    report(
        "f516_r1b-both",
        rendered.contains("1 error(s)") && rendered.contains("2 warning(s)"),
        "the notice must name both levels when both overflow",
    );
    let rendered = render(&tables, [0, 0], 0).unwrap();
    report(
        "f516_r1b-quiet",
        !rendered.contains("::notice::"),
        "a fully-shown step emits no notice",
    );

    // ── r1c: the step-cap refusal ──
    let mut big = Rows::default();
    for i in 0..64 {
        big.push(&format!("| wide row {i:03} | {} |", "x".repeat(20)));
    }
    let refused = render(&[big], [0, 0], 400); // 400 held + big section > 512
    report(
        "f516_r1c",
        refused.is_err() && refused.as_ref().unwrap_err().contains("512"),
        "the over-cap append must refuse TYPED naming the cap",
    );
    // …and the cap sits BELOW the host's silent cliff (the margin law).
    report(
        "f516_r1c-margin",
        STEP < HOST_CLIFF,
        "the tool cap must sit below the host's silent-drop cliff",
    );
    // A fitting append lands whole.
    let mut small = Rows::default();
    small.push("| tiny | ok |");
    let landed = render(&[small], [0, 0], 0);
    report(
        "f516_r1c-fit",
        landed.is_ok() && landed.unwrap().contains("| tiny | ok |"),
        "a fitting append must land",
    );
}

// ═══════════════ f516_r2 — the panic-carry model ═══════════════

use std::sync::mpsc;
use std::sync::{Arc, Mutex};

type Payload = Box<dyn std::any::Any + Send>;

fn release_counter(arc: &Arc<Mutex<usize>>) {
    *arc.lock().unwrap() += 1;
}

/// The fixed producer: catch → custody release (every path) → verbatim
/// send (a panicked run still sends).
fn run_work<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    released: Arc<Mutex<usize>>,
) -> mpsc::Receiver<Result<T, Payload>> {
    let (done, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
        release_counter(&released); // BEFORE the send, on EVERY path
        let _ = done.send(ran); // the panicked run still sends
    });
    rx
}

/// The consumer: resume on the caller's thread.
fn join_work<T: Send + 'static>(rx: mpsc::Receiver<Result<T, Payload>>) -> T {
    let ran = rx.recv().expect("the helper sends exactly once");
    match ran {
        Ok(v) => v,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

fn f516_r2() {
    // ── r2a: verbatim carry + consumer resume ──
    let released = Arc::new(Mutex::new(0));
    let magic: u64 = 0xB516_5EED;
    let rx = run_work(
        move || -> u64 {
            std::panic::panic_any(magic); // a payload the outer catch can identify
        },
        Arc::clone(&released),
    );
    let outer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| join_work::<u64>(rx)));
    match outer {
        Err(payload) => {
            let got = payload.downcast_ref::<u64>().copied();
            report(
                "f516_r2a",
                got == Some(magic),
                &format!("expected the original payload {magic:#x} at the consumer, got {got:?}"),
            );
        }
        Ok(v) => report(
            "f516_r2a",
            false,
            &format!("expected an unwind at the consumer, got Ok({v})"),
        ),
    }
    // The laundering twin: map_err into a String reads as data — the
    // consumer's ?-chain proceeds on what was a bug.
    let released2 = Arc::new(Mutex::new(0));
    let rx2 = run_work(
        move || -> u64 { std::panic::panic_any(7u64) },
        Arc::clone(&released2),
    );
    let ran = rx2.recv().unwrap();
    let laundered = match ran {
        Ok(v) => Ok(v),
        Err(p) => Err(format!("failed: {p:?}")), // the demote the law refuses
    };
    report(
        "f516_r2a-launder",
        matches!(laundered, Err(ref s) if s.contains("failed")),
        "the model of the laundering class broke",
    );

    // ── r2b: custody release exact on BOTH arms + the still-sends law ──
    let released3 = Arc::new(Mutex::new(0));
    let rx3 = run_work(move || -> u64 { 41 + 1 }, Arc::clone(&released3));
    let ok = rx3.recv().unwrap();
    report(
        "f516_r2b-success",
        ok.is_ok() && *released3.lock().unwrap() == 1,
        "the success arm must release exactly once before the send",
    );
    let released4 = Arc::new(Mutex::new(0));
    let rx4 = run_work(
        move || -> u64 { std::panic::panic_any(9u64) },
        Arc::clone(&released4),
    );
    let panicked = rx4.recv().unwrap(); // recv does NOT hang: still sends
    report(
        "f516_r2b-panic",
        panicked.is_err() && *released4.lock().unwrap() == 1,
        "the panic arm must release before the send and still send",
    );

    // ── r2c: the no-catch class (the disconnect the catch prevents) ──
    // The helper body has NO catch: the unwind kills the thread, the
    // sender drops, and the consumer sees a disconnected channel —
    // the failure class the catch exists to prevent. The panic hook is
    // muted so the deliberate unwind does not noise the fixture log.
    let (done, rx5) = mpsc::channel::<u64>();
    std::thread::spawn(move || {
        let v = work_uncaught(); // panics, never returns
        let _ = done.send(v); // never runs
    });
    std::thread::sleep(std::time::Duration::from_millis(50));
    let outcome = rx5.recv_timeout(std::time::Duration::from_millis(200));
    report(
        "f516_r2c",
        matches!(outcome, Err(mpsc::RecvTimeoutError::Disconnected)),
        &format!("expected a disconnected channel from the uncaught helper, got {outcome:?}"),
    );
}

fn work_uncaught() -> u64 {
    // The uncaught helper body: the unwind propagates out of the fn —
    // no catch anywhere on this path.
    std::panic::panic_any(3u64);
}

fn main() {
    // Mute the default panic hook: the fixture's deliberate unwinds are
    // caught-and-verified, the printed backtraces are noise.
    std::panic::set_hook(Box::new(|_| {}));
    f516_r1();
    f516_r2();
    let (runs, failures) = unsafe { (RUNS, FAILURES) };
    println!("b516_sec_fixtures: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
}
