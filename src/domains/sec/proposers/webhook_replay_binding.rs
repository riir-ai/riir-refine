//! `signed-webhook-timestamp-and-body` — SUGGEST-ONLY detector (Batch 613,
//! the divergentlabs/alderson distill; Research 611 / Plan 606).
//!
//! An OUTBOUND webhook delivery proves who sent it and WHEN only if the MAC
//! covers `"{ts}.{body}"` and the same timestamp travels in a header. Two
//! defects:
//!
//! - **Unsigned**: the sender holds a signing secret and never signs, so the
//!   receiver cannot tell the delivery from a forgery.
//! - **Body-only**: the signature is valid forever, so one captured delivery
//!   replays indefinitely.
//!
//! The complement of `webhook-signature-over-raw-bytes` (which bytes the
//! RECEIVER verifies); that rule deliberately leaves the timestamp binding to
//! the scheme.
//!
//! ## Strict gates (refuse more than fires)
//!
//! - **A webhook POST in one fn**: a one-argument `.post(..)` plus a
//!   `.body(..)`/`.json(..)`, with webhook/hook/alert/callback as an exact
//!   word segment of the fn name or an identifier/literal in the URL
//!   argument.
//! - **Unsigned needs a secret in the fn** (an identifier carrying `secret`
//!   or `signing`). Slack/Discord-style incoming webhooks carry the
//!   credential in the URL and have nothing to sign: silent.
//! - **Another authenticator silences**: `bearer_auth`, `basic_auth`, or an
//!   `authorization` header.
//! - **Body-only needs a signature header and NO freshness word anywhere in
//!   the fn** (ts/timestamp/time/nonce/epoch).
//!
//! ## Honest recall limits
//!
//! - A timestamp sent in a header but left OUT of the MAC is missed: parse
//!   only, the freshness word is taken as evidence of binding.
//! - Signing in a helper that hides the header literal, or a POST and its
//!   signature split across fns, is unconnected.
//! - Macro bodies are never descended into; `#[cfg(test)]` mods are skipped.
//!
//! Why suggest-only: header names, the tolerance window and key rotation are
//! the receiver's contract. NO `FIXABLE_SEC` membership, NO `collect_edits`.

use std::ops::Range;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, File};

use super::keyed_state_cap::name_segments;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebhookDefect {
    Unsigned,
    BodyOnly,
}

/// One outbound webhook delivery without a replay-safe signature.
#[derive(Debug, Clone)]
pub struct WebhookReplayFinding {
    /// Byte range of the `.post(..)` call.
    pub site_span: Range<usize>,
    pub defect: WebhookDefect,
    pub advice: &'static str,
}

/// The fixed advice text (single source, tested).
pub const ADVICE: &str = "sign outbound webhooks over `\"{ts}.{body}\"` \
(HMAC-SHA256 of the exact bytes sent) and send the timestamp and the \
`sha256=`-prefixed signature as headers: without a MAC the receiver cannot \
reject forgeries, and a body-only MAC replays forever (Batch 613, \
suggest-only)";

const WEBHOOK_WORDS: &[&str] = &["webhook", "webhooks", "hook", "alert", "alerts", "callback"];
const SECRET_WORDS: &[&str] = &["secret", "signing"];
const FRESHNESS_WORDS: &[&str] = &["ts", "timestamp", "time", "nonce", "epoch"];

/// Detect outbound webhook deliveries without a replay-safe signature
/// (suggest-only; no edits are produced by this module, ever).
#[must_use]
pub fn detect(_source: &str, file: &File) -> Vec<WebhookReplayFinding> {
    let mut v = FnWalker::default();
    v.visit_file(file);
    v.findings
}

#[derive(Default)]
struct FnWalker {
    findings: Vec<WebhookReplayFinding>,
}

impl FnWalker {
    fn scan(&mut self, sig: &syn::Signature, block: &syn::Block) {
        let mut s = Signals::default();
        s.visit_signature(sig);
        s.visit_block(block);
        let Some((site_span, url_is_webhook)) = s.post else {
            return;
        };
        let names_webhook = url_is_webhook || has_word(&sig.ident.to_string(), WEBHOOK_WORDS);
        if !names_webhook || !s.has_body {
            return;
        }
        let defect = match s.auth {
            Auth::SignatureHeader if !s.freshness => WebhookDefect::BodyOnly,
            Auth::None if s.secret => WebhookDefect::Unsigned,
            _ => return,
        };
        self.findings.push(WebhookReplayFinding {
            site_span,
            defect,
            advice: ADVICE,
        });
    }
}

impl<'ast> Visit<'ast> for FnWalker {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.scan(&f.sig, &f.block);
        syn::visit::visit_item_fn(self, f);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.scan(&f.sig, &f.block);
        syn::visit::visit_impl_item_fn(self, f);
    }

    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !super::keyed_state_cap::is_test_mod(m) {
            syn::visit::visit_item_mod(self, m);
        }
    }
}

/// How the delivery proves its sender; the strongest evidence wins.
#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Auth {
    #[default]
    None,
    SignatureHeader,
    Other,
}

#[derive(Default)]
struct Signals {
    /// The first `.post(url)` and whether its URL argument names a webhook.
    post: Option<(Range<usize>, bool)>,
    has_body: bool,
    auth: Auth,
    secret: bool,
    freshness: bool,
}

impl Signals {
    fn note_header(&mut self, name: &Expr) {
        let text = name.to_token_stream().to_string().to_ascii_lowercase();
        if text.contains("authorization") {
            self.auth = Auth::Other;
        } else if text.contains("signature") || text.contains("hmac") {
            self.auth = self.auth.max(Auth::SignatureHeader);
        }
    }
}

impl<'ast> Visit<'ast> for Signals {
    // A nested fn is its own delivery scope; `FnWalker` scans it separately.
    fn visit_item(&mut self, _: &'ast syn::Item) {}

    fn visit_ident(&mut self, ident: &'ast proc_macro2::Ident) {
        let name = ident.to_string();
        self.secret |= has_word(&name, SECRET_WORDS);
        self.freshness |= has_word(&name, FRESHNESS_WORDS);
    }

    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        match (m.method.to_string().as_str(), m.args.len()) {
            ("post", 1) if self.post.is_none() => {
                let url = m.args[0].to_token_stream().to_string();
                let is_webhook = url
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| has_word(word, WEBHOOK_WORDS));
                self.post = Some((m.span().byte_range(), is_webhook));
            }
            ("body" | "json", 1) => self.has_body = true,
            ("bearer_auth" | "basic_auth", _) => self.auth = Auth::Other,
            ("header" | "insert" | "append", 2) => self.note_header(&m.args[0]),
            _ => {}
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

fn has_word(name: &str, words: &[&str]) -> bool {
    name_segments(name)
        .iter()
        .any(|segment| words.contains(&segment.as_str()))
}

#[cfg(test)]
mod tests {
    use super::{WebhookDefect, detect};

    fn defects(src: &str) -> Vec<WebhookDefect> {
        let file = syn::parse_file(src).expect("fixture parses");
        detect(src, &file).into_iter().map(|f| f.defect).collect()
    }

    fn sender(args: &str, body: &str) -> String {
        format!("async fn deliver_webhook(client: &Client, url: &str, {args}) {{ {body} }}")
    }

    #[test]
    fn unused_secret_fires_unsigned() {
        let src = sender(
            "secret: &str, body: Vec<u8>",
            "client.post(url).body(body).send().await;",
        );
        assert_eq!(defects(&src), [WebhookDefect::Unsigned]);
    }

    #[test]
    fn signature_without_freshness_fires_body_only() {
        let src = sender(
            "secret: &str, body: Vec<u8>",
            "let sig = hmac_hex(secret, &body); client.post(url).header(\"X-Signature-256\", sig).body(body).send().await;",
        );
        assert_eq!(defects(&src), [WebhookDefect::BodyOnly]);
    }

    #[test]
    fn url_argument_alone_carries_the_vocabulary() {
        let src = "impl Sender { fn push(&self) { self.http.post(&self.cfg.webhook_url).json(&self.event).header(\"X-Signature\", self.sign()).send(); } }";
        assert_eq!(defects(src), [WebhookDefect::BodyOnly]);
    }

    #[test]
    fn safe_and_unrelated_senders_stay_silent() {
        for src in [
            // timestamp and body bound
            sender(
                "secret: &str, ts: &str, body: Vec<u8>",
                "let sig = hmac_hex(secret, &bind(ts, &body)); client.post(url).header(\"X-Timestamp\", ts).header(\"X-Signature-256\", sig).body(body).send().await;",
            ),
            // incoming-webhook style: the URL is the credential
            sender("text: String", "client.post(url).json(&text).send().await;"),
            // another authenticator
            sender(
                "secret: &str, body: Vec<u8>",
                "client.post(url).bearer_auth(secret).body(body).send().await;",
            ),
            sender(
                "secret: &str, body: Vec<u8>",
                "client.post(url).header(\"Authorization\", secret).body(body).send().await;",
            ),
            // not a webhook
            "fn login(client: &Client, secret: &str) { client.post(\"/token\").json(&secret).send(); }".to_string(),
            // a router's two-argument-free POST registration has no body
            "fn webhook_routes(secret: State) -> Router { Router::new().post(handler) }".to_string(),
            format!(
                "#[cfg(test)] mod tests {{ {} }}",
                sender("secret: &str, body: Vec<u8>", "client.post(url).body(body).send().await;")
            ),
        ] {
            assert!(defects(&src).is_empty(), "{src}");
        }
    }
}
