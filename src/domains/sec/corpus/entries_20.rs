//! Entries slice 20 — Batch 563, the ugoa/monet mining batch sec half
//! (Plan 577 / Research 584 the controlling record; verdict gate session
//! `0b4ef8f9-2d14-4818-b979-f8319a3c2614` r1 REVISE → r2 AGREE): TWO
//! suggest-only `InputValidation` rules seeding the web-trust serving
//! family on the sec side.
//!
//! SOURCE: github.com/ugoa/monet @
//! `0e2dd7d4678cc07591e4df4b06577a2293e5603b` (MIT per Cargo.toml +
//! README; no LICENSE file at root — the manifest field is the carrier).
//! Quotes byte-verified at the pin this session (cors.rs:68/:102/:174,
//! compression.rs:74/159, `serve_dir.rs:363`/:431, cors.rs:217-223).
//! Fixtures: `fixtures/b563_sec_fixtures.rs` (standalone debug AND -O —
//! the arms named in-rule). Faces: none on the sec side for this batch
//! (the seven T3 faces are all rust_perf-domain hosts).

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic - grows with distillation batches.
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        s1_cors_wildcard_credentials_constructor_refusal(),
        s2_negotiation_carry_vary_and_weak_304(),
    ]
}

// ---------------------------------------------------------------------------
// S1 — cors-wildcard-credentials-constructor-refusal (sec, InputValidation;
// suggest-only)
// ---------------------------------------------------------------------------
#[must_use]
fn s1_cors_wildcard_credentials_constructor_refusal() -> SecRule {
    SecRule {
        rule_id: "cors-wildcard-credentials-constructor-refusal".to_string(),
        sec_concept: "a CORS policy builder REFUSES the wildcard-origin-with-credentials combination AT CONSTRUCTION — `allow_any_origin()` and `allow_credentials()` each `assert!` against the other's state with the named reason (browsers refuse credentials with `*`) — so the impossible policy can never be BUILT, let alone served as `Access-Control-Allow-Origin: *` + `Access-Control-Allow-Credentials: true`; the naive builder stores both settings independently and the invalid combination surfaces only at serve time (if a response header audit catches it at all), by which point the misconfiguration has been running. THE AXIS SPLIT: B329 (sec entries_01) owns the INBOUND Host/Origin handshake gate and its wildcard-CORS fail-open READ face (a serve-time read of what the policy emits) — THIS rule owns the CONSTRUCTION-TIME refusal (make the invalid state unrepresentable at the builder, the earliest possible enforcement point); same vulnerability family, opposite enforcement planes — compose, never merge. SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT; clone `.raw/monet`, rm at landing) — monet/src/middleware/cors.rs:174 the const verbatim: `const ANY_WITH_CREDENTIALS: &str = \"CORS can't allow credentials for any origin, because browsers refuse them with `*`\";` + :68 the builder arm verbatim: `pub fn allow_any_origin(mut self) -> Self { assert!(!self.credentials, \"{ANY_WITH_CREDENTIALS}\"); ... }` + :100-104 the mirrored arm verbatim: `pub fn allow_credentials(mut self) -> Self { assert!(!matches!(self.origins, Origins::Any), \"{ANY_WITH_CREDENTIALS}\"); ... }` — BOTH directions assert (either call order is caught), the panic message IS the named reason, and the doc comments carry the same fact + the remedy (\"List the origins instead\"). RUST SHAPE: the two-sided builder assert (or a Result-returning builder / a policy enum that cannot represent the pair — the assert is the minimal-diff form and its message is the audit line). THE DEFENSE IT REPLACES: serve-time checks that scan emitted headers for the `*` + credentials pair — correct but downstream (every response path must be audited); the construction refusal makes the whole serve-time audit unnecessary for THIS pair. REGIME: CORS policy builders, auth middleware configuration, any credential-bearing cross-origin surface constructed from user/deployment config. ANTI-REGIMES: same-origin-only services (no CORS surface — nothing to refuse); policies where `*`-origin + credentials is INTENTIONAL for non-browser clients (the spec constraint is browser-enforced — a token-authenticated API with no cookie surface may legitimately emit `*`; the rule's regime is cookie/credential surfaces, and the builder assert is still the right guard because the intent is named in code, not inferred); frameworks whose CORS layer is configured statically outside the type system (the refusal moves to the config-load site — keep the fail-closed default). UPSTREAM: PRESENT at the pin — decision content, never a PR. Detector: none (no lint sees a builder-pair invariant; vocabulary-gated, deferred). Fixture: `fixtures/b563_sec_fixtures.rs` f563_s1_refusal_battery (allow_any_origin after allow_credentials panics with the named message, allow_credentials after allow_any_origin panics identically — both call orders, the legal wildcard-without-credentials policy builds, the legal credentials-with-listed-origins policy builds — and the emitted headers of the legal policies never carry the `*` + ACAC pair). Batch 563 / Plan 577 / Research 584 (gate session `0b4ef8f9` r2 AGREE).".to_string(),
        buggy_code: r#"// BUGGY: the builder stores wildcard-origin and credentials
// independently — nothing refuses the combination, so the invalid
// policy is BUILT successfully and the serve path emits the pair
// browsers refuse (`ACAO: *` + `ACAC: true`), silently disabling
// credentialed cross-origin reads for every real client while
// looking configured.
#[derive(Default)]
struct CorsBuilder {
    any_origin: bool,
    credentials: bool,
    origins: Vec<String>,
}

impl CorsBuilder {
    fn allow_any_origin(mut self) -> Self {
        self.any_origin = true; // no check against self.credentials
        self
    }

    fn allow_credentials(mut self) -> Self {
        self.credentials = true; // no check against self.any_origin
        self
    }

    // serve time: the invalid pair is emitted if both flags are set
    fn apply(&self, headers: &mut Vec<(String, String)>) {
        if self.any_origin {
            headers.push(("Access-Control-Allow-Origin".into(), "*".into()));
        }
        if self.credentials {
            headers.push(("Access-Control-Allow-Credentials".into(), "true".into()));
        }
    }
}
"#.to_string(),
        fixed_code: r#"// FIXED: the builder asserts BOTH directions at construction —
// whichever setter runs second panics with the named reason, so the
// impossible policy never exists. The panic message is the named
// const: the audit line and the docs agree.
#[derive(Default)]
struct CorsBuilder {
    origins: Origins,
    credentials: bool,
}

enum Origins {
    #[default]
    List,
    Any,
}

const ANY_WITH_CREDENTIALS: &str =
    "CORS can't allow credentials for any origin, because browsers refuse them with `*`";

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
}
"#.to_string(),
        family: SecFamily::InputValidation,
    }
}

// ---------------------------------------------------------------------------
// S2 — negotiation-carry-vary-and-weak-304 (sec, InputValidation;
// suggest-only — one rule from the negotiation family)
// ---------------------------------------------------------------------------
#[must_use]
fn s2_negotiation_carry_vary_and_weak_304() -> SecRule {
    SecRule {
        rule_id: "negotiation-carry-vary-and-weak-304".to_string(),
        sec_concept: "a response whose bytes depend on a request header (Accept-Encoding, Origin) carries that dependence in `Vary` on EVERY response in the family — including the 304 Not Modified, which must repeat the 200's `Vary` and, when the client holds the COMPRESSED copy under a strong ETag, must carry the tag in WEAK form so the cache revalidates the representation it actually has; the trap: a strong ETag over negotiated compression revalidates the WRONG representation — a cache holding the gzip bytes matches the strong tag of the identity bytes and serves compressed data as uncompressed (a content-deception class, not just a freshness bug) — and a 304 that drops `Vary` lets a cache collapse the variant set into one entry. THE FAMILY, one rule: (1) every negotiated response appends `Vary: accept-encoding` even when THIS response went out uncompressed (the variant set exists because compression MIGHT apply — the header must not depend on the response's own encoding); (2) a 304 carries the same `Vary` as the 200 it stands for; (3) origin-echo CORS responses append `Vary: origin` (one cache entry per origin) unless the policy is wildcard; (4) preflight responses add the request-method/request-headers vary pair. SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT; clone `.raw/monet`, rm at landing) — monet/src/middleware/compression.rs:74-90 verbatim the apply-time carry: `// The response depends on `Accept-Encoding`, even when it goes out uncompressed.` + `if !varies_on_accept_encoding(resp.headers()) { resp.headers_mut().append(header::VARY, HeaderValue::from_static(\"accept-encoding\")); }`; :159-172 weaken_etag_of_304 verbatim with its doc: \"A `304` stands for the response that the client already holds, and must carry the same `ETag`. When the client's `If-None-Match` shows that it holds the compressed copy, under the weak form of the tag, the `304` gets the weak form too. With the strong one, a cache wouldn't treat the `304` as an update of its copy.\" (the tags-quoted line is the match-safety note: \"Tags are quoted and can't contain quotes, so a match can't start inside another tag.\"); serve_dir.rs:363 verbatim: `// A 304 must carry the same Vary as the 200 it stands for.`; serve_dir.rs:431-434 verbatim: `// Per RFC 9110 §12.5.3, Vary must be sent when the response could differ based on Accept-Encoding, even if this particular response is uncompressed.`; cors.rs:216-219 verbatim: `// The answer depends on the request's origin, so caches must keep one per origin, unless every origin gets the same `*`.` + the `Vary: origin` append + :221-227 the preflight vary pair. RUST SHAPE: the middleware applies the carry uniformly (header-presence-checked, not response-encoding-checked) and the 304 path re-applies the 200's headers before responding. REGIME: negotiated-response surfaces — compression middleware, content negotiation, origin-echo CORS, precompressed static serving with Range/preconditions, any 304-producing cache layer. ANTI-REGIMES: single-representation responses (no negotiation — nothing to carry; a blanket `Vary` on everything is its own cache-efficiency defect, the carry must be CONDITIONAL on a real negotiation axis); caches the service does not operate (an upstream CDN stripping `Vary` is an infrastructure bug — file it there, the middleware cannot fix the wire); ETag-less 304 layers (no tag to weaken — the Vary half still binds). ⛔ ADJUDICATIONS (in-rule, never merge): B329 (sec entries_01) owns the inbound origin GATE — this rule owns the CACHE-CARRY of the same negotiation (S1 this batch owns the constructor refusal — three planes of one family: gate, construct, carry); B374 owns amplification-before-expense (a different request-shape axis). UPSTREAM: PRESENT at the pin — decision content, never a PR. Detector: none (the correctness of a Vary set is deployment-shape knowledge; no lint sees it; deferred). Fixture: `fixtures/b563_sec_fixtures.rs` f563_s2_carry_battery (the uncompressed response still carries `Vary: accept-encoding`, the 304 repeats the 200's Vary, the compressed-held client's strong tag gets the weak form on the 304 and the identity-held client keeps the strong form, the origin-echo response carries `Vary: origin` while the wildcard policy does not — observable header arms, no timing). Batch 563 / Plan 577 / Research 584 (gate session `0b4ef8f9` r2 AGREE).".to_string(),
        buggy_code: r#"// BUGGY: the negotiation dependence is carried only on the
// responses that happened to be compressed, the 304 drops both
// Vary and the weak-form tag, and the origin-echo path carries no
// Vary at all. A cache holding the gzip copy matches the identity
// response's strong ETag and serves compressed bytes as
// uncompressed; a shared cache collapses the per-origin entries
// into one.
fn compress(req: &Request, mut resp: Response) -> Response {
    if let Some(encoding) = negotiate(&req.headers) {
        resp.headers.insert("Content-Encoding", encoding);
        resp.headers.insert("Vary", "accept-encoding"); // only when compressed
        resp.body = encode(resp.body, encoding);
    }
    // no Vary on the uncompressed arm — the variant set is hidden
    resp
}

fn not_modified(etag: &str) -> Response {
    let mut resp = Response::status(304);
    resp.headers.insert("ETag", etag.to_string()); // strong tag carried as-is:
    // a client holding the compressed copy under W/"tag" is told its
    // copy matches the strong identity tag — wrong representation
    // revalidated, no Vary repeated
    resp
}

fn cors_echo(origin: &str, resp: &mut Response) {
    resp.headers.insert("Access-Control-Allow-Origin", origin.to_string());
    // no Vary: origin — a shared cache serves A's CORS answer to B
}
"#.to_string(),
        fixed_code: r#"// FIXED: the carry is uniform and conditional on the NEGOTIATION
// AXIS, not on this response's encoding; the 304 repeats the 200's
// Vary and weakens the tag when the client holds the compressed
// copy; the origin echo varies on origin (unless wildcard).
fn compress(req: &Request, mut resp: Response) -> Response {
    if let Some(encoding) = negotiate(&req.headers) {
        resp.headers.insert("Content-Encoding", encoding);
        resp.body = encode(resp.body, encoding);
    }
    // the response DEPENDS on Accept-Encoding even when it went out
    // uncompressed — the header presence check makes the carry uniform
    if !varies_on_accept_encoding(&resp.headers) {
        resp.headers.append("Vary", "accept-encoding");
    }
    resp
}

fn not_modified(if_none_match: &str, held_etag: &str, vary_200: &str) -> Response {
    let mut resp = Response::status(304);
    // a 304 stands for the response the client already holds: same
    // Vary, and the weak form when the held copy is the compressed one
    if if_none_match.contains(&weak_form(held_etag)) {
        resp.headers.insert("ETag", weak_form(held_etag));
    } else {
        resp.headers.insert("ETag", held_etag.to_string());
    }
    resp.headers.insert("Vary", vary_200.to_string()); // same as the 200
    resp
}

fn cors_echo(origin: &str, wildcard: bool, resp: &mut Response) {
    resp.headers.insert("Access-Control-Allow-Origin", origin.to_string());
    if !wildcard {
        // the answer depends on the request's origin: one cache
        // entry per origin
        resp.headers.append("Vary", "origin");
    }
}
"#.to_string(),
        family: SecFamily::InputValidation,
    }
}
