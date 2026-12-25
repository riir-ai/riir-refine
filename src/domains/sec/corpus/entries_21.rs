//! Entries slice 21 — Batch 613, the divergentlabsxyz/alderson batch (Plan
//! 606 / Research 611 the controlling record; verdict gate session
//! `159887ca-b04d-4bd1-b179-dda8187dfd7c` r3 AGREE): ONE suggest-only
//! `CryptoHygiene` rule, the OUTBOUND half of the webhook family.
//!
//! SOURCE: github.com/divergentlabsxyz/alderson @
//! `f305633fec14af2b0315b51bbfb06b68ee7d5e4c` (Apache-2.0 in-tree; quotes
//! byte-verified at the pin 2026-12-26). Fixtures:
//! `fixtures/b613_sec_fixtures.rs` (standalone debug AND -O). Same landing:
//! the wipe-at-cap arm on `proposers::keyed_state_cap` and three
//! count-neutral faces on `entries_01` ×2 and `entries_02`.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic - grows with distillation batches.
pub(super) fn entries() -> Vec<SecRule> {
    vec![signed_webhook_timestamp_and_body()]
}

#[must_use]
fn signed_webhook_timestamp_and_body() -> SecRule {
    SecRule {
        rule_id: "signed-webhook-timestamp-and-body".to_string(),
        sec_concept: r#"an OUTBOUND webhook delivery signs `"{ts}.{body}"` — HMAC-SHA256 over the timestamp, a separator and the exact bytes sent — and carries the same timestamp and a `sha256=`-prefixed signature as headers. Two defects: UNSIGNED (the sender holds a signing secret and never uses it, so the receiver cannot tell a delivery from a forgery) and BODY-ONLY (the MAC never expires, so one captured delivery replays forever). A timestamp header left OUT of the MAC is no better: an attacker refreshes the header and replays. The source verbatim: `signed_msg.extend_from_slice(ts_str.as_bytes()); signed_msg.push(b'.'); signed_msg.extend_from_slice(&body_bytes);` then `format!("sha256={}", hmac_sha256_hex(secret.as_bytes(), &signed_msg))`, sent beside `X-Alderson-Timestamp`. RETRY NOTE: the source computes the timestamp ONCE before its retry loop, so the signature ages through the backoff; keep the total backoff under the receiver's tolerance window or re-sign per attempt. The complement of webhook-signature-over-raw-bytes (which bytes the RECEIVER verifies; it leaves the timestamp binding to the scheme) and constant-time-secret-compare (how the receiver compares). Suggest-only: header names, tolerance and key rotation are the receiver's contract. Gates (`proposers::webhook_replay_binding`): a POST with a body in one fn, webhook/hook/alert/callback vocabulary on the fn or URL, and no other authenticator; UNSIGNED also needs a secret-named identifier, because Slack/Discord-style incoming webhooks carry the credential in the URL and have nothing to sign; BODY-ONLY needs a signature header and no freshness word in the fn. Honest recall limits: a timestamp sent but not MACed is missed parse-only; helpers that hide the header literal are unconnected. Census 2026-12-26: 0 findings over 14,925 files of the swept repos (no false positive; no live instance either). Batch 613 / Plan 606 / Research 611 (divergentlabsxyz/alderson @ f305633fec14af2b0315b51bbfb06b68ee7d5e4c, Apache-2.0 — class provenance; the fixture is an original synthesis)."#
            .to_string(),
        buggy_code: r#"// BUGGY: the MAC covers the body alone, so a captured delivery
// verifies forever and the receiver cannot detect a replay.
async fn deliver_webhook(client: &Client, url: &str, secret: &[u8], body: Vec<u8>) -> Result<(), SendError> {
    let signature = format!("sha256={}", hmac_sha256_hex(secret, &body));
    client
        .post(url)
        .header("X-Signature-256", signature)
        .body(body)
        .send()
        .await?;
    Ok(())
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the MAC covers "{ts}.{body}" and the same timestamp travels
// in a header, so the receiver rejects anything outside its window.
async fn deliver_webhook(client: &Client, url: &str, secret: &[u8], body: Vec<u8>) -> Result<(), SendError> {
    let timestamp = unix_seconds().to_string();
    let mut signed = Vec::with_capacity(timestamp.len() + 1 + body.len());
    signed.extend_from_slice(timestamp.as_bytes());
    signed.push(b'.');
    signed.extend_from_slice(&body);
    let signature = format!("sha256={}", hmac_sha256_hex(secret, &signed));
    client
        .post(url)
        .header("X-Timestamp", timestamp)
        .header("X-Signature-256", signature)
        .body(body)
        .send()
        .await?;
    Ok(())
}
"#
        .to_string(),
        family: SecFamily::CryptoHygiene,
    }
}
