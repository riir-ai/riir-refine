//! riir-refine Issue 276 (seal-sprints sprint!462 T3, owner call 2026-12-11):
//! `cargo refine login` — and every account-signing path — refuses a
//! non-riir.ai service host. Dapps do not leak into each other: the same
//! account key must never register/bind its identity rows on another
//! instance's ledger. Measured incident: `RIIR_REFINE_KAT_SERVICE_URL=
//! https://mainnet.sealmax.online` let the refine CLI register a passkey on
//! sealmax's ledger for the shared riir-auth key, and the seal editor (same
//! key) then hit `403 passkey_required … run cargo refine login` — the
//! instance had silently taken over the shared identity.
//!
//! **The gate is the IDENTITY plane, not the whole URL seam.** The ambient
//! tails (burn sync, mining push, fixstat) are never-exit-code lanes and are
//! deliberately OUT — they keep their fail-soft behavior. The owner-key
//! surfaces (`admin call`, `tuna get/send`, `genesis status/submit`) are the
//! T3 exemption BY CONSTRUCTION: the owner legitimately administers
//! instances, so those entries never call this gate. `refill` and `wetrun`
//! carry their own posture gates (devnet-ops / the wetrun admit ladder).
//!
//! **Admitted hosts:** the riir.ai family (`mainnet.riir.ai` — the canonical
//! mainnet API host, its apex alias `riir.ai` and the gen-1 hosts folding
//! through [`crate::kat_service_urls::canonical_service_url`]; the points
//! plane's `tuna.riir.ai`, the same gen-2 worker + ledger), the documented
//! dev host (`devnet.gist.rs` — cfg'd out at a `net-mainnet`-only
//! compilation, where the net pin refuses the URL one seam earlier anyway),
//! and loopback (the wrangler-dev lane). Everything else hosted refuses.
//!
//! **The dev escape (tests only):** `RIIR_REFINE_KAT_IDENTITY_HOSTS_ALLOW`
//! — a comma list of extra host names. An env var can never CLEAR a
//! refusal; it can only widen, and the CLI prints that it did (the operator
//! should see the gate was opened, not silently pass).

/// The dev/test escape env (never a production dial target — a test rig on
/// a staging worker of ANOTHER domain only).
pub const IDENTITY_HOSTS_ALLOW_ENV: &str = "RIIR_REFINE_KAT_IDENTITY_HOSTS_ALLOW";

/// The points plane's own host — the gen-2 worker's custom domain
/// (`points_client::DEFAULT_SERVICE_URL`'s host; same worker + ledger as the
/// mainnet API host, so the identity family admits it — the same reason the
/// net pin admits it, `kat_net_pin::pinned_allowed_hosts`).
const POINTS_HOST: &str = "tuna.riir.ai";

/// The hosts the identity plane admits on any posture. Order is display
/// order; membership is exact-host (case-folded), never substring.
#[must_use]
pub fn admitted_hosts() -> Vec<&'static str> {
    // `mut` is load-bearing only where the devnet row below compiles in; at
    // the mainnet-only pin the push cfg's out and rustc (which sees only that
    // posture) flags the binding. Allow exactly there — never blanket, never
    // remove the `mut` (the devnet posture still mutates).
    #[cfg_attr(
        all(feature = "net-mainnet", not(feature = "net-devnet")),
        allow(unused_mut)
    )]
    let mut set = vec![crate::kat_service_urls::MAINNET_HOST, POINTS_HOST];
    // The devnet const is compile-to-nothing at a mainnet-only pin (the
    // net-pin doctrine): the admitted row disappears with it — unreachable
    // anyway, because the net pin refuses the URL inside
    // `command_service_url()` one step before this gate.
    #[cfg(not(all(feature = "net-mainnet", not(feature = "net-devnet"))))]
    set.push(crate::kat_service_urls::DEVNET_HOST);
    set
}

/// The escape env's extra hosts (trimmed, lowercased, empties dropped). A
/// missing/unset env is an empty list; a set-but-empty value is too (an
/// empty segment never admits a wildcard).
#[must_use]
fn escape_hosts() -> Vec<String> {
    std::env::var(IDENTITY_HOSTS_ALLOW_ENV)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Classify a resolved service URL for the identity plane.
///
/// Legacy aliases and apex spellings fold through
/// [`crate::kat_service_urls::canonical_service_url`] FIRST, so
/// `https://riir.ai` and `https://mainnet.gist.rs` are the mainnet host.
/// Loopback stays loopback (the wrangler-dev lane). `Ok` carries the
/// canonical form; `Err` is the user-facing refusal naming the family, the
/// dapps-isolation reason, and the escape — the CLI prints it verbatim and
/// exits 2 before any network call.
///
/// # Errors
///
/// The URL's host is hosted, not in the identity family, and not on the
/// escape list.
pub fn classify(url: &str) -> Result<String, String> {
    let canonical = crate::kat_service_urls::canonical_service_url(url.trim());
    let Some(host) = crate::kat_service_config::host_of(&canonical) else {
        // Unparseable — the net pin's validate half already refuses junk
        // URLs upstream; here the conservative direction is the refusal.
        return Err(refusal_text(&canonical, "(unparseable host)"));
    };
    let lowered = host.to_ascii_lowercase();
    if crate::kat_service_config::is_loopback_host(&lowered) {
        return Ok(canonical);
    }
    if admitted_hosts().iter().any(|h| *h == lowered) {
        return Ok(canonical);
    }
    if escape_hosts().contains(&lowered) {
        return Ok(canonical);
    }
    Err(refusal_text(&canonical, host))
}

/// The T2 refusal text: names the reason (dapps never share an identity),
/// the family, the refused host, and the escape.
#[must_use]
fn refusal_text(url: &str, host: &str) -> String {
    let family = admitted_hosts()
        .iter()
        .map(|s| (*s).to_string())
        .chain(escape_hosts())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "this CLI signs in to riir.ai only — instances such as sealmax have their own \
         sign-in; the account identity must not bind across dapps (seal-sprints 462).\n  \
         refused url: {url} (host {host})\n  \
         admitted hosts: {family}, loopback\n  \
         dev/test escape: {IDENTITY_HOSTS_ALLOW_ENV}=<host>[,<host>…]"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_measured_incident_url_refuses_with_the_reason_and_escape() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        let err = classify("https://mainnet.sealmax.online").unwrap_err();
        assert!(err.contains("sealmax"), "{err}");
        assert!(err.contains("signs in to riir.ai only"), "{err}");
        assert!(err.contains(IDENTITY_HOSTS_ALLOW_ENV), "{err}");
        // T3's shape: the refusal names the isolation law, not a net-pin
        // rebuild — a rebuild hint would misroute the remedy.
        assert!(!err.contains("rebuild"), "{err}");
    }

    #[test]
    fn foreign_hosted_hosts_refuse() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        for url in [
            "https://ledger.example.com",
            "https://sealmax.online",
            "https://kat.other-instance.dev",
        ] {
            let err = classify(url).unwrap_err();
            assert!(
                err.contains(crate::kat_service_config::host_of(url).unwrap()),
                "{url}: {err}"
            );
        }
    }

    #[test]
    fn the_riir_ai_family_admits_canonical_and_folded_spellings() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        for url in [
            "https://mainnet.riir.ai",
            "https://mainnet.riir.ai/",
            "https://mainnet.riir.ai/pay",
            "https://riir.ai",
            "https://mainnet.gist.rs",
            "https://ai.gist.rs",
            "https://tuna.riir.ai",
        ] {
            assert!(
                classify(url).is_ok(),
                "{url} must admit: {:?}",
                classify(url)
            );
        }
    }

    #[test]
    fn loopback_admits_in_every_spelling() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        for url in [
            "http://127.0.0.1:8787",
            "http://localhost:8787",
            "https://[::1]:8787/",
        ] {
            assert!(classify(url).is_ok(), "{url}");
        }
    }

    #[cfg(not(all(feature = "net-mainnet", not(feature = "net-devnet"))))]
    #[test]
    fn the_documented_dev_host_admits_at_multi_net_postures() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        assert!(classify("https://devnet.gist.rs").is_ok());
        // the devnet legacy alias folds through the canonical map
        assert!(classify("https://devnet.ai.gist.rs").is_ok());
    }

    #[test]
    fn the_escape_env_widens_and_never_the_default() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        std::env::set_var(
            IDENTITY_HOSTS_ALLOW_ENV,
            "staging.example.com, sealmax.online",
        );
        assert!(classify("https://staging.example.com").is_ok());
        assert!(
            classify("https://SEALMAX.online").is_ok(),
            "case-folded match"
        );
        // The escape widens; the default family was never gated off.
        assert!(classify("https://mainnet.riir.ai").is_ok());
        std::env::remove_var(IDENTITY_HOSTS_ALLOW_ENV);
        // Removed: the same host refuses again (the env is the only opener).
        assert!(classify("https://staging.example.com").is_err());
        // An empty-valued env admits nothing (no wildcard segment).
        std::env::set_var(IDENTITY_HOSTS_ALLOW_ENV, " , ");
        assert!(classify("https://staging.example.com").is_err());
        std::env::remove_var(IDENTITY_HOSTS_ALLOW_ENV);
    }

    #[test]
    fn unparseable_urls_refuse_conservatively() {
        let _guard = ESCAPE_LOCK.lock().unwrap();
        assert!(classify("https://").is_err());
    }

    /// The admitted mainnet spelling IS the pinned const (the family and
    /// the dial default can never drift apart silently).
    #[test]
    fn the_family_names_the_canonical_mainnet_host() {
        assert!(admitted_hosts().contains(&crate::kat_service_urls::MAINNET_HOST));
    }

    #[cfg(feature = "points")]
    #[test]
    fn the_points_plane_default_host_is_admitted() {
        assert_eq!(
            crate::kat_service_config::host_of(crate::points_client::DEFAULT_SERVICE_URL),
            Some(POINTS_HOST)
        );
    }

    /// The env-lock idiom (the `points_client` tests' shape): the escape
    /// test mutates process env, so EVERY test that calls `classify`
    /// serializes under this lock — a parallel test reading the env mid-set
    /// would flip its verdict on the escape list's hosts.
    static ESCAPE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
}
