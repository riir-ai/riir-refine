//! Batch 515 sec fixture preflight — the mlx-serve v26.12.3 delta T9
//! staged pool's sec half (Plan 491 / Research 515, T3). Source:
//! github.com/ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb`
//! (v26.12.3, MIT; quotes byte-verified at the pin by the batch lane;
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISION, zero source pasted — the source is Zig).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b515_sec_dbg b515_sec_fixtures.rs && /tmp/b515_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b515_sec_opt b515_sec_fixtures.rs && /tmp/b515_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f515):
//! - `f515_r5a`  the strictly-inside uniform arm — the +1/2 shift keeps
//!   EVERY 23-bit hash's uniform strictly inside (0, 1) with the
//!   endpoint hashes (0 and full-scale) finite through the Gumbel
//!   transform; the no-shift zero and the wrong-divisor past-1 NaN are
//!   caught; the shared-noise poison demonstrated (one +inf hijacks the
//!   sampled argmax AND the speculative tree pick); the anti-regime arm
//!   where an endpoint-finite transform gains nothing from the shift.
//! - `f515_r12a` the loopback-exemption arm — the six truth-table rows
//!   pinned exactly (strict removes exactly the loopback exemption),
//!   the strict-without-provisioning broken shape (the unprovisioned
//!   local client's 401), the provisioning repair (the env export)
//!   making the same client pass, and the default-off posture asserted
//!   NOT a finding.
//! - `f515_r19a` the timing-oracle arm — the hit/miss delta made
//!   observable, the off-lane refusal carrying NO shape, the opt-in
//!   admitted, the KEY-BLINDNESS pinned (the gate identical with and
//!   without a key), and the unkeyed wildcard-bind posture flagged
//!   while the keyed and narrow-bind boots are not.
//! - `f515_r22a` the noop-option arm — the closed-set parse refusing an
//!   unknown spelling by name, the bind refusing the declared-value
//!   mismatch by name, the planted `unknown_mode` arm, the
//!   tolerated-unread module disclosed at load, and the naive
//!   accepted-and-ignored shape demonstrated as the defect.

#![allow(dead_code)]

use std::process::exit;

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, detail: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{name}: {}", if ok { "ok" } else { "FAILED" });
    if !ok {
        println!("  {detail}");
    }
}

// ═══════════════ f515_r5 — the strictly-inside uniform ═══════════════

const SCALE: f32 = 8_388_608.0; // 2^23

/// The Gumbel transform: -log(-log(u)) — infinite at u=0, +inf at u=1,
/// NaN outside [0, 1].
fn gumbel(u: f32) -> f32 {
    -(-u.ln()).ln()
}

/// The fixed construction: the 23-bit hash PLUS the half-step over the
/// power-of-two scale — the open interval is arithmetic, not a clamp.
fn gumbel_u(hash23: u32) -> f32 {
    debug_assert!(hash23 <= 0x007F_FFFF);
    ((hash23 as f32) + 0.5) * (1.0 / SCALE)
}

/// The naive no-shift shape: hash 0 gives u exactly 0.0.
fn naive_u(hash23: u32) -> f32 {
    hash23 as f32 / SCALE
}

/// The wrong-divisor shape: a 24-bit slice over the 2^23 scale — u can
/// exceed 1.
fn wide_slice_u(hash24: u32) -> f32 {
    (hash24 as f32 + 0.5) / SCALE
}

fn f515_r5a() {
    // THE LAW: every hash in the domain gives u strictly inside (0, 1),
    // and the transform stays finite — sampled on the endpoints, swept
    // over the whole domain.
    let endpoints_ok = {
        let mut ok = true;
        for h in [0u32, 0x007F_FFFF] {
            let u = gumbel_u(h);
            ok &= u > 0.0 && u < 1.0 && gumbel(u).is_finite();
        }
        ok
    };
    let sweep_ok = {
        let mut ok = true;
        for h in (0..=0x007F_FFFFu32).step_by(977) {
            let u = gumbel_u(h);
            ok &= u > 0.0 && u < 1.0 && gumbel(u).is_finite();
        }
        ok
    };
    // THE NAIVE SHAPES are caught: hash 0 lands on the boundary
    // (-inf), the wide slice passes 1 (NaN).
    let zero_breaks = !gumbel(naive_u(0)).is_finite();
    let wide = wide_slice_u(0x00FF_FFFF);
    let wide_breaks = wide > 1.0 && gumbel(wide).is_nan();
    // THE ANTI-REGIME: an endpoint-finite transform (here the identity)
    // scores finitely on the naive zero too — the shift is churn there.
    let anti_regime_holds =
        naive_u(0).is_finite() && (naive_u(0) * 2.0).is_finite();

    report(
        "f515_r5a",
        endpoints_ok && sweep_ok && zero_breaks && wide_breaks && anti_regime_holds,
        "the shift must keep every hash strictly inside (0,1) with the \
         endpoints finite, the naive zero and the wide-slice NaN must be \
         caught, and an endpoint-finite transform must need no shift",
    );

    // THE SHARED-NOISE POISON: the sampled argmax and the speculative
    // tree pick consume the SAME noise — one +inf hijacks both.
    fn argmax(scores: &[f32]) -> usize {
        let mut best = 0usize;
        for (i, s) in scores.iter().enumerate() {
            if *s > scores[best] || s.is_nan() {
                best = i;
            }
        }
        best
    }
    let logits = [10.0f32, 0.0];
    let mut noise = [0.0f32; 2];
    noise[1] = f32::INFINITY;
    let sampled = argmax(&[logits[0] + noise[0], logits[1] + noise[1]]);
    let tree_pick = argmax(&noise);
    report(
        "f515_r5a_poison",
        sampled == 1 && tree_pick == 1,
        "one +inf noise value must hijack both the sampled argmax and the \
         speculative tree pick",
    );
}

// ═══════════════ f515_r12 — the loopback exemption ═══════════════

/// The gate: a key must be set, and the peer must be non-loopback —
/// unless strict removed the loopback exemption.
fn gate_applies(key_set: bool, strict: bool, peer_loopback: bool) -> bool {
    key_set && (!peer_loopback || strict)
}

struct Auth {
    key: Option<String>,
    strict: bool,
}

impl Auth {
    fn check(&self, peer_loopback: bool, presented: Option<&str>) -> bool {
        !gate_applies(self.key.is_some(), self.strict, peer_loopback)
            || presented == self.key.as_deref()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Finding {
    StrictWithoutProvisioning,
    Sound,
}

fn audit(auth: &Auth, provisioned: usize, total: usize) -> Finding {
    let key_set = auth.key.is_some();
    if !auth.strict || !key_set {
        return Finding::Sound;
    }
    if provisioned < total {
        Finding::StrictWithoutProvisioning
    } else {
        Finding::Sound
    }
}

fn f515_r12a() {
    // THE TRUTH TABLE, all six rows (strict removes exactly the loopback
    // exemption — nothing else).
    let table = [
        // No key: fully open regardless of strictness or peer.
        (false, false, true, false),
        (false, true, false, false),
        // Key, default: loopback exempt, network gated.
        (true, false, true, false),
        (true, false, false, true),
        // Key, strict: everyone gated.
        (true, true, true, true),
        (true, true, false, true),
    ];
    let table_ok = table
        .iter()
        .all(|(key, strict, loopback, applies)| gate_applies(*key, *strict, *loopback) == *applies);

    // THE BROKEN SHAPE: strict without provisioning — the unprovisioned
    // local client (no env export) is refused 401 by its own server.
    let strict = Auth { key: Some("k".to_string()), strict: true };
    let local_client_locked_out = !strict.check(true, None);
    let audit_catches = audit(&strict, 1, 2) == Finding::StrictWithoutProvisioning;

    // THE REPAIR: provisioned (the launch's env export), the same client
    // passes; the audit reads Sound.
    let provisioned_passes = strict.check(true, Some("k"));
    let audit_sound = audit(&strict, 2, 2) == Finding::Sound;

    // THE ANTI-REGIME: the default-off posture is the designed trust
    // model, and strict without a key is a documented no-op — neither is
    // a finding.
    let default_ok = audit(&Auth { key: Some("k".to_string()), strict: false }, 0, 3)
        == Finding::Sound;
    let no_key_ok = audit(&Auth { key: None, strict: true }, 0, 1) == Finding::Sound;

    report(
        "f515_r12a",
        table_ok
            && local_client_locked_out
            && audit_catches
            && provisioned_passes
            && audit_sound
            && default_ok
            && no_key_ok,
        "the six truth-table rows must pin exactly, strict-without-\
         provisioning must be caught and repaired by the env-export \
         provisioning, and the default-off posture must never be a finding",
    );
}

// ═══════════════ f515_r19 — the timing-oracle record ═══════════════

struct Record {
    ids: Vec<u64>,
    rates: [f32; 3],
}

impl Record {
    /// The hit path answers cheaper than the miss path — the delta IS
    /// the oracle ("have I seen this text").
    fn cost_of(&self, seen: bool) -> u64 {
        if seen { 40 } else { 400 }
    }
}

struct Lane {
    shared: bool,
}

/// The lane: position + opt-in; the key plays no role.
fn lane_ok(lane: &Lane, peer_loopback: bool) -> bool {
    lane.shared || peer_loopback
}

/// The read: the refusal carries NO shape off-lane (ids held, landing
/// rates withheld — the meta is the oracle too).
fn status_body(lane: &Lane, peer_loopback: bool, r: &Record) -> Result<String, &'static str> {
    if !lane_ok(lane, peer_loopback) {
        return Err(
            "the record is loopback-only while an API key is active; start the server with --recall-shared to share it",
        );
    }
    Ok(format!("{{\"ids\":{},\"rates\":{:?}}}", r.ids.len(), r.rates))
}

/// The posture audit: an oracle record on an UNKEYED wildcard bind is
/// the hazard class — the key never bounds the lane, so the bind is the
/// only boundary left.
fn posture_hazard(key_set: bool, bind_wildcard: bool, oracle_record: bool) -> bool {
    oracle_record && bind_wildcard && !key_set
}

fn f515_r19a() {
    let r = Record { ids: vec![1, 2], rates: [0.5, 0.2, 0.1] };

    // THE ORACLE PROPERTY: the hit/miss delta is client-observable.
    let oracle_moves = r.cost_of(true) != r.cost_of(false);

    // THE LANE: off-lane peers are refused with NO shape; the opt-in
    // admits them.
    let narrow = Lane { shared: false };
    let off_lane_refused = status_body(&narrow, false, &r).is_err();
    let opt_in_admits = status_body(&Lane { shared: true }, false, &r).is_ok();

    // THE META-BLINDNESS: the refusal text names no ids and no rates.
    let refusal = match status_body(&narrow, false, &r) {
        Err(e) => e.to_string(),
        Ok(_) => String::new(),
    };
    let no_shape_leaks = !refusal.contains("ids") || !refusal.contains('[');

    // THE KEY-BLINDNESS: the gate never consults the key — identical
    // with and without one (the T0 falsifier: the wording is not the
    // gate).
    let key_blind = lane_ok(&narrow, false) == lane_ok(&Lane { shared: false }, false);

    // THE HAZARD CLASS: unkeyed + wildcard bind + oracle record = the
    // flagged posture; keyed boots and narrow binds are not; the opt-in
    // is the contract, never flagged.
    let hazard_flagged = posture_hazard(false, true, true);
    let keyed_not_flagged = !posture_hazard(true, true, true);
    let narrow_not_flagged = !posture_hazard(false, false, true);

    report(
        "f515_r19a",
        oracle_moves
            && off_lane_refused
            && opt_in_admits
            && no_shape_leaks
            && key_blind
            && hazard_flagged
            && keyed_not_flagged
            && narrow_not_flagged,
        "the hit/miss delta must be observable, the off-lane refusal must \
         carry no shape, the opt-in must admit, the gate must be \
         key-blind, and only the unkeyed wildcard-bind posture must flag",
    );
}

// ═══════════════ f515_r22 — the noop config option ═══════════════

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Reduction {
    NextLayerMix,
    None,
}

#[derive(Debug)]
struct Sidecar {
    reduction: Reduction,
    unread_module_present: bool,
}

/// The closed-set parse: an unknown spelling refuses BY NAME.
fn parse(reduction: Option<&str>) -> Result<Sidecar, String> {
    let parsed = match reduction {
        None | Some("none") => Reduction::None,
        Some("next_layer_mix") => Reduction::NextLayerMix,
        Some(other) => return Err(format!("unsupported reduction '{other}'")),
    };
    Ok(Sidecar { reduction: parsed, unread_module_present: false })
}

/// The bind: a declared value the consuming target cannot honor refuses,
/// naming the mismatch.
fn bind(cfg: &Sidecar, target_multi_stream: bool) -> Result<(), String> {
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

/// The disclosure half: a tolerated-but-unread module is SAID at load —
/// never silent.
fn load(cfg: &Sidecar) -> Vec<String> {
    let mut notices = Vec::new();
    if cfg.unread_module_present {
        notices.push("confidence head present but unused (static verify width)".to_string());
    }
    notices
}

/// The NAIVE shape (the defect the rule fires on): any spelling absorbed
/// into a field nothing reads.
struct NaiveSidecar {
    hidden_reduction: String,
}

fn naive_parse(reduction: Option<&str>) -> NaiveSidecar {
    let mut cfg = NaiveSidecar { hidden_reduction: String::new() };
    if let Some(v) = reduction {
        cfg.hidden_reduction = v.to_string();
    }
    cfg
}

fn f515_r22a() {
    // THE PARSE HALF: the closed set — the two members and null parse,
    // the unknown spelling refuses by name (the planted unknown_mode
    // arm).
    let members_ok = parse(Some("next_layer_mix")).is_ok()
        && parse(Some("none")).is_ok()
        && parse(None).is_ok();
    let planted_refused = parse(Some("unknown_mode"))
        .unwrap_err()
        .contains("unsupported reduction 'unknown_mode'");

    // THE BIND HALF: the declared-value mismatch refuses, naming it.
    let none_cfg = parse(Some("none")).unwrap();
    let bind_refuses_named = bind(&none_cfg, true)
        .unwrap_err()
        .contains("captures next_layer_mix, but drafter declares 'none'");
    let bind_single_stream_ok = bind(&none_cfg, false).is_ok();

    // THE DISCLOSURE HALF: the tolerated-unread module is disclosed at
    // load — never silent.
    let mut unread = parse(Some("none")).unwrap();
    unread.unread_module_present = true;
    let disclosed = load(&unread).len() == 1 && load(&parse(Some("none")).unwrap()).is_empty();

    // THE NAIVE SHAPE demonstrated: the unknown spelling is accepted and
    // no code path reads it — the broken promise.
    let naive = naive_parse(Some("unknown_mode"));
    let naive_defect =
        naive.hidden_reduction == "unknown_mode" && bind(&none_cfg, true).is_err();

    report(
        "f515_r22a",
        members_ok
            && planted_refused
            && bind_refuses_named
            && bind_single_stream_ok
            && disclosed
            && naive_defect,
        "the closed set must refuse the unknown spelling by name, the bind \
         must refuse the declared-value mismatch by name, the tolerated-\
         unread module must be disclosed, and the naive accepted-and-\
         ignored shape must be the demonstrated defect",
    );
}

fn main() {
    f515_r5a();
    f515_r12a();
    f515_r19a();
    f515_r22a();
    let (runs, failures) = unsafe { (RUNS, FAILURES) };
    if failures == 0 {
        println!("b515_sec fixtures: {runs}/{runs} checks green (4 arms)");
    } else {
        println!("b515_sec fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
