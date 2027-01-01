//! Batch 651 `sec` fixtures, the konyok transcription (Plan 670 /
//! Research 665). Source: oy-ai/konyok @
//! `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (Apache-2.0). Original Rust
//! models, no source code copied.
//!
//! `r6_*` hold the code shipped in `entries_26`. `f670_f1` is the face on
//! `client-redirect-same-origin-gate-bearer-never-crosses-origin`.
//!
//! Compiled and run before entry, debug and `-C opt-level=3`, no
//! dependencies, no warnings: `rustc --edition 2021 --test b670_sec_fixtures.rs`

#[allow(dead_code)]
mod r6_naive {
    // buggy: the client reads the error exactly as the server formatted it,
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
}

#[allow(dead_code)]
mod r6_fixed {
    // fixed: an internal error goes to the log under a number, and the client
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
}

const SECRET: &str = "cannot open /srv/models/acme-13b/blk.7.ffn_down: kernel qgemm_v2 failed";

/// f670_r6: the naive server hands its paths and kernel names to the client.
#[test]
fn f670_r6_the_naive_message_names_files_and_kernels() {
    let shown = r6_naive::public_message(&r6_naive::ServerError::Internal(SECRET.to_string()));
    assert!(shown.contains("/srv/models") && shown.contains("qgemm_v2"));
}

/// f670_r6: the client's number finds the full text in the log.
#[test]
fn f670_r6_the_number_leads_to_the_text() {
    use r6_fixed::{ServerError, public_message};
    let mut log = Vec::new();
    let mut shown = Vec::new();
    for _ in 0..3 {
        let error = ServerError::Internal(SECRET.to_string());
        shown.push(public_message(&error, |n, t| log.push((n, t.to_string()))));
    }
    assert_eq!(log.len(), 3);
    for (message, (number, text)) in shown.iter().zip(&log) {
        assert!(!message.contains("srv") && !message.contains("qgemm"));
        assert!(message.ends_with(&format!("(error {number})")));
        assert_eq!(text, SECRET);
    }
    assert!(log[0].0 != log[1].0 && log[1].0 != log[2].0);
}

/// f670_r6: what a client can act on is left alone, and is not logged.
#[test]
fn f670_r6_errors_the_client_can_act_on_keep_their_text() {
    use r6_fixed::{ServerError, public_message};
    for (error, text) in [
        (
            ServerError::Invalid("max_tokens is 0".to_string()),
            "max_tokens is 0",
        ),
        (
            ServerError::Busy("try again in 5 s".to_string()),
            "try again in 5 s",
        ),
        (
            ServerError::Stopped("the answer repeats itself"),
            "the answer repeats itself",
        ),
    ] {
        assert_eq!(public_message(&error, |_, _| panic!("logged")), text);
    }
    assert_eq!(ServerError::Stopped("").status(), 500);
}

/// The origin a credential belongs to: scheme, host and effective port.
fn origin(url: &str) -> Option<(String, String, u16)> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?;
    let default = if scheme == "https" { 443 } else { 80 };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (authority, default),
    };
    Some((scheme, host.to_ascii_lowercase(), port))
}

/// Each hop's URL, and whether the token went with it.
fn follow(start: &str, hops: &[&str], home: &str) -> Vec<bool> {
    std::iter::once(&start)
        .chain(hops)
        .map(|url| origin(url).is_some() && origin(url) == origin(home))
        .collect()
}

/// f670_f1, the face on the per-hop origin gate: a redirect elsewhere is
/// followed, without the token, and each hop is decided on its own.
#[test]
fn f670_f1_a_redirect_is_followed_without_the_token() {
    let home = "https://hub.example";
    let sent = follow(
        "https://HUB.example:443/model",
        &[
            "https://cdn.example/blob",
            "https://hub.example:8443/blob",
            "http://hub.example/blob",
            "https://hub.example@cdn.example/blob",
            "https://hub.example/final",
        ],
        home,
    );
    assert_eq!(sent, [true, false, false, false, false, true]);
}
