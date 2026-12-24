//! Batch 488 sec fixture preflight — the cratesio-mcp distill
//! (Plan 467 / Research 500). Source: joshrotenberg/cratesio-mcp @
//! `025b7bdf58398845b09ad6774fedf2bccc63f9bb` (dual MIT OR Apache-2.0).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the MECHANISM, zero source pasted.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b488_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - f488_r1a  the dot-segment re-route: `../../admin` interpolated into
//!   a fixed host's `/v1/crates/` path walks OUT of the slot — the
//!   naive compose fetches a different endpoint ON the trusted host;
//!   the grammar-validated form refuses BEFORE composing.
//! - f488_r1b  the percent-encoded + probe arms: `..%2f`, `%2e%2e` and
//!   the docs.rs probe shapes survive naive acceptance (they are valid
//!   path TEXT) while the grammar validator refuses every one — an
//!   escape cannot survive an alphabet it does not belong to.
//! - f488_r1c  the one-segment encode: a value carrying `/`, `?` or `#`
//!   percent-encoded as ONE segment cannot add a segment, start a
//!   query or a fragment — the naive compose changes the route shape.
//! - f488_r1d  the truncated typed echo: a 300-character rejected value
//!   echoes at 64 characters + an ellipsis; the short value echoes in
//!   full — the error stays readable and cannot be bloated.
//! - f488_r2a  the #213 arm: a limiter built inside the per-request
//!   `layer` hands EVERY request a fresh full bucket — two bursts each
//!   pass N requests where the shared form admits N once.
//! - f488_r2b  the shared-bucket form: state built once at boot,
//!   Arc-cloned per request — the second burst is limited.
//! - f488_r2c  the pair-as-one-stack constructor returns the control
//!   and its repair TOGETHER; a half-configured assembly is refused.

#![allow(dead_code)]

// ── R1 model: upstream path-slot validation ────────────────────────────
mod r1 {
    /// Compose a fixed-host path the NAIVE way: the caller's value rides
    /// the path verbatim.
    pub fn compose_naive(slot: &str) -> String {
        format!("https://registry.example.com/v1/crates/{slot}")
    }

    /// Encode a value as ONE path segment (RFC 3986 unreserved set).
    pub fn encode_segment(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        for &b in value.as_bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    /// The per-slot grammar validator: non-empty, an ASCII letter first,
    /// then only the letters the slot declares. `""` / `.` / `..` and
    /// every percent-encoded escape fail the alphabet outright.
    pub fn validate_crate_name(name: &str) -> Result<&str, String> {
        let ok = !name.is_empty()
            && name.len() <= 64
            && name
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if ok {
            Ok(name)
        } else {
            Err(echo("crate name", name))
        }
    }

    /// Truncate a rejected value so an error stays readable.
    pub fn echo(what: &str, value: &str) -> String {
        let mut chars = value.chars();
        let mut out = format!("invalid {what} ");
        out.push('"');
        out.extend(chars.by_ref().take(64));
        out.push('"');
        if chars.next().is_some() {
            out.push_str(" (truncated)");
        }
        out
    }

    /// The validated compose: validate BEFORE the request, then the
    /// (grammar-clean) value composes.
    pub fn compose_validated(slot: &str) -> Result<String, String> {
        let slot = validate_crate_name(slot)?;
        Ok(format!("https://registry.example.com/v1/crates/{slot}"))
    }

    /// What path a composed URL's slot segment occupies (the route the
    /// request would take — modeled by returning everything after the
    /// fixed prefix).
    pub fn route_of(url: &str) -> &str {
        url.split_once("/v1/crates/")
            .map(|(_, rest)| rest)
            .unwrap_or(url)
    }
}

// ── R2 model: the per-request-vs-shared middleware state ───────────────
mod r2 {
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Debug)]
    pub struct Limiter {
        inner: Arc<Mutex<f64>>,
    }

    impl Limiter {
        pub fn new(capacity: f64) -> Self {
            Self {
                inner: Arc::new(Mutex::new(capacity)),
            }
        }
        pub fn try_take(&self) -> bool {
            let mut t = self.inner.lock().unwrap();
            if *t >= 1.0 {
                *t -= 1.0;
                true
            } else {
                false
            }
        }
    }

    /// The DEFECT shape: the limiter is built inside the per-request
    /// `layer`. Every request gets a fresh full bucket.
    #[derive(Clone)]
    pub struct ThrottleLayerDefect;

    impl ThrottleLayerDefect {
        pub fn layer(&self) -> Limiter {
            Limiter::new(5.0) // fresh allowance per request
        }
    }

    /// The SHARED shape: the limiter is built once at boot; the layer
    /// holds it and clones the Arc per request.
    #[derive(Clone)]
    pub struct ThrottleLayerShared {
        limiter: Limiter,
    }

    impl ThrottleLayerShared {
        // Boot-time construction — the once-only constructor.
        pub fn new(capacity: f64) -> Self {
            Self {
                limiter: Limiter::new(capacity),
            }
        }
        pub fn layer(&self) -> Limiter {
            self.limiter.clone() // the only thing layer() does
        }
    }

    /// The pair-as-one-stack constructor: the control and its repair
    /// come back TOGETHER, so a half-configured assembly is refused.
    pub fn throttle_stack(
        capacity: f64,
        with_repair: bool,
    ) -> Result<(Limiter, bool), String> {
        if !with_repair {
            return Err(String::from(
                "the throttle and its repair ship as one stack — a bare \
                 limiter without its repair is the unprotected shape",
            ));
        }
        Ok((Limiter::new(capacity), true))
    }
}

// ── Arms ───────────────────────────────────────────────────────────────

/// f488_r1a — the dot-segment re-route ON the trusted host.
#[test]
fn f488_r1a_dot_segment_reroute() {
    // The attacker's value: walk out of the slot into the admin area.
    let evil = "../../admin/tokens";
    let url = r1::compose_naive(evil);
    // The composed route ESCAPES the /v1/crates/ slot — the request now
    // aims at a different endpoint ON the trusted host. The host
    // allowlist cannot see this: the host never changed.
    assert_eq!(r1::route_of(&url), "../../admin/tokens");
    assert!(!url.contains("/v1/crates/%2E%2E"));

    // The validated form refuses BEFORE any composition.
    assert!(r1::compose_validated(evil).is_err());
    // And a real crate name composes inside the slot.
    let good = r1::compose_validated("serde").unwrap();
    assert_eq!(r1::route_of(&good), "serde");
}

/// f488_r1b — the percent-encoded + probe arms survive naive acceptance.
#[test]
fn f488_r1b_encoded_and_probes() {
    // Every probe below is VALID path text — naive acceptance forwards
    // it verbatim; only the grammar refuses it.
    let probes = [
        "../../../etc/passwd",
        "..%2f..%2fetc%2fpasswd",
        "%2e%2e%2fadmin",
        "~/.ssh/id_rsa",
        "/proc/self/environ",
        "async (page) => { return 'x'; }",
        "BEGIN RSA PRIVATE KEY",
        "",
        ".",
        "..",
    ];
    for p in probes {
        // Naive: the value rides the path untouched.
        let url = r1::compose_naive(p);
        assert!(url.contains(p), "naive compose forwards {p:?}");
        // The grammar refuses (dot segments fail the alphabet; the
        // probes carry / ~ space ( ) ; ' = characters outside it).
        assert!(
            r1::validate_crate_name(p).is_err(),
            "the grammar must refuse {p:?}"
        );
    }
    // The encoded-dot arm specifically: `%2e%2e` decodes to `..` — a
    // value-level alphabet check refuses it as text too (it is not in
    // the slot's alphabet).
    assert!(r1::validate_crate_name("%2e%2e").is_err());
}

/// f488_r1c — the one-segment encode keeps the route shape.
#[test]
fn f488_r1c_one_segment_encode() {
    // A value carrying route characters encodes to ONE segment: no new
    // path segment, no query, no fragment.
    for v in ["a/b", "x?y", "p#q", "sp ace"] {
        let encoded = r1::encode_segment(v);
        assert!(!encoded.contains('/'), "{v:?} must not add a segment");
        assert!(!encoded.contains('?'), "{v:?} must not start a query");
        assert!(!encoded.contains('#'), "{v:?} must not start a fragment");
        assert!(encoded.starts_with("https://") == false); // it is a value, not a URL
    }
    // The naive compose of "a/b" DOES change the route shape.
    assert_eq!(r1::route_of(&r1::compose_naive("a/b")), "a/b");
}

/// f488_r1d — the truncated typed echo.
#[test]
fn f488_r1d_truncated_echo() {
    let long = "x".repeat(300);
    let err = r1::validate_crate_name(&long).unwrap_err();
    // The echo is bounded: 64 chars + quotes + the truncation note.
    assert!(err.len() < 120, "echo must stay bounded: {err}");
    assert!(err.contains("(truncated)"));
    // A short value echoes in full with no note.
    let err = r1::validate_crate_name("1bad").unwrap_err();
    assert_eq!(err, "invalid crate name \"1bad\"");
    assert!(!err.contains("(truncated)"));
}

/// f488_r2a — the per-request construction: every burst gets a fresh
/// full bucket (the control never applies).
#[test]
fn f488_r2a_per_request_allowance_resets() {
    let layer = r2::ThrottleLayerDefect;
    let mut admitted = 0;
    // TWO bursts of 5, with the layer built per request. Each request
    // constructs its own full bucket — the limit never binds.
    for _ in 0..10 {
        let limiter = layer.layer();
        if limiter.try_take() {
            admitted += 1;
        }
    }
    assert_eq!(
        admitted, 10,
        "the per-request bucket admits every request — the control is INERT"
    );
}

/// f488_r2b — the shared-bucket form: state built once, the second
/// burst is limited.
#[test]
fn f488_r2b_shared_bucket_limits() {
    let layer = r2::ThrottleLayerShared::new(5.0);
    let mut admitted = 0;
    for _ in 0..10 {
        let limiter = layer.layer(); // an Arc clone, never a rebuild
        if limiter.try_take() {
            admitted += 1;
        }
    }
    assert_eq!(
        admitted, 5,
        "the shared bucket admits exactly its capacity"
    );
}

/// f488_r2c — the pair-as-one-stack constructor refuses the bare shape.
#[test]
fn f488_r2c_pair_as_one_stack() {
    // The control without its repair is refused at construction.
    let bare = r2::throttle_stack(5.0, false);
    assert!(bare.is_err());
    let err = bare.unwrap_err();
    assert!(err.contains("one stack"), "{err}");
    // The paired form builds.
    let paired = r2::throttle_stack(5.0, true).unwrap();
    assert!(paired.1, "the repair rides the control");
}
