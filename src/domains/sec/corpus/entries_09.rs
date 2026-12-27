//! Entries slice 09 — Batch 515, the mlx-serve v26.12.3 delta T9 staged
//! pool's sec half (Plan 491 / Research 515): the endpoint-divergent
//! transform's strictly-inside uniform (R5, Numerics — the sec family's
//! input-domain shape), the loopback-is-not-an-auth-boundary strict
//! posture (R12), the timing-oracle record's loopback-by-default lane
//! (R19), and the noop config option refused by name (R22). All
//! suggest-only, all NotBenchable-by-domain (the dial9/Batch-136
//! annotation class), detector none at landing for all four — the
//! flags are data-flow, deployment-roster, latency-behavior and
//! whole-program facts a parse-only pass cannot bind.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ gumbel-uniform-kept-below-one (Numerics; suggest-only; Batch 515) ══
        SecRule {
            rule_id: "gumbel-uniform-kept-below-one".to_string(),
            sec_concept: "a transform that DIVERGES at the endpoints of its uniform's domain \
    generates that uniform STRICTLY INSIDE (0, 1) — the +1/2 shift-and-scale, never a clamp, \
    never a branch: a keyed hash scaled by 2^-k can land exactly on 0 (hash 0) and a wide \
    slice can land at or past 1, and a Gumbel transform -log(-log(u)) is -inf at u=0, +inf \
    at u=1, and NaN for u outside [0, 1] — one endpoint hash poisons the score. THE SOURCE \
    (ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, MIT; T0 clone \
    .raw/mlx-serve, quotes byte-verified at the pin): src/engines/mlx/sampling/keyed_sample.zig:44 \
    'The kernel's Gumbel noise for token `id` at `position`, on the host.' + :45-51 the \
    generator — `const u = (@as(f32, @floatFromInt(@as(u32, @truncate(x >> 41)))) + 0.5) * \
    (1.0 / 8388608.0);` then `return -@log(-@log(u));` — the 23-bit slice PLUS the half-step: \
    the smallest hash gives u = 0.5*2^-23 = 2^-24 > 0, the largest gives u = 1 - 2^-24 < 1, \
    so the transform's input is confined to the open interval by ARITHMETIC — no clamp to \
    absorb (the logit-clamp-epsilon-absorption hazard does not exist here), no endpoint \
    branch in the hot path; the kernel twin carries the same shape (src/kernels/sampling/\
    keyed_sample_header.metal:6-11 `tf_uniform` — :10 `return (float(uint(x >> 41)) + 0.5f) * \
    (1.0f / 8388608.0f);`), and the host mirror must bit-match it (keyed_sample.zig:142 test \
    'keyed_sample.gumbel: the host noise picks the kernel's token'), so the invariant is \
    BOTH-SIDES. THE ENDPOINT WITNESS SHIPS (:209-211): test 'keyed_sample: endpoint hashes \
    keep Gumbel noise finite' — '// These seeds hash to 0 and maxInt(u64) for position 0, \
    token 1.' — the two worst mixed hashes planted as vectors, \
    `try testing.expect(std.math.isFinite(gumbel(seed, 0, 1)));`. THE BLAST RADIUS IS TWO \
    LANES: the sampled decode lane and the speculative tree score the SAME keyed noise \
    (sampler.zig:99 `keyed_sample.sample(...)`; spec/dflash_tree.zig:37 \
    `out[d * lat.k + j] = keyed_sample.gumbel(self.sampling.seed.?, base + d, \
    @intCast(lat.cands[d * lat.k + j]));`), so ONE infinite or NaN score poisons BOTH the \
    sampled argmax and the speculative verify — a +inf gumbel deterministically hijacks the \
    argmax to the poisoned id, a NaN collapses the comparator. THE LAW: for any transform f \
    with f(u) non-finite at u in {0, 1}, generate u strictly inside (0, 1) by construction — \
    the +0.5 shift over a power-of-two scale puts the domain's endpoints out of reach of \
    every hash; assert finiteness ON the endpoint hashes, never a sampled sweep. FALSIFIER \
    (in-rule): ONLY transforms divergent at the endpoints need this — a transform continuous \
    and finite at u=0/1 (a linear score, an identity) gains NOTHING from the shift (the \
    values churn, cross-engine token pins move, no hazard removed — the anti-regime). \
    REGIME: keyed/seeded samplers, inverse-CDF noise (Gumbel-max, exponential, logistic), \
    speculative draft scoring over a shared seed stream, any host/kernel noise twin pair. \
    ANTI-REGIMES: endpoint-finite transforms (the shift is churn); a clamp-based repair (an \
    epsilon clamps toward the boundary and can round INTO it — the input must never approach \
    it); a guard branch beside the transform (the arithmetic exclusion needs no branch and \
    cannot be skipped by a refactor). Kin: the sec Numerics family — \
    softmax-onehot-collapse / neg-ln-softmax-prob / excluded-sumexp-complement-cancellation \
    (B487) own normalization-mass cancellation inside a reduction; sigmoid-minus-one owns a \
    saturating map's rounding cliff; THIS owns the INPUT-DOMAIN shape — keep the transform's \
    input off its divergent boundary by construction. ADJUDICATED vs \
    `logit-clamp-epsilon-absorption` (Batch 366): that rule repairs a boundary-adjacent \
    input by clamping and the clamp absorbs its own guard (1 - 1e-8 rounds to 1.0); THIS \
    never lets the input near the boundary (2^-24 of headroom is exact in f32) — compose on \
    a sampler: generate strictly inside (this rule), never epsilon-clamp what you can \
    exclude (that rule's warning). Suggest-only: which transforms are endpoint-divergent is \
    the author's math. Detector: none at landing — the divergence is a numeric property of a \
    formula a parse-only pass cannot bind (and the same formula in a host/kernel twin pair \
    needs cross-file reach); vocabulary-gated, deferred. Fixture: \
    `fixtures/b515_sec_fixtures.rs` f515_r5a (the strictly-inside arm over the FULL 23-bit \
    hash domain incl. both endpoints, the endpoint-finiteness witnesses, both naive shapes \
    caught — the no-shift zero and the wrong-divisor past-1 NaN — the shared-noise poison \
    demonstrated, and the anti-regime arm where an endpoint-finite transform needs no \
    shift). Batch 515 / Plan 491 / Research 515 (ddalcu/mlx-serve @ \
    `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, MIT — quotes byte-verified at the \
    pin; the fixture is an original synthesis, standalone-compiled AND executed debug AND \
    -O before entry). FACE (count-neutral, the disclosure instance, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): the side channel DISCLOSED in the source's own sandbox doc — 'Such a process can use the model, erase a conversation from memory, and learn from the count of cached tokens in a reply whether its prompt starts like one that the server holds. It cannot read the text of another conversation.' (docs/SANDBOX.md:25-28) — the /tokenize count + timings.cache_n exposure owned by the operator, recorded beside this rule's record-loopback law."
                .to_string(),
            buggy_code: "// NAIVE: the uniform is generated over the CLOSED half-open range
// [0, 1): the no-shift hash scale lets u land exactly on 0, and a
// wrong-divisor 24-bit slice can push u past 1 — the Gumbel transform
// is infinite or NaN at both boundaries, so one endpoint hash
// poisons the score.
pub fn naive_gumbel_score(seed_hash: u64, logit: f32) -> f32 {
    let frac = (seed_hash & 0x00FF_FFFF) as f32; // low 23 bits: 0..=2^23-1
    let u = frac / 8_388_608.0; // NO shift: hash 0 gives u exactly 0.0
    logit + -(-u.ln()).ln() // -log(-log(u)): -inf at u=0, NaN at u>1
}

pub fn naive_wide_slice_score(hash24: u32, logit: f32) -> f32 {
    // A 24-bit slice over the 2^23 divisor: u can exceed 1.
    let u = (hash24 as f32 + 0.5) / 8_388_608.0;
    logit + -(-u.ln()).ln() // NaN once u > 1
}

#[test]
fn an_endpoint_hash_poisons_the_score() {
    // The worst hash (all zero bits) lands u exactly on the boundary.
    assert!(!naive_gumbel_score(0, 1.0).is_finite());
    // The wrong-divisor slice pushes u past 1: log of a negative -> NaN.
    let u = (0xFF_FFFFu32 as f32 + 0.5) / 8_388_608.0;
    assert!(u > 1.0);
    assert!((-(-u.ln())).ln().is_nan());
}
".to_string(),
            fixed_code: r#"// FIXED: the uniform is generated STRICTLY INSIDE (0, 1) by arithmetic,
// never by a clamp: the +1/2 shift moves the smallest hash off 0 and the
// half-step keeps the largest below 1 (u in [2^-24, 1 - 2^-24]), so the
// endpoint hashes — 0 and the full-scale hash — stay finite through the
// transform. The same shape must ride BOTH sides of a host/kernel twin.
pub fn gumbel_u(hash23: u32) -> f32 {
    debug_assert!(hash23 <= 0x007F_FFFF);
    ((hash23 as f32) + 0.5) * (1.0 / 8_388_608.0)
}

pub fn gumbel_score(seed_hash: u64, logit: f32) -> f32 {
    let u = gumbel_u((seed_hash & 0x007F_FFFF) as u32);
    logit + -(-u.ln()).ln()
}

#[test]
fn endpoint_hashes_stay_finite() {
    // The two endpoint hashes the source plants as vectors.
    for h in [0u32, 0x007F_FFFF] {
        let u = gumbel_u(h);
        assert!(u > 0.0 && u < 1.0, "u must sit strictly inside (0, 1)");
        assert!((-(-u.ln())).ln().is_finite());
    }
    // ...and the WHOLE domain: the open interval is arithmetic, not hope.
    for h in (0..=0x007F_FFFFu32).step_by(977) {
        assert!(gumbel_score(u64::from(h), 1.0).is_finite());
    }
}

fn argmax(scores: &[f32]) -> usize {
    let mut best = 0usize;
    for i in 1..scores.len() {
        if scores[i] > scores[best] || scores[i].is_nan() {
            best = i;
        }
    }
    best
}

#[test]
fn the_shared_noise_poisons_both_lanes_when_infinite() {
    // The sampled argmax and the speculative tree score consume the SAME
    // keyed noise: one +inf value hijacks both decisions.
    let logits = [10.0f32, 0.0];
    let mut noise = [0.0f32; 2];
    noise[1] = f32::INFINITY; // the poisoned hash's score
    let sampled = argmax(&[logits[0] + noise[0], logits[1] + noise[1]]);
    let tree_pick = argmax(&[noise[0], noise[1]]);
    assert_eq!(sampled, 1); // +inf overrode the 10.0 logit
    assert_eq!(tree_pick, 1);
    // The fixed construction can never produce that noise: every 23-bit
    // hash scores finite (asserted above), so neither lane can be
    // hijacked by an endpoint hash.
    for h in (0..=0x007F_FFFFu32).step_by(977) {
        let n = gumbel_score(u64::from(h), 0.0);
        assert!(n.is_finite());
    }
}

#[test]
fn an_endpoint_finite_transform_gains_nothing_from_the_shift() {
    // ANTI-REGIME: a transform finite at both endpoints needs no shift —
    // the naive full-range uniform scores finitely there, so the shift
    // would churn values without removing a hazard.
    for h in [0u32, 0x007F_FFFF, 4096] {
        let naive_u = h as f32 / 8_388_608.0; // includes 0.0
        assert!(naive_u.is_finite()); // the input is finite...
        assert!((naive_u * 2.0).is_finite()); // ...and so is an endpoint-finite map
        let shifted = gumbel_u(h);
        assert!((shifted * 2.0).is_finite()); // the shift changes nothing here
    }
}
"#.to_string(),
            family: SecFamily::Numerics,
        },

        // ══ loopback-is-not-an-auth-boundary (InputValidation; suggest-only; Batch 515) ══
        SecRule {
            rule_id: "loopback-is-not-an-auth-boundary".to_string(),
            sec_concept: "the loopback POSITION is not an auth boundary: where a deployment must \
    authenticate local callers, the standing exemption is removed COMPLETELY and made VIABLE \
    by provisioning every local client with the credential — and the DEFAULT-OFF posture is \
    part of the law, never a finding. THE SOURCE (ddalcu/mlx-serve @ \
    `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, MIT; T0 clone .raw/mlx-serve, \
    quotes byte-verified at the pin): the gate is one pure predicate (src/host/http/auth.zig:37-41) \
    — 'Whether the API-key auth gate covers this peer at all: a key must be set, and the peer \
    must be non-loopback — unless `--api-key-strict` removed the loopback exemption. Pure so \
    the truth table is hermetically testable.' over `pub fn apiKeyGateApplies(key_set: bool, \
    strict: bool, peer_loopback: bool) bool { return key_set and (!peer_loopback or strict); }` \
    — and the truth-table test pins all six rows (auth.zig:347-357, test 'apiKeyGateApplies: \
    strict removes exactly the loopback exemption'): 'No key: fully open regardless of \
    strictness or peer.' / 'Key, default: loopback exempt, network gated.' / 'Key, strict: \
    everyone gated.' — STRICT REMOVES EXACTLY THE LOOPBACK EXEMPTION, nothing else. THE \
    DEFAULT-OFF POSTURE IS EXPLICIT (the T0 falsifier — the rule states it, never implies the \
    strict gate is on): the setting is `var apiKeyStrict: Bool = false` under '/// \
    `--api-key-strict`: loopback must send the key too (off = this Mac is exempt).' \
    (app/Sources/MLXServe/Models/ServerOptions.swift:59-60), the app emits the flag only when \
    set (:704 `if apiKeyStrict { args += [\"--api-key-strict\"] }`), the CLI help names the \
    threat model AND the null-effect (src/main.zig:569-573): '--api-key-strict    Require the \
    key from loopback too (localhost is exempt by default). For embedders that want \"only \
    the key holder drives inference\" on a shared machine. No effect without a key.', and the \
    boot log says which posture armed (src/host/http/server.zig:644/646): 'API key auth: \
    ENABLED for every request, localhost included (--api-key-strict; /health stays open)' vs \
    'API key auth: ENABLED for non-loopback requests (localhost is trusted; /health stays \
    open)'. THE EXEMPTION'S REAL SCOPE IS THE WHOLE MACHINE: 'off = this Mac is exempt' — \
    the exemption is not 'the app is trusted', it is ANY local process; on a shared host \
    every local uid sits inside it, and a browser can be driven at loopback by a remote \
    attacker (the rebinding class the corpus already owns). THE STRICT POSTURE'S LAW — local \
    trust is EXPLICIT-CREDENTIAL, never network-position, and removal is viable ONLY with \
    provisioning: the settings row is titled 'Require the key on this Mac too' with the \
    explainer 'Apps on this Mac must send the key as well; this app and the coding agents it \
    launches send it for you.' (ServerOptions.swift:1164-1167); the app's own client carries \
    the launch key on EVERY request (app/Sources/MLXServe/Services/APIClient.swift:103-105): \
    'The `--api-key` the app launched its server with. Every request to that server carries \
    it, so `--api-key-strict` (and a bind to one interface, reached off loopback) still \
    answers the app.'; and every launched agent reads it by name \
    (app/Sources/MLXServe/Services/AgentBudget.swift:400-405): 'The env var a keyed launch \
    exports the server's key in, for agents that read it by name (codex, omp).' + \
    `static let keyEnv = \"MLX_SERVE_API_KEY\"` + keyExport — the launch script's first line \
    is `export MLX_SERVE_API_KEY=<key>`. So the rule's broken shape is \
    STRICT-WITHOUT-PROVISIONING: the exemption removed while a legitimate local client (the \
    app itself, a launched agent) carries no key — its own requests now refuse 401; the \
    repair pairs the removal with the export, never the removal alone. REGIME: any server \
    whose auth model grants a standing exemption to a network position (loopback, a subnet, \
    a docker bridge, an RFC1918 range) once the threat model includes other local processes, \
    shared-host tenants, or a rebinding browser. ANTI-REGIMES: the default-off posture \
    itself ('this Mac is exempt' is a DESIGNED trust model on a single-user machine — the \
    rule never fires there); strict without a key set ('No effect without a key' — the \
    truth table's no-key rows are open regardless); loopback surfaces deliberately \
    unauthenticated by contract (a local metrics endpoint). ADJUDICATIONS (both directions): \
    `keyless-mode-destructive-route-loopback-only` (Batch 459) owns the ROUTE-SCOPED gate — \
    destructive routes under a KEYLESS posture answer only a DIRECT loopback caller (the \
    anti-relay directness half); THIS owns the standing AUTH exemption under a KEYED posture \
    and the complete removal + provisioning — compose: a strict keyed server removes the \
    exemption (this rule); a keyless server's destructive routes still lean on position with \
    the directness police (that rule), which is exactly why position can never be more than \
    a scope hint — it is the ONLY credential left. \
    `browser-reachable-service-host-origin-rebinding-gate` (Batch 329) owns the ATTACK \
    VEHICLE (a browser relaying a remote attacker to loopback) — THE EVIDENCE the position \
    exemption is not an identity; compose at the handshake: that gate refuses the hostile \
    origin, this rule removes the standing exemption so even a passed handshake needs the \
    key. `bind-scope-dialed-address-not-every-interface` (Batch 459) owns the BIND axis \
    (which interfaces the socket opens); adjacent-cited. `unix-socket-owner-only-three-layer` \
    (Batch 487) owns the STRONGER local lane (peer-uid over SO_PEERCRED — real local \
    identity, not position); adjacent-cited. DEDUP (live greps 2026-12-14 at landing HEAD, \
    vocabularies `loopback|localhost` + `apiKey|auth gate|strict` across \
    src/domains/sec/corpus): the `loopback` hits are the two Batch-459 position rules \
    (adjudicated above) plus passing adjudication mentions; `mdns-discovery-fed-egress-\
    unauthenticated` (Batch 398) owns discovery-fed egress, not the local auth exemption; no \
    owner of the standing-exemption-removal axis. Suggest-only: which local clients must be \
    provisioned is the deployment's client roster. Detector: none at landing — the posture \
    is config + a client-provisioning roster (who carries the key) a parse-only pass cannot \
    bind; vocabulary-gated, deferred. Fixture: `fixtures/b515_sec_fixtures.rs` f515_r12a \
    (the six truth-table rows pinned exactly, the strict-without-provisioning broken shape \
    — the local client's 401 — the provisioning repair (the env export) making the same \
    client pass, and the default-off posture asserted NOT a finding). Batch 515 / Plan 491 / \
    Research 515 (ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, \
    MIT — quotes byte-verified at the pin; the fixture is an original synthesis, \
    standalone-compiled AND executed debug AND -O before entry). FACE (count-neutral, the refinements instance, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): the admit() gate sharpens this law with three refinements — Host must be a loopback name AND PORT-EXACT ('a rebound name is refused', http.zig:329-370 loopbackAuthority matches the loopback prefix then parses the :port against the server's own), Origin loopback-only when present, and the duplicate-header refusals ('A header sent twice is refused: which copy a proxy or browser meant cannot be known', :116-118; host → BadRequest, origin → ForbiddenOrigin, content-type → UnsupportedMediaType) — the rebinding window narrower than name-equality."
                .to_string(),
            buggy_code: r#"// NAIVE: the auth gate hard-codes the loopback exemption with no
// opt-out, and nothing provisions the local clients — the network
// POSITION is the credential. On a shared machine every local process
// (and every process of every other user) sits inside the boundary.
pub struct Auth {
    pub api_key: Option<String>,
}

impl Auth {
    pub fn gate_applies(&self, peer_loopback: bool) -> bool {
        self.api_key.is_some() && !peer_loopback // the exemption is unconditional
    }

    pub fn check(&self, peer_loopback: bool, presented: Option<&str>) -> bool {
        !self.gate_applies(peer_loopback) || presented == self.api_key.as_deref()
    }
}

#[test]
fn local_position_is_the_credential() {
    let auth = Auth { api_key: Some("k".to_string()) };
    // Any local process passes with NO key at all.
    assert!(auth.check(true, None));
    // There is no posture that removes the exemption.
    assert_eq!(auth.gate_applies(true), auth.api_key.is_none());
}
"#.to_string(),
            fixed_code: r#"// FIXED: the strict posture removes EXACTLY the loopback exemption (the
// truth table), and it is viable only because every local client is
// provisioned with the launch key (the env export + the app's own local
// key). The default posture stays exempt BY DESIGN — the audit flags
// only strict-without-provisioning, never the default.
pub fn gate_applies(key_set: bool, strict: bool, peer_loopback: bool) -> bool {
    key_set && (!peer_loopback || strict)
}

pub struct Auth {
    pub key: Option<String>,
    pub strict: bool,
}

impl Auth {
    pub fn check(&self, peer_loopback: bool, presented: Option<&str>) -> bool {
        !gate_applies(self.key.is_some(), self.strict, peer_loopback)
            || presented == self.key.as_deref()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Finding {
    StrictWithoutProvisioning,
    Sound,
}

/// The audit: strict ON means every local client must carry the key; the
/// launch exports it for the agents it spawns, so an unprovisioned local
/// client is the broken shape.
pub fn audit(auth: &Auth, local_clients_provisioned: usize, local_clients_total: usize) -> Finding {
    let key_set = auth.key.is_some();
    if !auth.strict || !key_set {
        return Finding::Sound; // the default posture / strict is a no-op without a key
    }
    if local_clients_provisioned < local_clients_total {
        Finding::StrictWithoutProvisioning
    } else {
        Finding::Sound
    }
}

#[test]
fn the_truth_table_is_exact() {
    // No key: fully open regardless of strictness or peer.
    assert!(!gate_applies(false, false, true));
    assert!(!gate_applies(false, true, false));
    // Key, default: loopback exempt, network gated.
    assert!(!gate_applies(true, false, true));
    assert!(gate_applies(true, false, false));
    // Key, strict: everyone gated.
    assert!(gate_applies(true, true, true));
    assert!(gate_applies(true, true, false));
}

#[test]
fn strict_without_provisioning_locks_out_the_local_clients() {
    let auth = Auth { key: Some("k".to_string()), strict: true };
    // A local client with no key (the app itself, an agent that never got
    // the env export) is refused — the broken shape.
    assert!(!auth.check(true, None));
    assert_eq!(audit(&auth, 1, 2), Finding::StrictWithoutProvisioning);
    // Provisioned (the launch's env export), the same client passes.
    assert!(auth.check(true, Some("k")));
    assert_eq!(audit(&auth, 2, 2), Finding::Sound);
}

#[test]
fn the_default_posture_is_not_a_finding() {
    // "off = this Mac is exempt" is the DESIGNED trust model, and strict
    // without a key is a documented no-op.
    let auth = Auth { key: Some("k".to_string()), strict: false };
    assert_eq!(audit(&auth, 0, 3), Finding::Sound);
    let no_key = Auth { key: None, strict: true };
    assert_eq!(audit(&no_key, 0, 1), Finding::Sound);
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ timing-oracle-record-loopback-by-default (InputValidation; suggest-only; Batch 515) ══
        SecRule {
            rule_id: "timing-oracle-record-loopback-by-default".to_string(),
            sec_concept: "a persistent served artifact whose HIT/MISS moves client-observable \
    latency is a TIMING ORACLE — 'have I seen this text' is decodable from the clock — so its \
    read lane defaults to the NARROWEST trust position (loopback), widening is an explicit \
    opt-in, its META is equally blind to off-lane peers, and the audit NEVER credits the API \
    key as the bound. THE SOURCE (ddalcu/mlx-serve @ \
    `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, MIT; T0 clone .raw/mlx-serve, \
    quotes byte-verified at the pin): the oracle premise is stated in the engine doc \
    (src/engines/mlx/spec/recall.zig:12-18): 'What is stored, plainly: EVERY prompt and \
    reply the server reads and writes, as token ids. Ids are not encryption — the model's \
    tokenizer turns them back into their exact text — so treat the record directory as you \
    would those conversations. And a hit decodes measurably faster than a miss, so with an \
    API key active the record is loopback-only unless --recall-shared opts keyed and LAN \
    clients into sharing it: otherwise any client could probe, by timing, whether some text \
    was seen before.' — and the served refusal names the lane (src/host/api/recall.zig:25-27, \
    403): 'the record is loopback-only while an API key is active; start the server with \
    --recall-shared to share it'. THE META IS THE ORACLE TOO (recall.zig:16-18): 'The \
    record's trust lane: loopback peers, or --recall-shared. Keyed and LAN peers must not \
    even see the record's shape (ids held, landing rates) — the counts themselves say what \
    was repeated.' — existence and rate are answers, no timing required. THE T0 FALSIFIER \
    IS THE RULE'S LOAD-BEARING HALF — the keyed-conditional WORDING is not the GATE: the \
    lane's implementation is `return st.shared or peer_loopback;` \
    (src/engines/mlx/spec/recall.zig:1693-1696 `recallLaneAbi`, wired as the api's \
    `recall_lane` at src/engines/mlx/api.zig:71) — the key NEVER enters the predicate (no \
    key parameter exists), so the wording 'loopback-only while an API key is active' must \
    never be read as the key bounding the record. THE UNKEYED WILDCARD-BIND POSTURE IS THE \
    HAZARD CLASS, stated explicitly: the default boot has NO key and binds the WILDCARD \
    (src/main.zig:790 `var host: []const u8 = \"0.0.0.0\";`; the help's '(default: 0.0.0.0 \
    —' at :170-172) — every LAN peer is one dial from the server surface, the position test \
    is the ONLY boundary on the oracle's read lane and draft lane, and the source's own \
    boot warning names the bind as the trust boundary (src/host/http/server.zig:111 \
    `shouldWarnOpenBind` + src/main.zig:1641-1642): 'Listening on {s}:{d} — reachable \
    by every device on the network this machine is on.' / 'Restrict to this machine with \
    --host 127.0.0.1 (a future version will make that the default).' — the announced \
    default flip IS the admission that the unkeyed wildcard posture is not the end state. \
    THE LAW: (a) an artifact whose hit/miss moves observable latency defaults loopback-lane; \
    (b) widening is opt-in and NAMED (--recall-shared); (c) the meta (counts, ids, rates) \
    obeys the same lane — shape-blindness, because the meta answers the oracle's question \
    without timing; (d) the audit reasons over the BIND+KEY posture, never over the key \
    alone: on an unkeyed wildcard boot the oracle's only wall is position. REGIME: any \
    server-side record/memo/cache with a client-observable hit/miss delta and a read \
    endpoint (prompt/translation/eval records, prefix or template caches with \
    timing-visible hits, session-existence probes). ANTI-REGIMES: internal caches with no \
    client-observable timing delta (the oracle property fails); records that are public by \
    contract (per-request counters on a metrics endpoint); the opt-in posture itself \
    (--recall-shared is the deliberate LAN-sharing contract — the rule fires on the DEFAULT \
    posture, never on the opt-in); keyed-only wildcard boots are flagged through the BIND \
    (the bind is the boundary the audit reads, with or without a key). ADJUDICATIONS (both \
    directions): `bind-scope-dialed-address-not-every-interface` (Batch 459) owns the BIND \
    axis (which interfaces open; wildcard sanctioned only loud) — THIS owns WHY the \
    record's lane must stay narrow GIVEN the open surface (the oracle property + \
    meta-blindness + opt-in widening); compose: the bind warning (that rule) and the lane \
    default (this rule) are the two halves of the same posture on the source's own boot. \
    `browser-reachable-service-host-origin-rebinding-gate` (Batch 329) owns the delivery \
    vehicle for position-trust attacks (the browser relaying a remote attacker to \
    loopback); adjacent-cited — a rebinding browser crosses exactly the position boundary \
    this lane leans on. `cache-hit-verifies-payload-quarantine-never-read` (Batch 483) \
    owns the READ-INTEGRITY axis of a shared cache (verify what you fetch); THIS owns the \
    TIMING-LEAK axis (what a hit tells the clock); different defects, same cache family — \
    compose on a served cache (verify on hit per that rule; keep the lane narrow per this \
    rule). FACE (Batch 603 / Plan 598 / Research 603, count-neutral — the BUILD-SCRIPT PROBE-CACHE instance, 0xtlt/forge v0.2.3 COMMIT pin `1a743bd2` MIT OR Apache-2.0, clone `.raw/forge` checked out at the pin, quotes byte-verified, commit ce31a3ef #1462 'fix(forge-tool): cache self-contained build-script probes in OUT_DIR'): the verify-on-hit law's WRAPPER-TRACKING instance — a build wrapper's probe cache must recognize a self-contained compiler probe (no externs, no dep dirs, only native/framework search dirs) launched by a STILL-RUNNING build script into its own `--out-dir` inside `OUT_DIR`, predicate doc verbatim 'While a build script is still running, Cargo has not written its finished transcript (`output` or `run/stdout`) yet, and on a rebuild that file still holds the previous run's transcript. Cargo itself never compiles a package crate with `--out-dir` inside `OUT_DIR`. Requiring no external crates or crate search directories ensures no proc-macro can run and silently depend on `rerun-if-changed` directory watches.' — the TRANSCRIPT-UNWRITTEN shape is the hit-verification blind spot: a tracker that keys the probe on the transcript file keys on bytes that do not exist yet, so every warm rebuild re-pays the probe (proc-macro2/anyhow/thiserror class); the law's shape — verify what a hit answers FROM before serving it — here means keying the probe on its own self-containedness predicate, never on the not-yet-written transcript. Compose, never merge. `redaction-audit-hit-carries-raw-match` (Batch 330) owns the META-LEAK shape \
    for audit wires (the emission carries the matched value); THIS is the existence/rate \
    half of the same meta-leak family — the shape itself is the secret. DEDUP (live greps \
    2026-12-14 at landing HEAD, vocabularies `timing.or|hit.*miss|decodes.*faster|oracle` \
    across src/domains/sec/corpus): ZERO owners of the timing-oracle axis (the `loopback` \
    hits are the two Batch-459 position rules, adjudicated above). Suggest-only: which \
    artifacts carry a client-observable hit/miss delta is the deployment's latency \
    knowledge. Detector: none at landing — the oracle property is a latency-behavior fact \
    plus a bind posture; parse-only cannot bind; vocabulary-gated, deferred. Fixture: \
    `fixtures/b515_sec_fixtures.rs` f515_r19a (the hit/miss delta made observable, the \
    lane refused off-lane with NO shape in the refusal, the opt-in admitted, the \
    KEY-BLINDNESS pinned — the gate identical with and without a key — and the unkeyed \
    wildcard posture flagged while the opt-in and the keyed-or-loopback boots are not). \
    Batch 515 / Plan 491 / Research 515 (ddalcu/mlx-serve @ \
    `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, MIT — quotes byte-verified at the \
    pin; the fixture is an original synthesis, standalone-compiled AND executed debug AND \
    -O before entry)."
                .to_string(),
            buggy_code: r#"// NAIVE: the served record answers any peer, and its meta (ids
// held, landing rates) too — a hit decodes faster than a miss, so
// anyone who can dial the port can time whether a text was seen
// before, and the record's shape leaks the same answer without
// timing at all.
pub struct Record {
    pub ids: Vec<u64>,
    pub rates: [f32; 3],
}

impl Record {
    pub fn status(&self, _key: Option<&str>) -> String {
        // The key is not consulted — the shape answers to everyone.
        format!("{{\"ids\":{},\"rates\":{:?}}}", self.ids.len(), self.rates)
    }

    pub fn cost_of(&self, seen: bool) -> u64 {
        if seen { 40 } else { 400 } // the hit/miss delta IS the oracle
    }
}

#[test]
fn anyone_can_read_the_oracle() {
    let r = Record { ids: vec![1, 2], rates: [0.5, 0.2, 0.1] };
    let s = r.status(None); // no key, no gate — the meta leaks
    assert!(s.contains("\"ids\":2"));
    assert_ne!(r.cost_of(true), r.cost_of(false)); // the timing delta
}
"#.to_string(),
            fixed_code: r#"// FIXED: the record's lane defaults to the narrowest trust position
// (loopback), widening is an opt-in, the META obeys the same lane (the
// refusal carries no shape), and the audit never credits the API key —
// the gate is key-blind, so on an unkeyed wildcard-bind boot the lane
// is the ONLY boundary and the posture check names it.
pub struct Record {
    pub ids: Vec<u64>,
    pub rates: [f32; 3],
}

pub struct Lane {
    pub shared: bool,
}

pub fn lane_ok(lane: &Lane, peer_loopback: bool) -> bool {
    lane.shared || peer_loopback // position + opt-in; the key plays no role
}

pub fn status_body(lane: &Lane, peer_loopback: bool, r: &Record) -> Result<String, &'static str> {
    if !lane_ok(lane, peer_loopback) {
        // The refusal carries no shape: ids held, landing rates withheld.
        return Err(
            "the record is loopback-only while an API key is active; start the server with --recall-shared to share it",
        );
    }
    Ok(format!("{{\"ids\":{},\"rates\":{:?}}}", r.ids.len(), r.rates))
}

/// The posture audit: an oracle record on an UNKEYED wildcard bind is
/// the hazard class — the key never bounds the lane, so the bind is the
/// only boundary left. The opt-in (--recall-shared) and the narrow bind
/// are not findings.
pub fn posture_hazard(key_set: bool, bind_wildcard: bool, oracle_record: bool) -> bool {
    oracle_record && bind_wildcard && !key_set
}

#[test]
fn the_lane_is_key_blind() {
    let lane = Lane { shared: false };
    assert!(!lane_ok(&lane, false));
    assert!(lane_ok(&lane, true));
    // The keyed-conditional wording is not the gate: with a key or
    // without one the answer is identical (the predicate never reads it).
    let keyed = Lane { shared: false };
    assert_eq!(lane_ok(&keyed, false), lane_ok(&lane, false));
}

#[test]
fn the_meta_is_shape_blind_off_lane() {
    let r = Record { ids: vec![1, 2], rates: [0.5, 0.2, 0.1] };
    let lane = Lane { shared: false };
    assert!(status_body(&lane, false, &r).is_err()); // 403, no shape
    // The opt-in admits the off-lane peer — the named widening.
    let shared = Lane { shared: true };
    assert!(status_body(&shared, false, &r).is_ok());
}

#[test]
fn the_unkeyed_wildcard_boot_is_the_hazard() {
    // The default boot: no key, bind 0.0.0.0, the record on.
    assert!(posture_hazard(false, true, true));
    // A keyed boot or a narrow bind is not the flagged posture, and the
    // deliberate opt-in is the contract — the audit fires on the DEFAULT
    // posture, never the shared choice.
    assert!(!posture_hazard(true, true, true));
    assert!(!posture_hazard(false, false, true));
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ noop-config-option-refused-by-name (InputValidation; suggest-only; Batch 515) ══
        SecRule {
            rule_id: "noop-config-option-refused-by-name".to_string(),
            sec_concept: "a config option the parser ACCEPTS that NO code path reads is a broken \
    promise — 'an option with no behaviour is a promise the engine does not keep' — and the \
    repair is refusal or disclosure BY NAME, never accepted-and-ignored: the accepted value \
    set is CLOSED at parse (an unknown spelling refuses naming the value), the bind refuses a \
    declared value the consuming target cannot honor (the refusal NAMES the mismatch), and \
    where a present-but-unread module is deliberately tolerated (forward-compat), its unread \
    state is DISCLOSED by name at load. THE SOURCE (ddalcu/mlx-serve @ \
    `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, MIT; T0 clone .raw/mlx-serve; the PR \
    quote is commit-grade — triple-verified at the plan's T0 as PR #1496 body + commit \
    `6cad27d` + tree, the tree carries the mechanism): the PR, verbatim: 'Nothing reads it: \
    an option with no behaviour is a promise the engine does not keep; such a sidecar is now \
    refused by name.' THE TREE CARRIES THE MECHANISM (src/engines/mlx/spec/dflash/dflash.zig): \
    the closed-set parse (:335-347) — `target_hidden_reduction` accepts 'next_layer_mix', \
    'none' or null from the contract-then-root lookup, and ANY other spelling `return \
    error.UnsupportedDflashCapture;` (a non-string non-null refuses the same way) — an \
    unknown declared value never parses into a silent default; the bind refusal (:1048-1054) \
    — a multi-stream capture target with a declared reduction it cannot honor refuses with \
    the NAMED mismatch: '[dflash] multi-stream target '{s}' (hc={d}) captures next_layer_mix, \
    but drafter declares '{s}'' + the same typed error; and the planted test pins the \
    refusal (:3356-3362): a sidecar JSON declaring \
    `\"target_hidden_reduction\":\"unknown_mode\"` → `try \
    testing.expectError(error.UnsupportedDflashCapture, parseConfigFromJson(allocator, \
    bad_thr_json));`. THE DISCLOSURE HALF IS IN-TREE PROSE (:1479-1485): 'The confidence \
    head trims the drafted block per request in the reference's ragged-verify mode; we serve \
    a STATIC block, so its weights are deliberately unread. Say so rather than let a \
    silently ignored trained module read as a port that covers it.' + the load-time line \
    `log.info(\"[dflash] dspark: confidence head present but unused (static verify \
    width)\\n\")` — tolerated-unread is SAID, never silent. THE LAW: reader-existence is an \
    invariant over the ACCEPTED surface — every key/spelling the parser admits names the \
    code path that consumes it; the day the last reader is deleted, the option graduates to \
    a named refusal (or, if tolerated for forward-compat, a named disclosure), never quiet \
    tolerance. ⛔ ADJUDICATION (MANDATORY, both directions) vs \
    `retired-mode-named-refusal-not-deletion` (Batch 412): that rule owns DECLARED MODES — \
    a mode the schema still NAMES, retired but kept as a live enum case with a typed refusal \
    (mode + replacement + reason), because DELETION collapses the refusal into the \
    unknown-typo diagnostic and nothing reds if the fetch path is restored (the flipped \
    refusal test is the mutation killer); THIS owns NO-READER OPTIONS — a key/value the \
    parser ADMITS whose consumption side is EMPTY (never a mode declaration, never a retired \
    name — a live accepted surface with no reader). ADVERSARIAL: a declared-and-refused mode \
    (the parser names the mode and refuses it with its replacement — the schema still speaks \
    it) is THEIRS; an accepted-but-unread key (the parser admits the spelling, no code path \
    reads it — the schema outlived its own semantics) is THIS rule's. COMPOSITION: on a \
    deleted-consumer migration the right landing is BOTH — keep the declaration as a named \
    refusal per that rule (mode + replacement + reason + the flipped refusal test) AND audit \
    the parser's remaining accepted surface for this rule's reader-existence duty; where \
    the surface must be tolerated for forward-compat, this rule's disclosure half governs \
    ('say so rather than let a silently ignored trained module read as a port that covers \
    it'). Adjacent-cited: `callable-naming-wire-fields-refused-not-dropped` (Batch 374) — \
    the false-consent-on-DROP axis for inbound wire fields; the shared enemy is silent \
    tolerance of a name that binds nothing, the sinks differ (wire field vs config option \
    at bind). REGIME: config/schema parsers with forward-compat tolerance (sidecars, tool \
    configs, plugin manifests), versioned option surfaces where a consumer was removed or \
    renamed. ANTI-REGIMES: strict parsers that already refuse every unknown key (the \
    closed-set parse IS this rule's parse half — the rule adds the READ-side duty on the \
    keys they DO accept); options whose reader is conditional-but-existing (a feature-\
    flagged consumer — flag-off makes the reader dormant, never absent); schema versions \
    deliberately ahead of the runtime (the disclosure half governs, not the refusal). \
    Suggest-only: which accepted keys have live readers is whole-program knowledge. \
    Detector: none at landing — reader-existence is a data-flow fact (which code paths \
    touch the parsed field) a parse-only pass cannot bind; vocabulary-gated, deferred. \
    Fixture: `fixtures/b515_sec_fixtures.rs` f515_r22a (the closed-set parse refusing an \
    unknown spelling by name, the bind refusing the declared-value mismatch by name, the \
    planted unknown_mode arm, the tolerated-unread module disclosed at load, and the naive \
    accepted-and-ignored shape demonstrated as the defect). Batch 515 / Plan 491 / \
    Research 515 (ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` v26.12.3, \
    MIT — tree quotes byte-verified at the pin, the PR quote commit-grade per the plan's \
    T0; the fixture is an original synthesis, standalone-compiled AND executed debug AND \
    -O before entry). DEPENDENT-KNOB FACE (Batch 519 / Plan 495, count-neutral, \
    ashhart/tensorfold @ fd74f58d Apache-2.0, verified at THIS batch T0 .raw/leads1214/tensorfold): \
    the DEPENDENT-option instance — TF_Q27_PATH_SHARE is now read and validated EVEN WHEN its \
    owning features are unset or zero ('Read and validate TF_Q27_PATH_SHARE even when PATH_B \
    and PATH_AUDIT are unset or zero. Nonzero sharing still requires history mode. Keep \
    disabled host state unchanged and publish the shared threshold only after admission'), \
    the constraint checked BEFORE the disabled early-return ('requested_share > 64 or \
    requested_share != 0 and mode & 2 == 0 return error.BadPathBShare'), and the cross-product \
    fixture covers 'the unset/zero cross-product with blank, malformed, padded, negative and \
    out-of-range values, and valid-zero/default controls' — a dependent option whose constraint \
    binds while its parent is OFF is the latent-trap class this rule's reader-existence duty \
    covers on the accepted surface: an ignored misconfiguration in a disabled feature is \
    accepted-and-ignored by another name, and publish-AFTER-admission keeps the disabled \
    host state byte-identical. Compose: the host refuses a no-reader option BY NAME; the face \
    the dependent option whose validity must be checked in the disabled posture too. \
    REQUEST-SCOPED POSTURE FACE (Batch 538 / Plan 538, count-neutral, NVlabs/SoloSpec @ \
    aa145d6dd803230bbb76cb178a88358a56f60d4c, MIT + Apache-2.0 NVIDIA patch mods — \
    `sglang-request-controls.patch` + `sglang-sampling-seed-range.patch`, quotes re-derived \
    at the T0 clone 2026-12-15): the PER-REQUEST capability admission instance — a serving \
    POSTURE that cannot honor ordinary request controls refuses them BY NAME at the edge \
    BEFORE generation: `validate_solospec_sampling` collects logit_bias, min_new_tokens \
    ('min_tokens in the OpenAI API'), presence/frequency/repetition penalties off their \
    neutral values, and the four grammar-mask fields ('These four native fields all select \
    a per-token grammar mask. OpenAI constrained response formats and tool choices lower \
    to them.' — regex/ebnf/json_schema/structural_tag) into ONE typed refusal: 'SoloSpec \
    does not support ' + the names + '. Use ordinary autoregressive decoding for these \
    controls.' — the NAMED FALLBACK posture is part of the refusal; the streaming path \
    validates BEFORE the response headers are sent (the http_server arm: 'Reject unsupported \
    controls before sending streaming response headers'); the LOAD-BEARING SCOPING HALF: \
    the control refusal is posture-scoped (gated on dllm_algorithm in LinearSpec/GemmaSelfSpec \
    — other algorithms keep the controls) while the seed-domain validation is deliberately \
    posture-UNGATED ('sampling_seed must be a signed 64-bit integer.' checked for EVERY \
    algorithm — the shared wire-field law does not inherit the posture's capability limits). \
    THE AXIS SPLIT (this face vs its hosts): B515's own law owns bind-time server CONFIG \
    options with no reader; `retired-mode-named-refusal-not-deletion` (B412) owns retired \
    DECLARED MODES; THIS instance owns per-REQUEST controls the engine could nominally \
    parse but the serving posture cannot honor — validated per-request at the edge, \
    pre-generation, naming the fallback. The signed-64 seed bound (-2^63 <= seed < 2^63, \
    type-checked) rides the sampling-seed-range patch's reshape of the same gate. FACE (count-neutral, the direct instance, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): 'What permalloy does not do is refused, not ignored' (api.zig:586) — response_format text-only, n > 1, json_schema/grammar/stop/n_probs each refused typed at :442-446/:588-590, one refusal surface per unsupported knob — the law positively instantiated on a second engine."
                .to_string(),
            buggy_code: r#"// NAIVE: the sidecar parser accepts any spelling into a default and
// nothing reads the field — an option with no behaviour is a promise
// the engine does not keep, and the silently ignored declaration
// reads as a port that covers it.
pub struct Sidecar {
    pub hidden_reduction: String, // accepted, never read
}

pub fn parse(reduction: Option<&str>) -> Sidecar {
    let mut cfg = Sidecar { hidden_reduction: String::new() };
    if let Some(v) = reduction {
        cfg.hidden_reduction = v.to_string(); // any spelling absorbed
    }
    cfg
}

pub fn bind(_cfg: &Sidecar, target_multi_stream: bool) -> Result<(), String> {
    let _ = target_multi_stream; // the declared value is never consulted
    Ok(())
}

#[test]
fn an_unknown_spelling_is_accepted_and_ignored() {
    let cfg = parse(Some("unknown_mode"));
    assert_eq!(cfg.hidden_reduction, "unknown_mode"); // parsed...
    // ...and no code path ever reads it: bind passes regardless.
    assert!(bind(&cfg, true).is_ok());
}
"#.to_string(),
            fixed_code: r#"// FIXED: the accepted set is CLOSED at parse (an unknown spelling is
// refused by name), the bind refuses a declared value the consuming
// target cannot honor (naming the mismatch), and a present-but-unread
// module is DISCLOSED by name at load — never accepted-and-ignored.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Reduction {
    NextLayerMix,
    None,
}

pub struct Sidecar {
    pub reduction: Reduction,
    pub unread_module_present: bool,
}

pub fn parse(reduction: Option<&str>) -> Result<Sidecar, String> {
    let parsed = match reduction {
        None | Some("none") => Reduction::None,
        Some("next_layer_mix") => Reduction::NextLayerMix,
        Some(other) => return Err(format!("unsupported reduction '{other}'")), // refused BY NAME
    };
    Ok(Sidecar { reduction: parsed, unread_module_present: false })
}

pub fn bind(cfg: &Sidecar, target_multi_stream: bool) -> Result<(), String> {
    if target_multi_stream && cfg.reduction != Reduction::NextLayerMix {
        let declared = match cfg.reduction {
            Reduction::NextLayerMix => "next_layer_mix",
            Reduction::None => "none",
        };
        return Err(format!(
            "multi-stream target captures next_layer_mix, but drafter declares '{declared}'"
        ));
    }
    Ok(())
}

/// Where the tolerated-but-unread state is allowed (forward-compat), it
/// is SAID at load — never silent.
pub fn load(cfg: &Sidecar) -> Vec<String> {
    let mut notices = Vec::new();
    if cfg.unread_module_present {
        notices.push("confidence head present but unused (static verify width)".to_string());
    }
    notices
}

#[test]
fn an_unknown_spelling_is_refused_by_name() {
    let err = parse(Some("unknown_mode")).unwrap_err();
    assert!(err.contains("unsupported reduction 'unknown_mode'"));
    assert!(parse(Some("next_layer_mix")).is_ok());
    assert!(parse(Some("none")).is_ok());
    assert!(parse(None).is_ok());
}

#[test]
fn the_bind_refuses_what_the_target_cannot_honor() {
    let cfg = parse(Some("none")).unwrap();
    assert!(bind(&cfg, false).is_ok());
    let err = bind(&cfg, true).unwrap_err();
    assert!(err.contains("captures next_layer_mix, but drafter declares 'none'"));
}

#[test]
fn the_unread_module_is_disclosed_never_silent() {
    let mut cfg = parse(Some("none")).unwrap();
    cfg.unread_module_present = true;
    assert_eq!(load(&cfg).len(), 1); // the load says so
    assert_eq!(load(&parse(Some("none")).unwrap()).len(), 0);
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
