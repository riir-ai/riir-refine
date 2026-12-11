//! `middleware-shared-state-constructed-once` — SUGGEST-ONLY detector
//! (Batch 488, the joshrotenberg/cratesio-mcp distill; Research 500 /
//! Plan 467, verdict gate session `b1b350e1` round-1 AGREE, raised B−).
//!
//! A stateful control (rate limiter / bulkhead / cache / semaphore /
//! throttle) constructed inside a per-request path — a tower-style
//! `Layer::layer` impl or a `Service::call` body — silently resets every
//! call: the source's own issue #213 sentence is the specimen, verbatim
//! ("tower-mcp's HTTP transport calls `layer()` once per request, so
//! every request met a full allowance and neither limit ever applied").
//! The failure mode is a security control present, compiling, and INERT.
//!
//! ## The law (the source's own three-part repair, generalized)
//!
//! 1. **State lives outside the per-request path** — held by the layer
//!    struct (an `Arc` cloned in `layer()`), never constructed inside it;
//! 2. **the once-only constructor is the shared one** (`build_with_handle`,
//!    or your framework's equivalent) — the plain `build()` shape is the
//!    defect when called per request;
//! 3. **the pair ships as one stack** (the cache + its correlation repair,
//!    the limiter + the bulkhead) so a half-shared config cannot happen.
//!
//! ## Why suggest-only (never a fix)
//!
//! The repair is an architectural move (where the state lives, which
//! constructor, what the pair is) — never a mechanical rewrite. NO
//! `FIXABLE_SEC` membership, NO `collect_edits` arm.
//!
//! ## Strict gates (refuse more than fires)
//!
//! - **Two predicates, both required**: the method is named `layer` or
//!   `call` (the two per-request seams), AND the body carries BOTH a
//!   resilience-family vocabulary AND a construction spelling
//!   (`::new(` / `.builder(` / `::builder` / `::build` / `::from(`).
//!   A `layer()` that only clones an `Arc` from `self` fires nothing
//!   (no construction); a body that merely READS a config field named
//!   `rate_limit_rps` fires nothing (no construction).
//! - Boot-time constructors (`fn new`, `main`) are the FIX shape and
//!   never fire — they are not the two per-request seams.
//! - `#[cfg(test)]` mods skipped; macro tokens never descended into
//!   (the house recall limit).
//!
//! ## Honest recall limits (stated per the verdict)
//!
//! - A construction reached per request through a helper fn or a closure
//!   the seam calls is not connected parse-only (the cross-fn limit).
//! - A framework whose `layer()` genuinely runs once at boot is the
//!   ANTI-REGIME (carried in-rule) — the detector cannot prove the
//!   call cadence, it proves the SHAPE; review decides. Suggest-only
//!   is the blast-radius control.
//! - Family vocabulary is a fixed list (rate limiter / bulkhead /
//!   circuit breaker / shared cache / semaphore / throttle spellings);
//!   a control outside the list is an honest NO.
//! - Batch 488 / Plan 467 / Research 500 (joshrotenberg/cratesio-mcp @
//!   `025b7bdf`, dual MIT OR Apache-2.0 — cited as class provenance;
//!   the fixture is an original synthesis).

use std::ops::Range;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{File, Item};

/// One detected per-request middleware construction.
#[derive(Debug, Clone)]
pub struct MiddlewareStateFinding {
    /// Byte range of the per-request method body.
    pub site_span: Range<usize>,
    /// The body's source text.
    pub site_text: String,
    /// The seam method's name (`layer` or `call`).
    pub method: String,
    /// The advice line (build once, outside the per-request path).
    pub advice: &'static str,
}

/// The fixed advice text (single source, tested).
pub const ADVICE: &str = "construct shared middleware state ONCE outside the \
per-request path: a tower-style transport rebuilds the stack per request, so a \
rate limiter / bulkhead / cache built inside `layer()` or `Service::call` hands \
every request a fresh allowance and never limits anything — hold the state in \
the layer struct (Arc-clone in layer()) and build it at boot with the \
once-only constructor, shipping the control and its repair as one stack \
(middleware-shared-state-constructed-once; Batch 488, suggest-only)";

/// Resilience/control family vocabulary (lowercase substring scan over
/// the space-stripped token text).
const FAMILY_MARKERS: &[&str] = &[
    "ratelimiter",
    "rate_limiter",
    "limiter",
    "bulkhead",
    "circuitbreaker",
    "sharedcache",
    "cache_layer",
    "cachelayer",
    "semaphore",
    "throttle",
    "resilience",
];

/// Construction spellings (the body must CONSTRUCT, not merely read).
const CONSTRUCTION_MARKERS: &[&str] = &["::new(", ".builder(", "::builder", "::build", "::from("];

/// The two per-request seams.
const SEAM_METHODS: &[&str] = &["layer", "call"];

/// Detect resilience state constructed inside a per-request seam
/// (suggest-only; no edits are produced by this module, ever).
#[must_use]
pub fn detect(source: &str, file: &File) -> Vec<MiddlewareStateFinding> {
    let mut findings = Vec::new();
    for item in &file.items {
        collect_in_item(source, item, &mut findings);
    }
    findings
}

fn collect_in_item(source: &str, item: &Item, findings: &mut Vec<MiddlewareStateFinding>) {
    match item {
        Item::Impl(imp) => {
            for ii in &imp.items {
                if let syn::ImplItem::Fn(m) = ii {
                    let name = m.sig.ident.to_string();
                    if !SEAM_METHODS.contains(&name.as_str()) {
                        continue;
                    }
                    let text = m.block.to_token_stream().to_string();
                    let flat = text.replace(' ', "").to_ascii_lowercase();
                    let family = FAMILY_MARKERS.iter().any(|m| flat.contains(m));
                    let constructs = CONSTRUCTION_MARKERS.iter().any(|m| flat.contains(m));
                    if family && constructs {
                        let span = m.block.span().byte_range();
                        if span.end <= source.len() {
                            findings.push(MiddlewareStateFinding {
                                site_span: span.clone(),
                                site_text: source[span].to_string(),
                                method: name,
                                advice: ADVICE,
                            });
                        }
                    }
                }
            }
        }
        Item::Mod(m) => {
            // Comment guard (house discipline): #[cfg(test)] mods are
            // fixture habitat, not production middleware paths.
            if m.attrs.iter().any(|a| {
                a.path().is_ident("cfg") && a.meta.to_token_stream().to_string().contains("test")
            }) {
                return;
            }
            if let Some((_, items)) = &m.content {
                for nested in items {
                    collect_in_item(source, nested, findings);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::detect;

    fn findings(src: &str) -> Vec<super::MiddlewareStateFinding> {
        let file = syn::parse_file(src).expect("fixture parses");
        detect(src, &file)
    }

    /// The #213 shape verbatim: a limiter built inside `layer()`.
    #[test]
    fn limiter_built_in_layer_fires() {
        let src = "pub struct ThrottleLayer;\n\n\
             impl<S> tower::Layer<S> for ThrottleLayer {\n    \
             type Service = Throttle<S>;\n    \
             fn layer(&self, inner: S) -> Self::Service {\n        \
             let limiter = RateLimiterLayer::builder().limit(10).build();\n        \
             Throttle { inner, limiter }\n    \
             }\n}\n";
        let f = findings(src);
        assert_eq!(f.len(), 1, "one finding expected: {f:?}");
        assert_eq!(f[0].method, "layer");
        assert_eq!(f[0].advice, super::ADVICE);
    }

    /// The `Service::call` arm: fresh state per call fires too.
    #[test]
    fn state_built_in_call_fires() {
        let src = "impl Handler {\n    \
             fn call(&mut self, req: Req) -> Res {\n        \
             let limiter = RateLimiter::new(10);\n        \
             limiter.check(req)\n    \
             }\n}\n";
        let f = findings(src);
        assert_eq!(f.len(), 1, "call-arm construction fires: {f:?}");
        assert_eq!(f[0].method, "call");
    }

    /// A boot-time constructor (the FIX shape) never fires.
    #[test]
    fn boot_constructor_silent() {
        let src = "pub struct ThrottleLayer { limiter: Arc<RateLimiter> }\n\n\
             impl ThrottleLayer {\n    \
             fn new(limit: u32) -> Self {\n        \
             Self { limiter: Arc::new(RateLimiter::new(limit)) }\n    \
             }\n    \
             fn layer(&self, inner: S) -> Throttle<S> {\n        \
             Throttle { inner, limiter: Arc::clone(&self.limiter) }\n    \
             }\n}\n";
        assert!(
            findings(src).is_empty(),
            "boot construction is the fix shape"
        );
    }

    /// A `layer()` that only CLONES shared state fires nothing (no
    /// construction spelling).
    #[test]
    fn clone_only_layer_silent() {
        let src = "impl MyLayer {\n    \
             fn layer(&self, inner: S) -> MyService {\n        \
             MyService { inner, limiter: Arc::clone(&self.limiter) }\n    \
             }\n}\n";
        assert!(findings(src).is_empty());
    }

    /// A body that only READS a rate-limit config field fires nothing
    /// (family vocabulary without a construction spelling).
    #[test]
    fn read_only_body_silent() {
        let src = "impl MyLayer {\n    \
             fn layer(&self, inner: S) -> MyService {\n        \
             MyService { inner, limit: self.rate_limiter_config.rps }\n    \
             }\n}\n";
        assert!(findings(src).is_empty());
    }

    /// An unrelated construction inside `call` (not the family) fires
    /// nothing — precision gate.
    #[test]
    fn non_family_construction_silent() {
        let src = "impl Store {\n    \
             fn call(&mut self, key: &str) -> Option<V> {\n        \
             let mut map = HashMap::new();\n        \
             map.get(key).cloned()\n    \
             }\n}\n";
        assert!(findings(src).is_empty());
    }

    /// `#[cfg(test)]` mods are skipped (house discipline).
    #[test]
    fn test_mods_skipped() {
        let src = "#[cfg(test)]\nmod tests {\n    \
             impl FakeLayer {\n        \
             fn layer(&self, inner: S) -> Fake<S> {\n            \
             Fake { inner, limiter: RateLimiter::new(1) }\n        \
             }\n    \
             }\n}\n";
        assert!(findings(src).is_empty());
    }
}
