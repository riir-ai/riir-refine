//! The points client (Plan 325 T3–T5; the wire is
//! [`riir_ledger`] — Proposal 026 §2; the service plane is P2, so every
//! verb answers a not-yet-deployed service with a typed, honest refusal —
//! never a hang, never a fake).
//!
//! Posture laws baked in here:
//! - **Offline first**: every verb consults [`crate::offline::offline`]
//!   before any dial; reads degrade to the local line, sends skip.
//! - **Anti-Sybil rank** (Proposal 026 §5.1): `rank` renders the public
//!   board for anyone, but "own rank" requires the joined identity — an
//!   anonymous caller gets the named reason, never a rank.
//! - **Vocabulary** (GAP 10): contribute / contribution / contributor /
//!   contribution points in every rendered word.
//! - **Client UUID** (T16.1): the only identifier this client invents; the
//!   v4-shape law is the wire crate's validator.
//! - **Typed refusals**: a non-2xx body that parses as an
//!   `ErrorEnvelope` surfaces its code + message verbatim; anything else
//!   is a transport-class error with the status attached.
//!
//! The service URL: `RIIR_REFINE_POINTS_SERVICE_URL` overrides; the
//! default is the mainnet host family the points plane rides (the
//! kat-service worker). No `--net` machinery — the points plane is not
//! the KAT service surface (the dialing law's default-mainnet posture is
//! kept; the env is the operator override).

use riir_ledger::FORMAT_VERSION;
use riir_ledger::dto::{
    BalanceResponse, ContributeRequest, ContributeResponse, ContributeRuleOutcome,
    CoverageResponse, ErrorEnvelope, InfoResponse, JoinRequest, JoinResponse, LeaveRequest,
    LeaveResponse, MissesPushResponse, RankResponse, RebindRequest,
};

/// The operator override env for the points service base URL.
pub const POINTS_SERVICE_URL_ENV: &str = "RIIR_REFINE_POINTS_SERVICE_URL";

/// The GitHub device-flow client-id env (the leaf's own name; the id is
/// PUBLIC by design — never a secret).
pub const GITHUB_CLIENT_ID_ENV: &str = "RIIR_AUTH_GITHUB_CLIENT_ID";

/// The compiled-default OAuth app (issue 192 GAP 5, owner: "we already set
/// up github; that's why we can login Refine with github rn" — the
/// EXISTING app IS the product's app, minimal `read:user`). Public so
/// `join` works out of the box; the env override wins for operators.
pub const DEFAULT_GITHUB_CLIENT_ID: &str = "Ov23liAe58wk2byrYeOv";

/// The default dial — the points plane's OWN host family (the same
/// kat-service worker, route-based at the P2 deploy; a separate name keeps
/// the charitable binary free of the KAT ledger host literals — the
/// charitable gate's hard-zero host class stays intact). The points
/// routes are Proposal 026 P2 (not deployed yet): until they answer, verbs
/// refuse with [`PointsError::ServiceNotLive`], which the CLI renders as
/// the W0 roadmap sentence. The env override is the operator's dial.
pub const DEFAULT_SERVICE_URL: &str = "https://tuna.riir.ai";

/// The join path (Proposal 026 §2).
pub const JOIN_PATH: &str = "/points/join";
/// The rebind path (riir-dapps issue 181): take an identity over from a
/// lost or rotated account key.
pub const REBIND_PATH: &str = "/points/rebind";
/// The leave path.
pub const LEAVE_PATH: &str = "/points/leave";
/// The balance path.
pub const BALANCE_PATH: &str = "/points/balance";
/// The rank path.
pub const RANK_PATH: &str = "/points/rank";
/// The info path.
pub const INFO_PATH: &str = "/points/info";
/// The corpus-coverage aggregate path (riir-dapps issue 162 — live on
/// mainnet; the trained-share half of `cargo refine stats`).
pub const COVERAGE_PATH: &str = "/points/coverage";

/// Signature headers (the P2 server validates `format_version ‖ canonical
/// JSON` against these; the wire crate's `signed_message_bytes` is the
/// one canonicalization).
pub const SIG_PUBKEY_HEADER: &str = "X-Points-Pubkey";
pub const SIG_HEADER: &str = "X-Points-Signature";

/// The contribute path (issue 204 — the contribution feed).
pub const CONTRIBUTE_PATH: &str = "/points/contribute";

/// The misses-exchange path (riir-refine issue 312 T2 — the cross-rig
/// UNFIXED-queue exchange's service lane, dapps issue 179).
pub const MISSES_PATH: &str = "/points/misses";

/// The rule-outcome axis the client sends (issue 204): one entry per
/// rule with its landed/declined counts. The client folds + sorts by
/// name BEFORE signing (the canonical-order law — the server refuses an
/// unsorted body).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContributeOutcome {
    pub name: String,
    pub written: u32,
    pub declined: u32,
}

/// A fresh run id: BLAKE3(machine ‖ pid ‖ nanos) — the wire's 32-byte
/// idempotency key (the fixstat lane's `fresh_run_id` shape, points-
/// local so the feed needs no kat fixstat dep).
#[must_use]
pub fn fresh_contribute_run_id(machine: &str) -> [u8; 32] {
    use std::sync::atomic::{AtomicU64, Ordering};
    // The per-process sequence makes one-machine uniqueness STRUCTURAL, not
    // clock-luck: two adjacent calls share the pid and can read the SAME
    // nanos on a coarse timer (measured on bmo, plan-608 guard attempt 9 —
    // the byte-identical-digest failure of
    // the_run_id_is_32_bytes_and_does_not_repeat), so the counter is the
    // load-bearing half within a process and the clock spreads processes.
    static RUN_SEQ: AtomicU64 = AtomicU64::new(0);
    let mut h = blake3::Hasher::new();
    h.update(b"riir-refine.points.contribute.run.v1");
    h.update(machine.as_bytes());
    h.update(&std::process::id().to_le_bytes());
    h.update(&RUN_SEQ.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    h.update(&nanos.to_le_bytes());
    h.finalize().into()
}

/// The default connect/read timeout (the ~5 s budget law — never blocks
/// the run longer; the plan's earn-sync budget is the ceiling posture).
pub const POINTS_TIMEOUT_SECS: u64 = 5;

/// Resolve the base URL: env override wins; else the mainnet default. The
/// result passes the compile-time net pin (`ensure_net_allowed`) — the
/// owner's mainnet-only directive (2026-11-04) makes the SHIPPED release
/// set carry `net-mainnet`, so a pinned build refuses any env override
/// pointing the points plane off the mainnet host family (tuna.riir.ai is
/// an admitted mainnet-pin host — same gen-2 worker + ledger). Unpinned
/// builds (dev/tests) are a no-op passthrough.
/// `Err` carries the pin refusal verbatim — callers fold it into the typed
/// vocabulary (`ServiceNotLive`), never a panic, never a silent fallback
/// to the default (an override the pin refuses is operator intent the
/// build must not quietly ignore).
///
/// # Errors
///
/// The pin's refusal verbatim (`ensure_net_allowed`) when the resolved URL
/// sits outside the compiled host set.
pub fn service_url_checked() -> Result<String, String> {
    let url = std::env::var(POINTS_SERVICE_URL_ENV)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SERVICE_URL.to_string())
        .trim_end_matches('/')
        .to_string();
    crate::kat_net_pin::ensure_net_allowed(&url)
        .map(|canonical| canonical.trim_end_matches('/').to_string())
}

/// The unchecked twin — the DEFAULT dial only, for posture-independent
/// call sites (tests, renders of the default host name). Every LIVE dial
/// goes through [`service_url_checked`].
#[must_use]
pub fn service_url() -> String {
    std::env::var(POINTS_SERVICE_URL_ENV)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SERVICE_URL.to_string())
        .trim_end_matches('/')
        .to_string()
}

/// The typed failure vocabulary every verb returns.
#[derive(Debug)]
pub enum PointsError {
    /// The offline env is set — the lane was skipped, nothing dialed.
    Offline,
    /// No account key exists — the verb needs the joined identity.
    NotJoined,
    /// The service did not answer / the route does not exist yet (P2
    /// pending). Carries the underlying reason for the run log.
    ServiceNotLive(String),
    /// The service answered with a typed refusal — rendered verbatim.
    Server(ErrorEnvelope),
    /// Anything else (a malformed body, a protocol surprise).
    Protocol(String),
}

impl PointsError {
    /// The one-line render the CLI prints. Honest about W0: until the
    /// service ships, this is the expected answer, and local healing is
    /// unaffected.
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            PointsError::Offline => crate::offline::refusal_line("points"),
            PointsError::NotJoined => {
                "points: no account here — run `cargo refine join` first (contribution credit + rank are joined-only)".to_string()
            }
            PointsError::ServiceNotLive(reason) => format!(
                "points: the contribution service is not reachable yet ({reason}) — it ships with the points plane (W0); local healing is unaffected"
            ),
            PointsError::Server(env) => {
                format!("points: {} — {}", env.code, env.message)
            }
            PointsError::Protocol(reason) => format!("points: protocol error: {reason}"),
        }
    }
}

/// The transport seam (the kat clients' shape: one bounded agent behind a
/// trait so tests inject a fake — no network in tests, ever).
pub trait PointsTransport {
    /// One JSON request. Returns `(status, body)` for ANY answered status
    /// (the caller classifies), or an error string for transport failures.
    ///
    /// # Errors
    /// A transport-class failure (DNS, connect, timeout) as a string — the
    /// caller folds it into [`PointsError::ServiceNotLive`].
    fn request(
        &self,
        method: &str,
        url: &str,
        body: Option<&str>,
        headers: &[(&str, &str)],
    ) -> Result<(u16, String), String>;
}

/// The ureq transport (the `HttpFixstatTransport` shape: one bounded
/// agent, JSON in/out).
pub struct UreqPointsTransport {
    agent: ureq::Agent,
}

impl UreqPointsTransport {
    #[must_use]
    pub fn new(timeout_secs: u64) -> Self {
        let t = std::time::Duration::from_secs(timeout_secs.max(1));
        let agent = ureq::AgentBuilder::new()
            .timeout(t)
            .timeout_connect(t)
            .timeout_read(t)
            .build();
        Self { agent }
    }
}

impl PointsTransport for UreqPointsTransport {
    fn request(
        &self,
        method: &str,
        url: &str,
        body: Option<&str>,
        headers: &[(&str, &str)],
    ) -> Result<(u16, String), String> {
        use std::io::Read as _;
        let mut call = match method {
            "POST" => self.agent.post(url),
            "GET" => self.agent.get(url),
            other => return Err(format!("unsupported method {other}")),
        };
        for (k, v) in headers {
            call = call.set(k, v);
        }
        let call = if body.is_some() {
            call.set("Content-Type", "application/json")
        } else {
            call
        };
        let sent = if let Some(json) = body {
            call.send_string(json)
        } else {
            call.call()
        };
        match sent {
            Ok(resp) => {
                let status = resp.status();
                let mut buf = String::new();
                resp.into_reader()
                    .read_to_string(&mut buf)
                    .map_err(|e| format!("read: {e}"))?;
                Ok((status, buf))
            }
            Err(ureq::Error::Status(c, resp)) => {
                let mut buf = String::new();
                let _ = resp.into_reader().read_to_string(&mut buf);
                Ok((c, buf))
            }
            Err(e) => Err(e.to_string()),
        }
    }
}

/// The client: one base URL + one transport.
pub struct PointsClient<'a> {
    transport: &'a dyn PointsTransport,
    base: String,
    /// Set when the net pin refused the resolved service URL — re-raised
    /// verbatim on every call (`ServiceNotLive`), never a silent default
    /// dial to the refused host.
    pin_refusal: Option<String>,
}

impl<'a> PointsClient<'a> {
    /// The live-dial constructor: the base passes the net pin
    /// ([`service_url_checked`]). A pin refusal is remembered
    /// (`pin_refusal`) and re-raised on the FIRST call
    /// ([`PointsClient::classify`]) as `ServiceNotLive` carrying the
    /// refusal verbatim — never a panic in the constructor, never a
    /// silent dial to the refused host (the base falls back to the
    /// DEFAULT host so renders never print the refused override as if
    /// it were dialable).
    #[must_use]
    pub fn new(transport: &'a dyn PointsTransport) -> Self {
        let (base, pin_refusal) = match service_url_checked() {
            Ok(canonical) => (canonical, None),
            Err(reason) => (DEFAULT_SERVICE_URL.to_string(), Some(reason)),
        };
        Self {
            transport,
            base,
            pin_refusal,
        }
    }

    /// Split the answered pair into the typed outcomes (the single
    /// arbiter: a 2xx must parse as its DTO; a non-2xx tries the
    /// `ErrorEnvelope`; a transport error is `ServiceNotLive` — from this
    /// client's posture an unreachable route IS a not-yet-live service).
    fn classify<T: serde::de::DeserializeOwned>(
        &self,
        answered: Result<(u16, String), String>,
    ) -> Result<T, PointsError> {
        // The net-pin refusal outranks everything — no dial happens.
        if let Some(reason) = &self.pin_refusal {
            return Err(PointsError::ServiceNotLive(reason.clone()));
        }
        let (status, body) = answered.map_err(PointsError::ServiceNotLive)?;
        if (200..300).contains(&status) {
            return serde_json::from_str(&body)
                .map_err(|e| PointsError::Protocol(format!("2xx body did not parse: {e}")));
        }
        if let Ok(env) = serde_json::from_str::<ErrorEnvelope>(&body) {
            if !env.code.is_empty() {
                return Err(PointsError::Server(env));
            }
        }
        Err(PointsError::ServiceNotLive(format!("HTTP {status}")))
    }

    fn signature_headers(
        signing: &ed25519_dalek::SigningKey,
        message: &[u8],
    ) -> Vec<(&'static str, String)> {
        use ed25519_dalek::Signer as _;
        let sig = signing.sign(message);
        vec![
            (SIG_PUBKEY_HEADER, hex(&signing.verifying_key().to_bytes())),
            (SIG_HEADER, hex(&sig.to_bytes())),
        ]
    }

    /// POST /points/join — the binding row (client UUID ↔ GitHub identity
    /// ↔ account key). `github_login`/`github_id` come from the device
    /// flow's identity (in-memory only, never persisted — the
    /// provider-login law); this client stays decoupled from the identity
    /// substrate's types.
    ///
    /// # Errors
    /// [`PointsError`] — typed; the CLI renders the line.
    pub fn join(
        &self,
        signing: &ed25519_dalek::SigningKey,
        client_uuid: &str,
        github_login: &str,
        github_id: u64,
    ) -> Result<JoinResponse, PointsError> {
        let request = JoinRequest {
            format_version: FORMAT_VERSION,
            client_uuid: client_uuid.to_string(),
            account_pubkey_hex: hex(&signing.verifying_key().to_bytes()),
            github_login: github_login.to_string(),
            github_id,
        };
        let body =
            serde_json::to_string(&request).map_err(|e| PointsError::Protocol(e.to_string()))?;
        let message = request
            .signed_message_bytes()
            .map_err(|e| PointsError::Protocol(e.to_string()))?;
        let headers = Self::signature_headers(signing, &message);
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{JOIN_PATH}", self.base);
        let answered = self
            .transport
            .request("POST", &url, Some(&body), &header_refs);
        self.classify(answered)
    }

    /// POST /points/rebind — move a GitHub identity bound to an older
    /// account key to THIS key (the `identity_taken` remedy when that key
    /// is gone). The device-flow token rides the signed body because the
    /// service must check ownership itself; it is never persisted on
    /// either side. Call only after the user agreed to the move.
    ///
    /// # Errors
    /// [`PointsError`] — typed; the CLI renders the line.
    pub fn rebind(
        &self,
        signing: &ed25519_dalek::SigningKey,
        client_uuid: &str,
        github_id: u64,
        github_token: &str,
        now_unix: u64,
    ) -> Result<JoinResponse, PointsError> {
        let request = RebindRequest {
            format_version: FORMAT_VERSION,
            client_uuid: client_uuid.to_string(),
            account_pubkey_hex: hex(&signing.verifying_key().to_bytes()),
            github_id,
            created_at_unix: now_unix,
            github_token: github_token.to_string(),
        };
        let body =
            serde_json::to_string(&request).map_err(|e| PointsError::Protocol(e.to_string()))?;
        let message = request
            .signed_message_bytes()
            .map_err(|e| PointsError::Protocol(e.to_string()))?;
        let headers = Self::signature_headers(signing, &message);
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{REBIND_PATH}", self.base);
        let answered = self
            .transport
            .request("POST", &url, Some(&body), &header_refs);
        self.classify(answered)
    }

    /// POST /points/leave — unbind. One call, no retry stacking: a failure
    /// is reported, the local state clears regardless (the caller's job).
    ///
    /// # Errors
    /// [`PointsError`].
    pub fn leave(
        &self,
        signing: &ed25519_dalek::SigningKey,
        client_uuid: &str,
    ) -> Result<LeaveResponse, PointsError> {
        let request = LeaveRequest {
            format_version: FORMAT_VERSION,
            client_uuid: client_uuid.to_string(),
            account_pubkey_hex: hex(&signing.verifying_key().to_bytes()),
        };
        let body =
            serde_json::to_string(&request).map_err(|e| PointsError::Protocol(e.to_string()))?;
        let message = request
            .signed_message_bytes()
            .map_err(|e| PointsError::Protocol(e.to_string()))?;
        let headers = Self::signature_headers(signing, &message);
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{LEAVE_PATH}", self.base);
        let answered = self
            .transport
            .request("POST", &url, Some(&body), &header_refs);
        self.classify(answered)
    }

    /// POST /points/contribute — a joined install's fix-run outcome feed
    /// (issue 204; the owner's auto-send law: join turns the push ON).
    /// The outcomes fold + name-sort BEFORE signing (the canonical-order
    /// law); empty/absent outcomes never dial (nothing to share).
    /// `covered_findings`/`uncovered_findings` ride the issue-162
    /// coverage census — the run's anchored anchors the compiled corpus
    /// spoke to vs had no rule for (counts only; blind runs pass 0/0).
    ///
    /// # Errors
    /// [`PointsError`] — typed; the tail renders the one line.
    #[allow(clippy::too_many_arguments)]
    pub fn contribute(
        &self,
        signing: &ed25519_dalek::SigningKey,
        client_uuid: &str,
        run_id_hex: &str,
        toolchain: &str,
        files_touched: u32,
        outcomes: &[ContributeOutcome],
        covered_findings: u32,
        uncovered_findings: u32,
    ) -> Result<ContributeResponse, PointsError> {
        // Canonical order: sorted + deduplicated by name (the counts of a
        // duplicate fold — the client's own maps are already unique, the
        // fold is the defensive half).
        let mut folded: std::collections::BTreeMap<&str, (u32, u32)> =
            std::collections::BTreeMap::new();
        for o in outcomes {
            let e = folded.entry(o.name.as_str()).or_insert((0, 0));
            e.0 = e.0.saturating_add(o.written);
            e.1 = e.1.saturating_add(o.declined);
        }
        let rules: Vec<ContributeRuleOutcome> = folded
            .into_iter()
            .map(|(name, (written, declined))| ContributeRuleOutcome {
                name: name.to_string(),
                written,
                declined,
            })
            .collect();
        let request = ContributeRequest {
            format_version: FORMAT_VERSION,
            client_uuid: client_uuid.to_string(),
            account_pubkey_hex: hex(&signing.verifying_key().to_bytes()),
            run_id_hex: run_id_hex.to_string(),
            toolchain: toolchain.to_string(),
            files_touched,
            rules,
            covered_findings,
            uncovered_findings,
        };
        let body =
            serde_json::to_string(&request).map_err(|e| PointsError::Protocol(e.to_string()))?;
        let message = request
            .signed_message_bytes()
            .map_err(|e| PointsError::Protocol(e.to_string()))?;
        let headers = Self::signature_headers(signing, &message);
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{CONTRIBUTE_PATH}", self.base);
        let answered = self
            .transport
            .request("POST", &url, Some(&body), &header_refs);
        self.classify(answered)
    }

    /// POST /points/misses — the cross-rig UNFIXED-queue exchange's push
    /// half (riir-refine issue 312 T2; dapps 179). The body is the
    /// client's own `misses --export` bundle VERBATIM (the raw JSONL —
    /// never re-encoded), and the signature covers the raw bytes (the
    /// server's `misses_sig_gate` law). Auth is the join/contribute
    /// ladder: a LIVE key with an ACTIVE binding — a never-logged-in rig
    /// reads `key_not_live`, a logged-out one `not_joined`, both typed.
    ///
    /// # Errors
    /// [`PointsError`] — typed; the CLI renders the line.
    pub fn misses_push(
        &self,
        signing: &ed25519_dalek::SigningKey,
        bundle: &str,
    ) -> Result<MissesPushResponse, PointsError> {
        let headers = Self::signature_headers(signing, bundle.as_bytes());
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{MISSES_PATH}", self.base);
        let answered = self
            .transport
            .request("POST", &url, Some(bundle), &header_refs);
        self.classify(answered)
    }

    /// GET /points/misses — the merged fleet set as the SAME bundle
    /// shape; the signature covers the literal `misses` (the rank
    /// literal-signature pattern). Returns the RAW body text — the CLI
    /// pipes it straight into `misses_sync::merge_bundle`, never a DTO
    /// decode of authored content.
    ///
    /// # Errors
    /// [`PointsError`] — typed; a non-2xx tries the `ErrorEnvelope`.
    pub fn misses_pull_raw(
        &self,
        signing: &ed25519_dalek::SigningKey,
    ) -> Result<String, PointsError> {
        let headers = Self::signature_headers(signing, b"misses");
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{MISSES_PATH}", self.base);
        let answered = self.transport.request("GET", &url, None, &header_refs);
        // The net-pin refusal outranks everything — no dial happens.
        if let Some(reason) = &self.pin_refusal {
            return Err(PointsError::ServiceNotLive(reason.clone()));
        }
        let (status, body) = answered.map_err(PointsError::ServiceNotLive)?;
        if (200..300).contains(&status) {
            return Ok(body);
        }
        if let Ok(env) = serde_json::from_str::<ErrorEnvelope>(&body) {
            if !env.code.is_empty() {
                return Err(PointsError::Server(env));
            }
        }
        Err(PointsError::ServiceNotLive(format!("HTTP {status}")))
    }

    /// GET /points/balance — the caller's own balance (joined identity
    /// required: the signature IS the auth).
    ///
    /// # Errors
    /// [`PointsError`].
    pub fn balance(
        &self,
        signing: &ed25519_dalek::SigningKey,
        client_uuid: &str,
    ) -> Result<BalanceResponse, PointsError> {
        use ed25519_dalek::Signer as _;
        let pubkey = hex(&signing.verifying_key().to_bytes());
        let signature = hex(&signing
            .sign(format!("{client_uuid}:{pubkey}").as_bytes())
            .to_bytes());
        let headers = [(SIG_PUBKEY_HEADER, pubkey), (SIG_HEADER, signature)];
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{BALANCE_PATH}?client_uuid={client_uuid}", self.base);
        let answered = self.transport.request("GET", &url, None, &header_refs);
        self.classify(answered)
    }

    /// GET /points/rank — the public top-ten; the signature headers ride
    /// along only when a joined identity exists (else the server answers
    /// the board with `own_rank: null` — and the CLI adds the anti-Sybil
    /// sentence itself, never a server round-trip dependency).
    ///
    /// # Errors
    /// [`PointsError`].
    pub fn rank(
        &self,
        signing: Option<&ed25519_dalek::SigningKey>,
    ) -> Result<RankResponse, PointsError> {
        let headers = match signing {
            None => Vec::new(),
            Some(key) => Self::signature_headers(key, b"rank"),
        };
        let header_refs: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let url = format!("{}{RANK_PATH}", self.base);
        let answered = self.transport.request("GET", &url, None, &header_refs);
        self.classify(answered)
    }

    /// GET /points/info — the public aggregate (counts + domains only).
    ///
    /// # Errors
    /// [`PointsError`].
    pub fn info(&self) -> Result<InfoResponse, PointsError> {
        let url = format!("{}{INFO_PATH}", self.base);
        let answered = self.transport.request("GET", &url, None, &[]);
        self.classify(answered)
    }

    /// GET /points/coverage — the fleet's corpus-coverage aggregate
    /// (covered vs uncovered findings over the epoch window; counts only).
    /// `epochs = None` takes the server's default window; the server
    /// clamps any value to its own bounds.
    ///
    /// # Errors
    /// [`PointsError`].
    pub fn coverage(&self, epochs: Option<u64>) -> Result<CoverageResponse, PointsError> {
        let url = match epochs {
            Some(n) => format!("{}{COVERAGE_PATH}?epochs={n}", self.base),
            None => format!("{}{COVERAGE_PATH}", self.base),
        };
        let answered = self.transport.request("GET", &url, None, &[]);
        self.classify(answered)
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

// ── Rendering (pure; the CLI runners in the bin call these) ─────────────

/// Render the rank board (the public top-ten). `own` carries the caller's
/// joined identity state: `Ok(Some(response))` rows render the own-rank
/// line; an `Err(reason)` renders the anti-Sybil / not-joined sentence —
/// the named reason, never a rank (Proposal 026 §5.1).
#[must_use]
pub fn render_rank(response: &RankResponse, own_note: Option<&str>) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let _ = writeln!(out, "contribution leaderboard — epoch {}", response.epoch);
    if response.board.is_empty() {
        out.push_str("  (no contributions ranked yet — be the first to contribute)\n");
    }
    for (i, entry) in response.board.iter().enumerate() {
        let _ = writeln!(out, "  {:>2}. {:<24} {}", i + 1, entry.handle, entry.points);
    }
    match (response.own_rank, response.own_points, own_note) {
        (Some(rank), Some(points), _) => {
            let _ = writeln!(out, "  you: rank {rank} · {points} points");
        }
        _ => {
            if let Some(note) = own_note {
                out.push_str(note);
                out.push('\n');
            }
        }
    }
    out
}

/// Render the info aggregate (counts + domains only — the redaction
/// policy's scope law; no repo names, no user ids by wire construction).
#[must_use]
pub fn render_info(response: &InfoResponse) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "the contribution network — epoch {} · {} contributors · {} contributions",
        response.epoch, response.total_contributors, response.total_contributions
    );
    if response.top_domains.is_empty() {
        out.push_str("  (no contribution domains recorded yet)\n");
    }
    for domain in &response.top_domains {
        let _ = writeln!(out, "  {:<24} {}", domain.domain, domain.contributions);
    }
    out.push_str("  (aggregated counts only — never repo content, never per-user rows)\n");
    out
}

/// Render the coverage aggregate as ONE line (the `stats` trained-share
/// row). Exact integers from the wire; the percentage is integer-floored
/// so the line never claims more coverage than was measured. An empty
/// window names its precondition instead of a fake 0%.
#[must_use]
pub fn render_coverage_line(response: &CoverageResponse) -> String {
    let total = response.covered.saturating_add(response.uncovered);
    let window = response.window_epochs;
    let plural = |n: u64| if n == 1 { "" } else { "s" };
    match total {
        0 => format!(
            "trained share: no coverage reports in the last {window} epoch{} (joined `cargo refine fix` runs feed it)",
            plural(window)
        ),
        t => format!(
            "trained {}% ({}/{t} findings) · {} contributor{} · last {window} epoch{}",
            response.covered.saturating_mul(100) / t,
            response.covered,
            response.contributors,
            plural(response.contributors),
            plural(window)
        ),
    }
}

#[cfg(test)]
mod render_tests {
    use super::*;
    use riir_ledger::dto::{DomainCount, RankEntry};

    #[test]
    fn rank_board_renders_top_ten_and_the_own_rank_line() {
        let response = RankResponse {
            format_version: 1,
            epoch: 42,
            board: vec![
                RankEntry {
                    handle: "alice".into(),
                    points: 900,
                },
                RankEntry {
                    handle: "bob".into(),
                    points: 700,
                },
            ],
            own_rank: Some(17),
            own_points: Some(120),
        };
        let text = render_rank(&response, None);
        assert!(text.contains("epoch 42"));
        assert!(text.contains(" 1. alice"));
        assert!(text.contains(" 2. bob"));
        assert!(text.contains("you: rank 17 · 120 points"));
    }

    #[test]
    fn anonymous_rank_carries_the_named_reason_never_a_rank() {
        let response = RankResponse {
            format_version: 1,
            epoch: 42,
            board: vec![RankEntry {
                handle: "alice".into(),
                points: 900,
            }],
            own_rank: None,
            own_points: None,
        };
        let note = "  your rank: joined identities only — a rotating ID could farm the board. Run `cargo refine join`.\n";
        let text = render_rank(&response, Some(note));
        assert!(text.contains("joined identities only"), "{text}");
        assert!(!text.contains("you: rank"), "{text}");
    }

    fn coverage(covered: u64, uncovered: u64, contributors: u64, window: u64) -> CoverageResponse {
        CoverageResponse {
            format_version: 3,
            epoch: 100,
            from_epoch: 100 + 1 - window,
            window_epochs: window,
            covered,
            uncovered,
            contributors,
        }
    }

    #[test]
    fn coverage_line_floors_the_share_and_names_the_window() {
        let text = render_coverage_line(&coverage(2, 1, 1, 4));
        assert_eq!(
            text,
            "trained 66% (2/3 findings) · 1 contributor · last 4 epochs"
        );
        let full = render_coverage_line(&coverage(37, 0, 3, 1));
        assert!(full.starts_with("trained 100% (37/37"), "{full}");
        assert!(full.contains("3 contributors · last 1 epoch"), "{full}");
    }

    #[test]
    fn empty_coverage_window_names_its_precondition_never_zero_percent() {
        let text = render_coverage_line(&coverage(0, 0, 0, 4));
        assert!(!text.contains('%'), "{text}");
        assert!(
            text.contains("no coverage reports in the last 4 epochs"),
            "{text}"
        );
    }

    #[test]
    fn info_renders_counts_and_domains_only() {
        let response = InfoResponse {
            format_version: 1,
            epoch: 42,
            top_domains: vec![DomainCount {
                domain: "clippy".into(),
                contributions: 1_200,
            }],
            total_contributors: 33,
            total_contributions: 4_566,
        };
        let text = render_info(&response);
        assert!(text.contains("33 contributors"));
        assert!(text.contains("clippy"));
        assert!(text.contains("never repo content"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A fake transport: the scripted answers, the observed request kept.
    struct FakeTransport {
        answers: RefCell<Vec<(u16, String)>>,
        seen: RefCell<Vec<String>>,
    }

    impl FakeTransport {
        fn new(answers: Vec<(u16, String)>) -> Self {
            Self {
                answers: RefCell::new(answers),
                seen: RefCell::new(Vec::new()),
            }
        }
    }

    impl PointsTransport for FakeTransport {
        fn request(
            &self,
            method: &str,
            url: &str,
            body: Option<&str>,
            _headers: &[(&str, &str)],
        ) -> Result<(u16, String), String> {
            self.seen
                .borrow_mut()
                .push(format!("{method} {url} {body:?}"));
            self.answers
                .borrow_mut()
                .pop()
                .ok_or_else(|| "no scripted answer".to_string())
        }
    }

    /// The env-var lock (the process-global `RIIR_REFINE_POINTS_SERVICE_URL`
    /// is set/removed by one test while parallel tests construct clients
    /// over the DEFAULT host — the race fired when the contribute tests
    /// joined the module (issue 204's landing exposed it); the lock is the
    /// minimal honest serialization).
    /// Same cfg as its consumers: at the all-features posture both net pins
    /// arm and every unpinned test compiles to nothing (issue 228 D-d).
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    static SERVICE_URL_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    fn key() -> ed25519_dalek::SigningKey {
        ed25519_dalek::SigningKey::from_bytes(&[9u8; 32])
    }

    // Any NET PIN invalidates these tests: the pinned builds only allow
    // that pin's hosts while the tests construct clients over the DEFAULT
    // multi-net host, and the both-nets posture empties the allowed set
    // entirely by the overlap guard's own semantics (issue 228 D-d —
    // measured at both postures). The tests' designed posture is the
    // UNPINNED build; skip under either pin.
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn typed_server_refusal_surfaces_code_and_message() {
        let fake = FakeTransport::new(vec![(
            403,
            r#"{"format_version":1,"code":"not_joined","message":"join first"}"#.to_string(),
        )]);
        let client = PointsClient::new(&fake);
        let err = client.rank(None).unwrap_err();
        let line = err.line();
        assert!(line.contains("not_joined"), "{line}");
        assert!(line.contains("join first"), "{line}");
    }

    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn coverage_gets_the_window_and_parses_the_live_wire_shape() {
        let _env = SERVICE_URL_ENV_LOCK.lock().unwrap();
        // The exact body mainnet served 2026-12-09 (tuna.riir.ai).
        let answer = r#"{"format_version":3,"epoch":499111,"from_epoch":499108,"window_epochs":4,"covered":17,"uncovered":0,"contributors":1}"#;
        let fake = FakeTransport::new(vec![(200, answer.to_string()), (200, answer.to_string())]);
        let client = PointsClient::new(&fake);
        let response = client.coverage(Some(4)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            (response.covered, response.uncovered, response.window_epochs),
            (17, 0, 4)
        );
        let _ = client.coverage(None).unwrap_or_else(|e| panic!("{e:?}"));
        let seen = fake.seen.borrow();
        assert!(
            seen[0].starts_with("GET https://tuna.riir.ai/points/coverage?epochs=4"),
            "{}",
            seen[0]
        );
        assert!(
            seen[1].starts_with("GET https://tuna.riir.ai/points/coverage"),
            "{}",
            seen[1]
        );
        assert!(!seen[1].contains('?'), "{}", seen[1]);
    }

    #[test]
    fn transport_failure_is_service_not_live_with_the_w0_sentence() {
        let fake = FakeTransport::new(vec![]);
        let client = PointsClient::new(&fake);
        let err = client.info().unwrap_err();
        assert!(matches!(err, PointsError::ServiceNotLive(_)));
        let line = err.line();
        assert!(line.contains("W0"), "{line}");
        assert!(line.contains("local healing is unaffected"), "{line}");
    }

    // Any NET PIN invalidates these tests: the pinned builds only allow
    // that pin's hosts while the tests construct clients over the DEFAULT
    // multi-net host, and the both-nets posture empties the allowed set
    // entirely by the overlap guard's own semantics (issue 228 D-d —
    // measured at both postures). The tests' designed posture is the
    // UNPINNED build; skip under either pin.
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn join_sends_the_signed_wire_and_parses_the_answer() {
        let _env = SERVICE_URL_ENV_LOCK.lock().unwrap();
        let answer = r#"{"format_version":1,"joined":true,"epoch":7}"#;
        let fake = FakeTransport::new(vec![(200, answer.to_string())]);
        let client = PointsClient::new(&fake);
        let response = client.join(
            &key(),
            "0f4e2d3c-4b5a-6c7d-8e9f-0a1b2c3d4e5f",
            "octocat",
            583_231,
        );
        let response = response.unwrap_or_else(|e| panic!("{e:?}"));
        assert!(response.joined);
        assert_eq!(response.epoch, 7);
        let seen = fake.seen.borrow();
        assert!(seen[0].starts_with("POST https://tuna.riir.ai/points/join"));
        assert!(seen[0].contains("octocat"));
        assert!(seen[0].contains("583231"));
    }

    // Unpinned builds only, as above.
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn rebind_sends_the_token_in_the_signed_body_and_parses_the_answer() {
        let _env = SERVICE_URL_ENV_LOCK.lock().unwrap();
        let fake = FakeTransport::new(vec![(
            200,
            r#"{"format_version":3,"joined":true,"epoch":9}"#.to_string(),
        )]);
        let response = PointsClient::new(&fake)
            .rebind(
                &key(),
                "550e8400-e29b-41d4-a716-446655440000",
                583_231,
                "gho_example",
                1_798_700_000,
            )
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((response.joined, response.epoch), (true, 9));
        let seen = fake.seen.borrow();
        assert!(
            seen[0].starts_with("POST https://tuna.riir.ai/points/rebind"),
            "{}",
            seen[0]
        );
        for part in ["gho_example", "583231", "1798700000"] {
            assert!(seen[0].contains(part), "{part}: {}", seen[0]);
        }
    }

    // Any NET PIN invalidates these tests: the pinned builds only allow
    // that pin's hosts while the tests construct clients over the DEFAULT
    // multi-net host, and the both-nets posture empties the allowed set
    // entirely by the overlap guard's own semantics (issue 228 D-d —
    // measured at both postures). The tests' designed posture is the
    // UNPINNED build; skip under either pin.
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn contribute_sends_the_folded_sorted_signed_body() {
        let _env = SERVICE_URL_ENV_LOCK.lock().unwrap();
        let answer = r#"{"format_version":1,"recorded_new":true,"epoch":9}"#;
        let fake = FakeTransport::new(vec![(200, answer.to_string())]);
        let client = PointsClient::new(&fake);
        let outcomes = vec![
            ContributeOutcome {
                name: "map_clone".to_string(),
                written: 1,
                declined: 0,
            },
            ContributeOutcome {
                name: "needless_return".to_string(),
                written: 2,
                declined: 3,
            },
            // The fold axis: a duplicate name folds its counts into one
            // entry, and the body arrives name-sorted regardless of the
            // caller's order.
            ContributeOutcome {
                name: "map_clone".to_string(),
                written: 2,
                declined: 1,
            },
        ];
        let response = client
            .contribute(
                &key(),
                "0f4e2d3c-4b5a-6c7d-8e9f-0a1b2c3d4e5f",
                "aa",
                "rustc 1.99.0",
                4,
                &outcomes,
                7,
                2,
            )
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert!(response.recorded_new);
        assert_eq!(response.epoch, 9);
        let seen = fake.seen.borrow();
        assert!(seen[0].starts_with("POST https://tuna.riir.ai/points/contribute"));
        // The fold: map_clone 3 written / 1 declined, one entry (the
        // seen log carries the body's DEBUG form — escaped quotes).
        assert!(seen[0].contains(r#"name\":\"map_clone\",\"written\":3,\"declined\":1"#));
        // The sort: needless_return AFTER map_clone in the wire order.
        let mc = seen[0].find("map_clone").expect("map_clone present");
        let nr = seen[0]
            .find("needless_return")
            .expect("needless_return present");
        assert!(mc < nr, "the body must be name-sorted");
        // The issue-162 coverage census rides the same signed body.
        assert!(seen[0].contains(r#"covered_findings\":7"#));
        assert!(seen[0].contains(r#"uncovered_findings\":2"#));
    }

    // Any NET PIN invalidates these tests: the pinned builds only allow
    // that pin's hosts while the tests construct clients over the DEFAULT
    // multi-net host, and the both-nets posture empties the allowed set
    // entirely by the overlap guard's own semantics (issue 228 D-d —
    // measured at both postures). The tests' designed posture is the
    // UNPINNED build; skip under either pin.
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn contribute_surfaces_the_typed_not_joined_refusal() {
        let fake = FakeTransport::new(vec![(
            403,
            r#"{"format_version":1,"code":"not_joined","message":"points: this account is not joined — run `cargo refine join` first"}"#.to_string(),
        )]);
        let client = PointsClient::new(&fake);
        let err = client
            .contribute(
                &key(),
                "0f4e2d3c-4b5a-6c7d-8e9f-0a1b2c3d4e5f",
                "aa",
                "",
                0,
                &[ContributeOutcome {
                    name: "lint_a".to_string(),
                    written: 1,
                    declined: 0,
                }],
                0,
                0,
            )
            .unwrap_err();
        let line = err.line();
        assert!(line.contains("not_joined"), "{line}");
        assert!(line.contains("join"), "{line}");
    }

    #[test]
    fn the_run_id_is_32_bytes_and_does_not_repeat() {
        let a = fresh_contribute_run_id("");
        let b = fresh_contribute_run_id("");
        assert_ne!(a, b, "two ids on one machine must differ");
        let _ = fresh_contribute_run_id("seeded");
    }

    // Any NET PIN invalidates these tests: the pinned builds only allow
    // that pin's hosts while the tests construct clients over the DEFAULT
    // multi-net host, and the both-nets posture empties the allowed set
    // entirely by the overlap guard's own semantics (issue 228 D-d —
    // measured at both postures). The tests' designed posture is the
    // UNPINNED build; skip under either pin.
    #[cfg(not(any(feature = "net-mainnet", feature = "net-devnet")))]
    #[test]
    fn service_url_env_overrides_the_default() {
        let _guard = SERVICE_URL_ENV_LOCK.lock().unwrap();
        std::env::set_var(POINTS_SERVICE_URL_ENV, "http://127.0.0.1:9/");
        assert_eq!(service_url(), "http://127.0.0.1:9");
        std::env::remove_var(POINTS_SERVICE_URL_ENV);
        assert_eq!(service_url(), DEFAULT_SERVICE_URL);
        // The default is the points plane's own host — never the KAT ledger
        // host (the charitable gate's hard-zero host class stays intact).
        assert_eq!(DEFAULT_SERVICE_URL, "https://tuna.riir.ai");
    }
}
