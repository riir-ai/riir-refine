//! Batch 549, Plan 544 R1. Client-side redirect policy for bearer requests.

use crate::domains::sec::{SecFamily, SecRule};

pub(super) fn entries() -> Vec<SecRule> {
    vec![SecRule {
        rule_id: "client-redirect-same-origin-gate-bearer-never-crosses-origin".to_string(),
        sec_concept: "Before following a redirect with a bearer credential, resolve Location \
against the current URL and compare the resulting origin to the origin authorized for that \
credential. Compare scheme, canonical host and effective port. A host-only comparison permits \
a downgrade or a different service on the same host. Refuse missing or invalid destinations. \
Disable automatic following so every hop passes this check before the next request is built. \
For this read-only policy, allow GET and HEAD through five redirects. Reject a sixth hop and \
any write method, even with an idempotency key. A separate service requiring cross-origin \
downloads needs an independently authorized request without ambient credentials. \
The server-side open-redirect-unvalidated-target rule checks a redirect producer. This rule \
protects credentials at the client consuming the redirect. Marking headers sensitive protects \
logs only. Source: Gradiated/grad @ 151d2dd63fa730e4b1c9a2116df02b62502b1c12 (MIT), \
sdks/rust/src/transport.rs:32,275-279,645-672. The upstream guard is present. \
Original fixture p544_transport.rs::redirect_boundary covers the method, origin and hop limit \
after URL resolution. Suggest-only. Batch 549 / Plan 544 / Research 544. FACE (Batch 651, Plan 670 / Research 665, count-neutral; oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696, Apache-2.0): FOLLOWING the redirect without the token, where the target is public and only the credential is private, as with a model hub that redirects to its CDN. crates/konyok-pull/src/http.rs:6-8 follows redirects itself, 'every hop decides afresh whether the token goes along', and compares scheme, host and port, because the client library's own same-host rule 'ignores the port'. Two settings keep the library out of it: no automatic redirects, and never forward auth headers. The number of hops is capped. Each hop is decided on its own, so a chain that returns to the home origin gets the token again. That is right only while the home origin may receive any path a foreign server names, so refuse the return where that is not so. Fixture: fixtures/b670_sec_fixtures.rs f670_f1."
            .to_string(),
        buggy_code: r#"// Resolved origins contain scheme, canonical host and effective port.
type Origin<'a> = (&'a str, &'a str, u16);

fn follow(method: &str, initial: Origin<'_>, next: Origin<'_>, followed: u8) -> bool {
    followed < 5 && matches!(method, "GET" | "HEAD") && initial.1 == next.1
}"#
        .to_string(),
        fixed_code: r#"// Resolved origins contain scheme, canonical host and effective port.
type Origin<'a> = (&'a str, &'a str, u16);

fn follow(method: &str, initial: Origin<'_>, next: Origin<'_>, followed: u8) -> bool {
    followed < 5 && matches!(method, "GET" | "HEAD") && initial == next
}"#
        .to_string(),
        family: SecFamily::InputValidation,
    }]
}
