//! `upstream-path-value-validate-encode-before-request` — SUGGEST-ONLY
//! detector (Batch 488, the joshrotenberg/cratesio-mcp distill; Research
//! 500 / Plan 467, verdict gate session `b1b350e1` round-1 AGREE).
//!
//! A caller-controlled value interpolated into a FIXED TRUSTED HOST's
//! URL path (`https://crates.io/api/v1/crates/{name}`) re-routes the
//! request WITHIN the trusted host: `..%2f` walks to a different
//! endpoint, `%2e%2e` the same encoded, an empty or `.`/`..` value
//! changes the route shape — and the host allowlist cannot help, because
//! the host never changes. The bounded repair (the source's own
//! `validate.rs`, quoted in the corpus entry): validate per path slot
//! (a type-specific grammar validator — semver the specimen), reject
//! `""`/`.`/`..` even percent-encoded, encode as ONE segment, typed
//! error with a truncated echo, validate BEFORE the request so a
//! malicious argument costs the upstream nothing.
//!
//! ## The B342 partition (executable both directions)
//!
//! `egress_url::detect` and this detector consume ONE shared walk
//! (`egress_url::scan_file_item`) and partition the sink space by the
//! origin's [`egress_url::AuthorityState`]:
//!
//! - placeholder inside the authority (`https://{host}/x`) or a
//!   URL-vocabulary parameter → **B342** owns it (host choice);
//! - placeholder only AFTER a complete literal authority on a fixed
//!   host → **R1** owns it and B342 stays silent.
//!
//! The T1 settle (plan 467, `b22f38c3`): before the partition,
//! `egress_url::is_interpolated_format` fired on the R1 specimen — a
//! double-fire tax on a host that is already fixed.
//!
//! ## Why suggest-only (never a fix)
//!
//! The per-slot grammar is the application's contract (a crate-name
//! slot wants the crates.io grammar, a semver slot wants
//! `semver::Version::parse`, a slug slot wants its own alphabet); a
//! mechanical rewrite cannot invent it. NO `FIXABLE_SEC` membership,
//! NO `collect_edits` arm — the suggestion surfaces through retrieval
//! and review.
//!
//! ## Strict gates (refuse more than fires)
//!
//! - The same named free-fn sink vocabulary as B342 (`reqwest::` /
//!   `ureq::` crate-prefix calls); client-method sinks stay the
//!   documented honest NO parse-only (untypeable — `map.get` vs
//!   `client.get`).
//! - The origin MUST be a `format!`-built URL (direct arg or a tracked
//!   local) whose [`egress_url::AuthorityState`] is Complete; a
//!   parameter origin is B342's lane and never fires here.
//! - **Validation vocabulary suppresses fn-wide** (one guarded fn hides
//!   a sibling): the PATH-GRAMMAR spellings only (`path_segment`,
//!   `validate_crate_name`, `validate_version`, `encode_segment`,
//!   `percent_encode`, `semver`, `valid_path`, `check_path`,
//!   `encode_path`, `slug`, + the generic `validate_url` family). The
//!   HOST-side markers B342 carries (`allowed` / `allowlist` /
//!   `scheme()` / `host_str()` / `private` / `loopback`) are
//!   deliberately absent: a host allowlist does not validate the path,
//!   and R1 still fires on it.
//! - `#[cfg(test)]` mods skipped; macro tokens never descended into
//!   (the house recall limit).
//!
//! ## Honest recall limits (stated per the plan)
//!
//! - The detected form is the format!-bound LOCAL (or the
//!   URL-vocabulary-parameter path B342 already owns); a DIRECT inline
//!   `format!(..)` argument in a fn with no URL vocabulary in scope is
//!   the shared walker's pre-existing admission boundary — an honest NO
//!   for BOTH policies, disclosed (the shape is untracked, never
//!   mis-routed; the corpus sources bind URLs to locals).
//! - The vocabulary proves a shape, not attacker control — review
//!   decides. Suggest-only is the blast-radius control.
//! - Batch 488 / Plan 467 / Research 500 (joshrotenberg/cratesio-mcp @
//!   `025b7bdf`, dual MIT OR Apache-2.0 — cited as class provenance;
//!   the fixture is an original synthesis).

use std::ops::Range;

use syn::File;

use super::egress_url::{self, AuthorityState, SinkHit};

/// One detected unvalidated upstream path value.
#[derive(Debug, Clone)]
pub struct UpstreamPathFinding {
    /// Byte range of the egress sink call.
    pub sink_span: Range<usize>,
    /// The sink call's source text.
    pub sink_text: String,
    /// The URL origin label (the `format!` label or the tracked local).
    pub url_origin: String,
    /// The advice line (per-slot grammar + encode + truncated echo).
    pub advice: &'static str,
}

/// The fixed advice text (single source, tested).
pub const ADVICE: &str = "validate the caller-controlled path value BEFORE the \
request: run the slot's grammar validator (a crate name / semver / slug rule — \
the slot declares it), refuse \"\" / \".\" / \"..\" even percent-encoded, and \
encode the value as ONE path segment — a value interpolated into a fixed \
trusted host's path re-routes the request within that host, and the host \
allowlist cannot help (upstream-path injection; Batch 488, suggest-only)";

/// The fn-wide validation spellings (lowercase substring scan — one
/// guarded fn hides a sibling). PATH-GRAMMAR vocabulary only — the
/// HOST-side markers B342 carries (`allowed` / `allowlist` / `scheme()`
/// / `host_str()` / `private` / `loopback`) are deliberately NOT here:
/// a host allowlist does not validate the path, and R1 must still fire
/// on it. The `slug` spelling covers the allowed-slugs path-guard shape.
const GUARD_MARKERS: &[&str] = &[
    "validate_url",
    "valid_url",
    "check_url",
    "is_safe",
    "safe_host",
    "path_segment",
    "validate_crate_name",
    "validate_version",
    "validate_docsrs_version",
    "encode_segment",
    "percent_encode",
    "semver",
    "valid_path",
    "check_path",
    "encode_path",
    "slug",
];

/// Detect caller-controlled path values on fixed-host URLs (suggest-only;
/// no edits are produced by this module, ever).
#[must_use]
pub fn detect(source: &str, file: &File) -> Vec<UpstreamPathFinding> {
    let mut findings = Vec::new();
    for item in &file.items {
        egress_url::scan_file_item(source, item, GUARD_MARKERS, &mut |hit: SinkHit| {
            // The R1 lane is exactly the complement of B342's: a
            // format!-built URL whose literal authority is COMPLETE (a
            // fixed host) with the caller's value riding the path.
            if hit.format_authority == AuthorityState::Complete {
                findings.push(UpstreamPathFinding {
                    sink_span: hit.sink_span,
                    sink_text: hit.sink_text,
                    url_origin: hit.origin,
                    advice: ADVICE,
                });
            }
        });
    }
    findings.shrink_to_fit();
    findings
}

#[cfg(test)]
mod tests {
    use super::detect;

    fn findings(src: &str) -> Vec<super::UpstreamPathFinding> {
        let file = syn::parse_file(src).expect("fixture parses");
        detect(src, &file)
    }

    /// The T1 specimen — the exact shape the settle ran: a fixed host,
    /// the caller's value in the path, a free-fn sink.
    #[test]
    fn the_t1_specimen_fires() {
        let src = "pub fn crate_page(name: &str) -> Result<String, String> {\n    \
             let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n    \
             let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n";
        let f = findings(src);
        assert_eq!(f.len(), 1, "one finding expected: {f:?}");
        assert_eq!(f[0].url_origin, "url");
        assert_eq!(f[0].advice, super::ADVICE);
    }

    /// A direct inline `format!` argument in a fn with no URL vocabulary
    /// is the shared walker's pre-existing admission boundary — an
    /// honest NO for BOTH policies (disclosed: the shape is untracked,
    /// never mis-routed).
    #[test]
    fn direct_inline_format_without_vocabulary_is_an_honest_no() {
        let src = "pub fn fetch(id: &str) -> Result<String, String> {\n    \
             reqwest::get(format!(\"https://api.example.com/v1/items/{id}\"))\n        \
             .send().map_err(|e| e.to_string())?;\n    \
             Ok(String::new())\n}\n";
        assert!(findings(src).is_empty());
        let file = syn::parse_file(src).expect("fixture parses");
        assert!(super::egress_url::detect(src, &file).is_empty());
    }

    /// THE PARTITION, direction 1: a placeholder inside the authority is
    /// B342's lane — this detector stays silent.
    #[test]
    fn interpolated_authority_silent() {
        let src = "pub fn fetch_report(base: &str, probe: &str) -> Result<String, String> {\n    \
             let url = format!(\"https://{base}/report/{probe}\");\n    \
             let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n";
        assert!(findings(src).is_empty(), "host choice is B342's lane");
    }

    /// THE PARTITION, direction 2: the same specimen is silent in
    /// `egress_url::detect` — no double-fire, no gap.
    #[test]
    fn the_specimen_is_silent_in_b342() {
        let src = "pub fn crate_page(name: &str) -> Result<String, String> {\n    \
             let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n    \
             let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n";
        let file = syn::parse_file(src).expect("fixture parses");
        assert!(
            super::egress_url::detect(src, &file).is_empty(),
            "the fixed-host specimen must not fire the egress detector"
        );
        assert_eq!(findings(src).len(), 1, "and must fire HERE");
    }

    /// The grammar-validated form (the corpus fixed shape) stays silent.
    #[test]
    fn grammar_guard_suppresses() {
        let src = "pub fn crate_page(name: &str) -> Result<String, String> {\n    \
             let name = validate_crate_name(name)?;\n    \
             let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n    \
             let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n\n\
             fn validate_crate_name(name: &str) -> Result<&str, String> {\n    \
             Ok(name)\n}\n";
        assert!(findings(src).is_empty(), "guarded fn must be silent");
    }

    /// A host-allowlist guard WITHOUT path validation does NOT suppress —
    /// the path is unvalidated even when the host is pinned.
    #[test]
    fn host_allowlist_alone_does_not_suppress() {
        let src = "pub fn fetch(kind: &str) -> Result<String, String> {\n    \
             if !ALLOWED_HOSTS.contains(&\"api.example.com\") {\n        \
             return Err(String::from(\"host not allowed\"));\n    }\n    \
             let url = format!(\"https://api.example.com/v1/{kind}\");\n    \
             let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n";
        assert_eq!(
            findings(src).len(),
            1,
            "host allowlist does not validate the path"
        );
    }

    /// A string-literal URL never fires (nothing dynamic went in).
    #[test]
    fn literal_url_silent() {
        let src = "pub fn ping() -> Result<String, String> {\n    \
             let resp = ureq::get(\"https://api.example.com/v1/health\").call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n";
        assert!(findings(src).is_empty());
    }

    /// Client-method sinks stay the documented honest NO (untypeable
    /// parse-only: `map.get` vs `client.get`).
    #[test]
    fn client_method_sink_undetected() {
        let src = "pub fn fetch(client: &ureq::Agent, name: &str) -> Result<String, String> {\n    \
             let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n    \
             let resp = client.get(&url).call().map_err(|e| e.to_string())?;\n    \
             resp.into_string().map_err(|e| e.to_string())\n}\n";
        assert!(findings(src).is_empty(), "method sinks are an honest NO");
    }

    /// `#[cfg(test)]` mods are skipped (house discipline).
    #[test]
    fn test_mods_skipped() {
        let src = "#[cfg(test)]\nmod tests {\n    \
             fn t(name: &str) {\n        \
             let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n        \
             let _ = ureq::get(&url).call();\n    \
             }\n}\n";
        assert!(findings(src).is_empty());
    }
}
