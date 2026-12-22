//! Batch 459 sec fixture preflight — the 12-02 delta-sweep staged pool's
//! sec slice (Plan 443; the pool record in
//! `.distill/001_mining_queue_snapshot.md`). Sources: ashhart/TensorFold @
//! `c824037d` (the keyless destructive-route gate, Apache-2.0) + `dfbf558b`
//! (the tp-bootstrap bind-scope fix, Apache-2.0); T0 re-clone 2026-12-07 at the
//! pool pin `952b54b2`, tip drift +1144 disclosed, quotes byte-verified
//! at the pin. Original plain-Rust syntheses — the gates re-authored as
//! neutral routers/listeners, never upstream code.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b459_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `keyless-mode-destructive-route-loopback-only`):
//! - r1a DIRECT LOOPBACK allowed on a keyless server.
//! - r1b OFF-LOOPBACK refused, typed `loopback_only`, naming the action.
//! - r1c LOOPBACK-BUT-PROXY refused — the anti-relay arm (directness,
//!   not just locality; the socket's address, never a header).
//! - r1d THE KEYED POSTURE keeps its scope rules — the keyless gate
//!   never fires; a non-admin key stays insufficient (and a destructive
//!   route without the admin scope is refused the keyed way, not 403
//!   `loopback_only`).
//! - r1e THE CLIENT-API DELETE stays open at every posture (ownership-
//!   scoped — not in the destructive table).
//! - r1f THE BOUNDED DRAIN: the unread ≤ 64 KiB body is taken; a larger
//!   one CLOSES the connection.
//!
//! Arms (R5 `bind-scope-dialed-address-not-every-interface`):
//! - r5a an IP master binds the IP (never the wildcard).
//! - r5b loopback WRITTEN as loopback stays loopback.
//! - r5c a hostname on 127.0.1.1 falls back to every interface WITH the
//!   loud flag (the Debian /etc/hosts arm).
//! - r5d a hostname on a link address binds it.
//! - r5e the override env ALWAYS wins (an address, or 0.0.0.0 on
//!   purpose).
//! - r5f a bind on a non-local address is `AddressNotLocal` (typed), not
//!   `InUse`.
//! - r5g TAMPER: the silent wildcard — a fallback without the loud flag
//!   is the defect (the loudness is load-bearing).

// ================================================================ R1
//
// The keyless destructive-route gate, as a router: the destructive
// table, the allows() predicate (keyed || (loopback && no proxy)), the
// typed refusal naming the action, and the bounded drain.

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Post/Get stand for the router's non-destructive methods
enum Method {
    Delete,
    Post,
    Get,
}

struct Request<'a> {
    method: Method,
    route: &'a str,
    peer_loopback: bool,
    proxy_headers: u32, // bit set per proxy header present
    body_len: usize,
    key_scope: Option<&'static str>, // None = keyless; Some(scope) = keyed
}

fn deleting(route: &str) -> Option<&'static str> {
    match route {
        "/v1/imprint" => Some("forget this model's saved conversations"),
        "/v1/slide/graph" => Some("clear the learned facts"),
        "/v1/slide/facts" => Some("forget learned facts"),
        _ => {
            if route.starts_with("/v1/slide/fact/") {
                Some("forget a learned fact")
            } else if route == "/v1/recall" {
                Some("empty the recall record")
            } else {
                None
            }
        }
    }
}

const UNREAD_LIMIT: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum Drain {
    Taken,
    Closed,
}

fn drain_unread(body_len: usize) -> Drain {
    if body_len <= UNREAD_LIMIT {
        Drain::Taken
    } else {
        Drain::Closed
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Reply<'a> {
    Ok,
    Forbidden403LoopbackOnly(&'a str), // names what the route would have done
    Forbidden403InsufficientScope,     // the keyed server's own rule
    ConnectionClosed,
}

fn allows(keyed: bool, req: &Request<'_>) -> bool {
    // keyed: an admin-scope key; keyless: a loopback peer no proxy relayed
    if keyed {
        req.key_scope == Some("admin")
    } else {
        req.peer_loopback && req.proxy_headers == 0
    }
}

fn dispatch<'a>(req: Request<'a>) -> Reply<'a> {
    let keyed = req.key_scope.is_some();
    if req.method == Method::Delete || req.route == "/v1/slide/consolidate" {
        if let Some(what) = deleting(req.route) {
            if !allows(keyed, &req) {
                // the refusal is TYPED BY POSTURE: a keyed server's
                // insufficient scope stays the keyed refusal; the
                // keyless gate answers loopback_only
                let reply = if keyed {
                    Reply::Forbidden403InsufficientScope
                } else {
                    match drain_unread(req.body_len) {
                        Drain::Closed => return Reply::ConnectionClosed,
                        Drain::Taken => Reply::Forbidden403LoopbackOnly(what),
                    }
                };
                return reply;
            }
            return Reply::Ok;
        }
        // not in the destructive table: the client-API delete (or a
        // plain GET-shaped route) keeps its own rules at every posture
        return Reply::Ok;
    }
    Reply::Ok
}

#[test]
fn r1a_direct_loopback_is_allowed_keyless() {
    let req = Request {
        method: Method::Delete,
        route: "/v1/imprint",
        peer_loopback: true,
        proxy_headers: 0,
        body_len: 0,
        key_scope: None,
    };
    assert_eq!(dispatch(req), Reply::Ok);
}

#[test]
fn r1b_off_loopback_refused_by_name() {
    let req = Request {
        method: Method::Delete,
        route: "/v1/imprint",
        peer_loopback: false,
        proxy_headers: 0,
        body_len: 0,
        key_scope: None,
    };
    assert_eq!(
        dispatch(req),
        Reply::Forbidden403LoopbackOnly("forget this model's saved conversations")
    );
}

#[test]
fn r1c_loopback_but_proxied_is_refused_the_anti_relay_arm() {
    // the socket IS loopback, but the request RELAYED through a proxy —
    // directness, not just locality
    let req = Request {
        method: Method::Delete,
        route: "/v1/recall",
        peer_loopback: true,
        proxy_headers: 0b1, // x-forwarded-for present
        body_len: 0,
        key_scope: None,
    };
    assert_eq!(
        dispatch(req),
        Reply::Forbidden403LoopbackOnly("empty the recall record")
    );
}

#[test]
fn r1d_the_keyed_posture_keeps_its_scope_rules() {
    // an admin key passes the destructive route; a non-admin key is
    // refused the KEYED way — never 403 loopback_only
    let admin = Request {
        method: Method::Delete,
        route: "/v1/imprint",
        peer_loopback: false, // even off-loopback: the key decides
        proxy_headers: 2,
        body_len: 0,
        key_scope: Some("admin"),
    };
    assert_eq!(dispatch(admin), Reply::Ok);
    let scoped = Request {
        method: Method::Delete,
        route: "/v1/imprint",
        peer_loopback: true,
        proxy_headers: 0,
        body_len: 0,
        key_scope: Some("client"),
    };
    assert_eq!(dispatch(scoped), Reply::Forbidden403InsufficientScope);
}

#[test]
fn r1e_the_client_api_delete_stays_open_at_every_posture() {
    // ownership-scoped deletes are NOT in the destructive table
    for scope in [None, Some("client"), Some("admin")] {
        let req = Request {
            method: Method::Delete,
            route: "/v1/responses/abc123",
            peer_loopback: false,
            proxy_headers: 5,
            body_len: 0,
            key_scope: scope,
        };
        assert_eq!(dispatch(req), Reply::Ok, "client-API delete, scope {scope:?}");
    }
}

#[test]
fn r1f_the_bounded_drain_takes_64k_or_closes() {
    // the refusal drains the unread body up to the limit...
    let small = Request {
        method: Method::Delete,
        route: "/v1/imprint",
        peer_loopback: false,
        proxy_headers: 0,
        body_len: 64 * 1024,
        key_scope: None,
    };
    assert_eq!(
        dispatch(small),
        Reply::Forbidden403LoopbackOnly("forget this model's saved conversations")
    );
    // ...and a larger one CLOSES the connection (never an unbounded wait)
    let large = Request {
        method: Method::Delete,
        route: "/v1/imprint",
        peer_loopback: false,
        proxy_headers: 0,
        body_len: 64 * 1024 + 1,
        key_scope: None,
    };
    assert_eq!(dispatch(large), Reply::ConnectionClosed);
    assert_eq!(drain_unread(0), Drain::Taken);
    assert_eq!(drain_unread(UNREAD_LIMIT), Drain::Taken);
    assert_eq!(drain_unread(UNREAD_LIMIT + 1), Drain::Closed);
}

// ================================================================ R5
//
// The bind-scope decider: the dialed address is the default; the
// wildcard only as the loopback-named-host fallback and then LOUD; the
// override wins; a non-local bind is typed AddressNotLocal.

#[derive(Debug, PartialEq, Eq)]
#[allow(dead_code)] // InUse is the contrast error the law refuses to produce
enum BindError {
    InUse,
    AddressNotLocal,
}

fn resolve(host: &str) -> std::net::Ipv4Addr {
    // the modeled resolver: real IPs parse; the Debian hosts-file shape
    // (node0 -> 127.0.1.1) and link names resolve as the caller says
    match host {
        "node0" => std::net::Ipv4Addr::new(127, 0, 1, 1),
        "node0.lan" => std::net::Ipv4Addr::new(10, 0, 0, 7),
        _ => host.parse().unwrap_or(std::net::Ipv4Addr::new(127, 0, 1, 1)),
    }
}

fn written_as_loopback(master: &str) -> bool {
    master == "localhost" || master.starts_with("127.")
}

#[derive(Debug, PartialEq, Eq)]
struct Listen {
    host: String,
    fallback: bool, // every interface, LOUD: master resolved to loopback
}

fn pick(master: &str, override_env: Option<&str>) -> Listen {
    if let Some(explicit) = override_env {
        return Listen {
            host: explicit.to_string(),
            fallback: false,
        };
    }
    let looped = resolve(master).is_loopback();
    let written = written_as_loopback(master);
    if looped && !written {
        Listen {
            host: "0.0.0.0".to_string(),
            fallback: true,
        }
    } else {
        Listen {
            host: master.to_string(),
            fallback: false,
        }
    }
}

fn machine_has(addr: &std::net::Ipv4Addr) -> bool {
    // the modeled interface table: loopback + one link address
    addr.is_loopback() || *addr == std::net::Ipv4Addr::new(10, 0, 0, 7)
}

fn bind(master: &str, port: u16, override_env: Option<&str>) -> Result<(Listen, u16), BindError> {
    let at = pick(master, override_env);
    if at.host != "0.0.0.0" {
        // a NAME binds its RESOLVED address (the pick record carries the
        // spelling; the socket takes the resolved IP) — so the interface
        // check reads the resolution, not the spelling
        let parsed: std::net::Ipv4Addr = resolve(&at.host);
        if !machine_has(&parsed) {
            // a bind on an address this machine lacks: AddressNotLocal,
            // never InUse (typed)
            return Err(BindError::AddressNotLocal);
        }
    }
    Ok((at, port))
}

#[test]
fn r5a_an_ip_master_binds_the_ip_not_the_wildcard() {
    let (at, port) = bind("10.0.0.7", 8900, None).unwrap();
    assert_eq!(at.host, "10.0.0.7");
    assert!(!at.fallback);
    assert_eq!(port, 8900);
}

#[test]
fn r5b_loopback_written_as_loopback_stays_loopback() {
    for master in ["localhost", "127.0.0.1"] {
        let (at, _) = bind(master, 8900, None).unwrap();
        assert_eq!(at.host, master);
        assert!(!at.fallback, "{master} is loopback as written");
    }
}

#[test]
fn r5c_hostname_on_127_0_1_1_falls_back_wild_and_loud() {
    // the Debian hosts-file shape: node0 resolves to 127.0.1.1 but is
    // not WRITTEN as loopback — every interface, with the loud flag
    let (at, _) = bind("node0", 8900, None).unwrap();
    assert_eq!(at.host, "0.0.0.0");
    assert!(at.fallback, "the fallback is LOUD — the flag is the warning");
}

#[test]
fn r5d_hostname_on_a_link_address_binds_it() {
    let (at, _) = bind("node0.lan", 8900, None).unwrap();
    assert_eq!(at.host, "node0.lan");
    assert!(!at.fallback);
}

#[test]
fn r5e_the_override_env_always_wins() {
    // an explicit address...
    let (at, _) = bind("node0", 8900, Some("10.0.0.7")).unwrap();
    assert_eq!(at.host, "10.0.0.7");
    assert!(!at.fallback);
    // ...or 0.0.0.0 deliberately, for every interface
    let (at, _) = bind("node0.lan", 8900, Some("0.0.0.0")).unwrap();
    assert_eq!(at.host, "0.0.0.0");
    assert!(!at.fallback, "deliberate, not a fallback");
}

#[test]
fn r5f_a_non_local_bind_is_address_not_local_typed() {
    // a config naming an address the machine lacks: typed, not InUse
    assert_eq!(bind("192.0.2.9", 8900, None), Err(BindError::AddressNotLocal));
    // the machine's own addresses bind fine
    assert!(bind("10.0.0.7", 8900, None).is_ok());
}

#[test]
fn r5g_tamper_the_silent_wildcard_is_the_defect() {
    // THE TAMPER: a decider that falls back to the wildcard WITHOUT the
    // loud flag — the operator never learns the surface widened
    #[derive(Debug, PartialEq, Eq)]
    struct SilentListen {
        host: String,
    }
    let silent_pick = |master: &str| -> SilentListen {
        if resolve(master).is_loopback() && !written_as_loopback(master) {
            SilentListen {
                host: "0.0.0.0".to_string(),
            }
        } else {
            SilentListen {
                host: master.to_string(),
            }
        }
    };
    let honest = pick("node0", None);
    let silent = silent_pick("node0");
    // same host spelling, MISSING the fallback flag — the tamper
    assert_eq!(silent.host, honest.host);
    assert!(honest.fallback, "the honest record says LOUD");
    // the tampered record cannot carry the warning (no flag at all)
    let SilentListen { host } = silent;
    assert_eq!(host, "0.0.0.0");
    // and the honest decider's flag is what the operator-facing log reads
    assert!(honest.fallback == true, "fallback => the warn fires");
}
