//! Batch 563 `sec` fixture preflight — the ugoa/monet transcription sec
//! half (Plan 577 / Research 584). Source: ugoa/monet @
//! `0e2dd7d4678cc07591e4df4b06577a2293e5603b` (MIT). ORIGINAL MODELS
//! ONLY (the transcription law — every arm below is our own Rust model
//! of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b563_sec_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - S1 refusal battery: allow_any_origin AFTER allow_credentials
//!   panics with the named message; allow_credentials AFTER
//!   allow_any_origin panics identically (BOTH call orders); the legal
//!   wildcard-without-credentials policy builds; the legal
//!   credentials-with-listed-origins policy builds; the emitted
//!   headers of the legal policies never carry the `*` + ACAC pair.
//! - S2 carry battery: the uncompressed response still carries
//!   `Vary: accept-encoding`; the 304 repeats the 200's Vary; the
//!   compressed-held client's strong tag gets the weak form on the
//!   304 while the identity-held client keeps the strong form; the
//!   origin-echo response carries `Vary: origin` while the wildcard
//!   policy does not; the preflight response adds the request pair.

// ────────────────────────── S1 the builder ══════════════════

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Origins {
    #[default]
    List,
    Any,
}

const ANY_WITH_CREDENTIALS: &str =
    "CORS can't allow credentials for any origin, because browsers refuse them with `*`";

#[derive(Default)]
struct CorsBuilder {
    origins: Origins,
    credentials: bool,
    listed: Vec<String>,
}

impl CorsBuilder {
    fn allow_any_origin(mut self) -> Self {
        assert!(!self.credentials, "{ANY_WITH_CREDENTIALS}");
        self.origins = Origins::Any;
        self
    }

    fn allow_credentials(mut self) -> Self {
        assert!(
            !matches!(self.origins, Origins::Any),
            "{ANY_WITH_CREDENTIALS}"
        );
        self.credentials = true;
        self
    }

    fn allow_origin(mut self, o: &str) -> Self {
        self.listed.push(o.to_string());
        self
    }

    /// The emitted headers of the BUILT policy (serve-time read).
    fn emitted(&self) -> Vec<(String, String)> {
        let mut h = Vec::new();
        match self.origins {
            Origins::Any => h.push(("Access-Control-Allow-Origin".into(), "*".into())),
            Origins::List => {
                for o in &self.listed {
                    h.push(("Access-Control-Allow-Origin".into(), o.clone()));
                }
            }
        }
        if self.credentials {
            h.push(("Access-Control-Allow-Credentials".into(), "true".into()));
        }
        h
    }
}

#[test]
#[should_panic(expected = "CORS can't allow credentials for any origin")]
fn f563_s1_refuses_credentials_then_any() {
    // credentials FIRST, wildcard second: the second setter must refuse
    let _ = CorsBuilder::default()
        .allow_credentials()
        .allow_any_origin();
}

#[test]
#[should_panic(expected = "CORS can't allow credentials for any origin")]
fn f563_s1_refuses_any_then_credentials() {
    // wildcard FIRST, credentials second: the mirrored assert refuses
    let _ = CorsBuilder::default()
        .allow_any_origin()
        .allow_credentials();
}

#[test]
fn f563_s1_legal_policies_build() {
    // legal: wildcard WITHOUT credentials
    let wildcard = CorsBuilder::default().allow_any_origin().emitted();
    assert!(wildcard.contains(&("Access-Control-Allow-Origin".into(), "*".into())));
    assert!(
        !wildcard
            .iter()
            .any(|(k, _)| k == "Access-Control-Allow-Credentials")
    );

    // legal: credentials WITH listed origins
    let cred = CorsBuilder::default()
        .allow_origin("https://example.com")
        .allow_credentials()
        .emitted();
    assert!(cred.contains(&("Access-Control-Allow-Credentials".into(), "true".into())));
    assert!(cred.contains(&(
        "Access-Control-Allow-Origin".into(),
        "https://example.com".into()
    )));

    // the invalid pair is never emitted by ANY legal policy
    for h in [&wildcard, &cred] {
        let acao_star = h
            .iter()
            .any(|(k, v)| k == "Access-Control-Allow-Origin" && v == "*");
        let acac = h
            .iter()
            .any(|(k, _)| k == "Access-Control-Allow-Credentials");
        assert!(
            !(acao_star && acac),
            "the wildcard+credentials pair must never be emitted"
        );
    }
}

// ────────────────────────── S2 the carry ══════════════════

fn varies_on_accept_encoding(headers: &[(String, String)]) -> bool {
    headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("Vary") && v.to_ascii_lowercase().contains("accept-encoding")
    })
}

fn compress_arm(client_accepts_gzip: bool, negotiated: Option<&str>) -> Vec<(String, String)> {
    let mut h: Vec<(String, String)> = Vec::new();
    if let Some(enc) = negotiated {
        if client_accepts_gzip {
            h.push(("Content-Encoding".into(), enc.into()));
        }
    }
    // THE LAW: the response depends on Accept-Encoding even when THIS
    // response went out uncompressed — the carry is presence-checked.
    if !varies_on_accept_encoding(&h) {
        h.push(("Vary".into(), "accept-encoding".into()));
    }
    h
}

fn weaken_etag_of_304(held_etag_strong: &str, if_none_match: &str) -> String {
    // the client holds the compressed copy under the WEAK form: the 304
    // carries the weak form too. With the strong one, a cache wouldn't
    // treat the 304 as an update of its copy.
    let weak = format!("W/{}", held_etag_strong);
    if if_none_match.contains(&weak) {
        weak
    } else {
        held_etag_strong.to_string()
    }
}

fn not_modified_arm(if_none_match: &str, held_etag: &str, vary_200: &str) -> Vec<(String, String)> {
    let mut h: Vec<(String, String)> = Vec::new();
    h.push(("ETag".into(), weaken_etag_of_304(held_etag, if_none_match)));
    // A 304 must carry the same Vary as the 200 it stands for.
    h.push(("Vary".into(), vary_200.into()));
    h
}

fn cors_echo_arm(origin: &str, wildcard: bool, is_preflight: bool) -> Vec<(String, String)> {
    let mut h: Vec<(String, String)> = Vec::new();
    h.push(("Access-Control-Allow-Origin".into(), origin.into()));
    // the answer depends on the request's origin: one cache entry per
    // origin — unless every origin gets the same `*`
    if !wildcard {
        h.push(("Vary".into(), "origin".into()));
    }
    if is_preflight {
        h.push((
            "Vary".into(),
            "access-control-request-method, access-control-request-headers".into(),
        ));
    }
    h
}

#[test]
fn f563_s2_carry_battery() {
    // (1) the UNCOMPRESSED response still carries the vary — the axis
    // exists because compression MIGHT apply, not because it did.
    let uncompressed = compress_arm(true, None);
    assert!(
        varies_on_accept_encoding(&uncompressed),
        "the uncompressed arm carries the vary"
    );

    // (2) the 304 repeats the 200's Vary.
    let nm = not_modified_arm("\"etag1\"", "\"etag1\"", "accept-encoding");
    assert!(
        nm.iter()
            .any(|(k, v)| k == "Vary" && v == "accept-encoding"),
        "the 304 repeats the 200's Vary"
    );

    // (3a) the compressed-held client's strong tag gets the WEAK form.
    let nm_compressed = not_modified_arm("W/\"etag1\"", "\"etag1\"", "accept-encoding");
    assert_eq!(
        nm_compressed.iter().find(|(k, _)| k == "ETag").unwrap().1,
        "W/\"etag1\"",
        "the compressed copy revalidates under the weak form"
    );

    // (3b) the identity-held client keeps the STRONG form.
    let nm_identity = not_modified_arm("\"etag1\"", "\"etag1\"", "accept-encoding");
    assert_eq!(
        nm_identity.iter().find(|(k, _)| k == "ETag").unwrap().1,
        "\"etag1\"",
        "the identity copy keeps the strong form"
    );

    // (4) the origin echo varies per origin unless wildcard; the
    // preflight adds the request pair.
    let echo = cors_echo_arm("https://a.com", false, false);
    assert!(
        echo.iter().any(|(k, v)| k == "Vary" && v == "origin"),
        "origin echo varies on origin"
    );
    let wildcard = cors_echo_arm("*", true, false);
    assert!(
        !wildcard.iter().any(|(k, v)| k == "Vary" && v == "origin"),
        "the wildcard policy needs no origin vary"
    );
    let pre = cors_echo_arm("https://a.com", false, true);
    assert!(
        pre.iter()
            .any(|(k, v)| k == "Vary" && v.contains("access-control-request-method")),
        "the preflight carries the request pair"
    );
}
