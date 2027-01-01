//! Entries slice, Batch 651 (Plan 670 / Research 665): the konyok
//! transcription's security rule. Source: oy-ai/konyok @
//! `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (Apache-2.0).
//! The code below is an original model, compiled and run in
//! `fixtures/b670_sec_fixtures.rs`.

use crate::domains::sec::{SecFamily, SecRule};

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub(super) fn entries() -> Vec<SecRule> {
    vec![SecRule {
        rule_id: "internal-error-redaction-log-correlation".to_string(),
        family: SecFamily::SensitiveData,
        sec_concept: "the text of an error that happened INSIDE the server can name files, tensors, kernels or addresses, and a handler that formats it into the response shows them to whoever caused it (CWE-209). Give the client a NUMBER, and write the same number with the full text to the log. The operator loses nothing, and a user who reports 'error 41' has given a usable report. THE SOURCE, crates/konyok-server/src/lib.rs:126-147 (public_message): 'The text of an error inside the server (HTTP 500) can name files, tensors and kernels, so it goes to the log, and the client gets its number there.' THREE PARTS. (1) DECIDE BY KIND, in the one place every response passes through. Errors the client can act on, such as a bad request or a busy server, keep their text, because hiding those only makes the API harder to use. (2) THE EXCEPTION IS A FIXED TEXT: the source shows one internal stop, an answer that repeats itself, because this program wrote every word of it. It recognises it by a text prefix. A separate variant is the sturdier form, because an internal error whose text happens to start that way would pass the prefix test. (3) LOG FIRST, then answer, so that a number a client holds can always be found. LIMITS. The source counts from 1 in each process, so a number is unique only together with the process start. Use a random identifier where several servers share a log or the count itself would say too much. Errors that arrive after the response has started, inside a stream, take another path and need the same treatment: the source has a second function for them (past_error). REGIME: services whose errors carry paths, queries, host names or library text. ANTI-REGIME: a tool that runs for the person reading the message, where the full text is the point. KINSHIP, compose never merge: `request-error-messages-drop-credential-bearing-url` (entries_25) owns one SECRET inside an error, which must not reach the log either. `redaction-audit-hit-carries-raw-match` (entries_01) owns secrets repeated by the log itself. THIS owns internal DETAIL, which belongs in the log and not in the response. Dedup at 46d4d567 (correlation, incident, generic message, CWE-209, internal detail, 500): no owner, the hits pair requests with responses. Suggest-only: which errors a client can act on is the product's decision. Detector: none at landing. Fixture: `fixtures/b670_sec_fixtures.rs` f670_r6 (the naive leak, the number leads to the text, readable errors stay readable and unlogged). Source: oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696 (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 651 / Plan 670 / Research 665.".to_string(),
        buggy_code: r"// buggy: the client reads the error exactly as the server formatted it,
// with the paths, tensor names and kernel names in it.
#![allow(dead_code)]

#[derive(Debug)]
pub enum ServerError {
    Invalid(String),
    Busy(String),
    Internal(String),
}

impl ServerError {
    pub fn status(&self) -> u16 {
        match self {
            ServerError::Invalid(_) => 400,
            ServerError::Busy(_) => 503,
            ServerError::Internal(_) => 500,
        }
    }

    pub fn text(&self) -> &str {
        match self {
            ServerError::Invalid(t) | ServerError::Busy(t) | ServerError::Internal(t) => t,
        }
    }
}

pub fn public_message(error: &ServerError) -> String {
    error.text().to_string()
}
".to_string(),
        fixed_code: r#"// fixed: an internal error goes to the log under a number, and the client
// gets the number. Errors the client can act on keep their text.
#![allow(dead_code)]
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub enum ServerError {
    Invalid(String),
    Busy(String),
    Internal(String),
    /// The server ended an answer on purpose. Its text is fixed by this
    /// program, so it is safe to show.
    Stopped(&'static str),
}

impl ServerError {
    pub fn status(&self) -> u16 {
        match self {
            ServerError::Invalid(_) => 400,
            ServerError::Busy(_) => 503,
            ServerError::Internal(_) | ServerError::Stopped(_) => 500,
        }
    }
}

/// `log` gets the number and the full text BEFORE the client gets the
/// number, so a number a client reports can always be looked up.
pub fn public_message(error: &ServerError, log: impl FnOnce(u64, &str)) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    match error {
        ServerError::Invalid(text) | ServerError::Busy(text) => text.clone(),
        ServerError::Stopped(text) => text.to_string(),
        ServerError::Internal(text) => {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            log(number, text);
            format!("error inside the server; the log has the details (error {number})")
        }
    }
}
"#.to_string(),
    }]
}
