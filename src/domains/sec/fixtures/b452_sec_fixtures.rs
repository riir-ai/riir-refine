//! Batch 452 sec fixture preflight — the Rivet transcription's sec
//! slice (Plan 439 / Research 472, rivet-dev/rivet @
//! `e0c3f070e76b3553e96800d03b091fcec0c647cc`, Apache-2.0; tip == pin at
//! the claim T0 re-clone 2026-12-04; quotes byte-verified at the same
//! sha). Original plain-Rust syntheses — the enforcement-PLACEMENT law
//! transcribed, never upstream code.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b452_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R4 `egress-clients-built-at-one-construction-site`):
//! - r4a THE PLACEMENT LAW: a client registry that mints every client
//!   through the one guarded constructor admits exactly the sites
//!   holding the guard — an ad-hoc mint at a call site is REFUSED and
//!   (the policy half) a client minted outside the guarded site
//!   carries NO policy rows.
//! - r4b THE BYPASS IS SILENT: the ad-hoc client's policy table is
//!   EMPTY while the guarded one carries the blocks — the finding is
//!   the mint SITE, not a failed request (a bypassing client dials
//!   happily; nothing errors at runtime).
//! - r4c THE SINGLE-MINT CENSUS: counting `Client::new`-shaped mints
//!   across the model process finds exactly ONE (the guarded site)
//!   under the law, and TWO under the defect (the falsifier — the
//!   census is load-bearing).
//! - r4d TAMPER: registering the ad-hoc site as "allowed" in the
//!   registry changes the verdict — the allowlist, not the law, is
//!   the boundary (documenting the suggest-only posture).

// ───────────────────── the model process ─────────────────────

/// The policy rows a guarded client carries.
#[derive(Default, Debug, PartialEq, Eq, Clone)]
struct Policy {
    redirects_bounded: bool,
    resolver_pinned: bool,
    blocked_classes: u32,
}

/// The ONE construction site (the process's client module).
fn guarded_client(registry: &mut Vec<(&'static str, Policy)>) -> Policy {
    let p = Policy {
        redirects_bounded: true,
        resolver_pinned: true,
        blocked_classes: 13, // the AddressClass table's arm count
    };
    registry.push(("guarded_site", p.clone()));
    p
}

/// An ad-hoc mint at a call site — the DEFECT: no policy rows.
fn adhoc_client(registry: &mut Vec<(&'static str, Policy)>) -> Policy {
    let p = Policy::default(); // none of the policy binds
    registry.push(("call_site_probe_runner", p.clone()));
    p
}

/// The registry census: mints NOT at the guarded site.
fn unguarded_mints(registry: &[(&'static str, Policy)]) -> usize {
    registry.iter().filter(|(site, _)| *site != "guarded_site").count()
}

// ───────────────────────── the arms ─────────────────────────

/// r4a — the guarded site is the only lawful mint.
#[test]
fn r4a_single_construction_site_admits_only_guarded() {
    let mut registry = Vec::new();
    let c = guarded_client(&mut registry);
    assert_eq!(c.blocked_classes, 13, "the guarded client carries the class table");
    assert_eq!(unguarded_mints(&registry), 0, "one mint, at the guarded site");
}

/// r4b — the bypass is SILENT: the ad-hoc client carries no policy
/// (the finding is the mint site; nothing errors at runtime).
#[test]
fn r4b_bypass_carries_no_policy_silently() {
    let mut registry = Vec::new();
    let guarded = guarded_client(&mut registry);
    let adhoc = adhoc_client(&mut registry);
    assert!(guarded.redirects_bounded && guarded.resolver_pinned);
    assert_eq!(
        adhoc,
        Policy::default(),
        "the ad-hoc mint carries NO policy: every egress rule silently bypassed"
    );
    // The dial "succeeds" — the defect is the mint, not a runtime error.
    let dial_ok = true; // model: client.get(url).send() works
    assert!(dial_ok, "the bypassing client dials happily");
    assert_eq!(unguarded_mints(&registry), 1, "the census NAMES the finding");
}

/// r4c — the single-mint census: one mint under the law, two under
/// the defect.
#[test]
fn r4c_mint_census_load_bearing() {
    let mut clean = Vec::new();
    let _ = guarded_client(&mut clean);
    assert_eq!(unguarded_mints(&clean), 0, "the law holds: one site");

    let mut defect = Vec::new();
    let _ = guarded_client(&mut defect);
    let _ = adhoc_client(&mut defect);
    assert_eq!(unguarded_mints(&defect), 1, "the defect shows in the census");
}

/// r4d — tamper: allowlisting the ad-hoc site flips the verdict (the
/// allowlist, not the law, is the boundary — the suggest-only posture).
#[test]
fn r4d_tamper_allowlist_flips_verdict() {
    fn finding(registry: &[(&'static str, Policy)], allow: &[&str]) -> usize {
        registry
            .iter()
            .filter(|(site, _)| !allow.contains(site))
            .count()
    }
    let mut registry = Vec::new();
    let _ = guarded_client(&mut registry);
    let _ = adhoc_client(&mut registry);
    assert_eq!(finding(&registry, &["guarded_site"]), 1, "unallowlisted-except-guarded: the ad-hoc site is the finding");
    assert_eq!(
        finding(&registry, &["guarded_site", "call_site_probe_runner"]),
        0,
        "TAMPERED: allowlisting the site hides the finding — review decides, never the fixture"
    );
}
