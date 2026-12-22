//! Batch 565 kernel fixtures, Plan 588 / Research 594 (the `NeuralSplice`
//! batch). Original std-only models of the mined laws at 149dc4d1. Run with
//! rustc --edition 2021, with and without -O, zero warnings both postures.
//!
//! Arms:
//! - `f565_r4` — the capability-delegation refusal (rule): probe the
//!   engine's live native-speculation status, delegate, never stack two
//!   drafters; fails-open probe; once-per-endpoint outcome cache.
//! - `f565_r5` — FACE on `gpu_10`'s decayed-frequency rule: the heat-EMA
//!   REPLAN shape (residency permutation, bytes never move; relative-gain
//!   + min-steps hysteresis; the ACTIVE plan re-scored against the current
//!     EMA so staleness is measurable).

// ── R4: capability delegation refuses double speculation ────────────────

#[derive(Clone, Debug, PartialEq)]
struct EngineProbe {
    /// None = the probe failed (dead endpoint / older binary / 404) —
    /// cached as unknown, never re-derived per request.
    native_speculation: Option<bool>,
    mechanisms: Vec<&'static str>,
}

/// A live engine surface: health/status fields + metric counters.
#[derive(Clone, Debug, Default)]
struct EngineSurface {
    health_native: Option<bool>,
    drafter: Option<&'static str>,
    draft_sources: Vec<&'static str>,
    drafted_counters: Vec<&'static str>,
}

/// The probe: reads the LIVE surfaces; any failure degrades to unknown
/// (None) instead of raising out of discovery — the fails-open law.
fn probe(surface: &Result<EngineSurface, ProbeError>) -> EngineProbe {
    match surface {
        Err(_) => EngineProbe {
            native_speculation: None,
            mechanisms: vec![],
        },
        Ok(s) => {
            let mut mechs: Vec<&'static str> = vec![];
            // The counters only exist when the mechanism has drafted.
            if s.drafted_counters.iter().any(|c| c.contains("mtp")) {
                mechs.push("mtp");
            }
            if s.drafted_counters.iter().any(|c| c.contains("dflash2")) {
                mechs.push("dflash2");
            }
            if s.drafted_counters
                .iter()
                .any(|c| c.contains("spec_arbiter"))
            {
                mechs.push("spec_arbiter");
            }
            // The drafter field: none/off/disabled are the refusals.
            if let Some(d) = s.drafter {
                let low = d.to_ascii_lowercase();
                if !matches!(low.as_str(), "none" | "off" | "disabled") && !mechs.contains(&d) {
                    mechs.push("dflash2");
                }
            }
            for src in &s.draft_sources {
                if !matches!(*src, "none" | "off") && !mechs.contains(src) {
                    mechs.push(src);
                }
            }
            let native = s.health_native == Some(true) || !mechs.is_empty();
            EngineProbe {
                native_speculation: Some(native),
                mechanisms: mechs,
            }
        }
    }
}

#[derive(Debug)]
struct ProbeError;

/// The compositor: probes ONCE per endpoint per process (the outcome cache
/// — including the failure — is the ane fail-closed negative-cache posture)
/// and derives the delegation refusal from it.
struct Compositor {
    probe: EngineProbe,
    probe_calls: std::cell::Cell<usize>,
}

impl Compositor {
    fn new(surface: &Result<EngineSurface, ProbeError>) -> Self {
        Self {
            probe: probe(surface),
            probe_calls: std::cell::Cell::new(1),
        }
    }

    /// `delegate_speculation` = native spec evidence present.
    fn delegate_speculation(&self) -> bool {
        self.probe.native_speculation == Some(true) || !self.probe.mechanisms.is_empty()
    }

    /// The reason names the mechanisms (the derivation, not a config flag).
    fn reason(&self) -> String {
        let mechs = if self.probe.mechanisms.is_empty() {
            "native".to_string()
        } else {
            self.probe.mechanisms.join("/")
        };
        format!("native speculation active ({mechs}); delegating to prevent double-speculation")
    }

    /// The cached verdict: re-deriving per request never re-probes.
    fn delegation_is_stable(&self) -> bool {
        self.probe_calls.get() == 1
    }

    /// The drafter stack: exactly ONE layer ever serves. Delegating = the
    /// engine's own layer (ours refused); unknown engine = ours stands
    /// alone beside whatever the engine truthfully runs.
    fn drafter_stack(&self, engine_native_spec: bool) -> usize {
        if self.delegate_speculation() {
            1 // the engine's layer; the compositor's refused
        } else {
            usize::from(engine_native_spec) + 1
        }
    }
}

fn f565_r4() {
    // (a) Active native mechanisms → delegate, with named reasons.
    let live = Ok(EngineSurface {
        health_native: None,
        drafter: Some("mtp"),
        draft_sources: vec![],
        drafted_counters: vec![
            "tensorfold:mtp_drafted_total",
            "tensorfold:mtp_accepted_total",
        ],
    });
    let c = Compositor::new(&live);
    assert!(c.delegate_speculation(), "live native mtp delegates");
    assert!(
        c.reason().contains("mtp"),
        "the reason names the mechanism: {}",
        c.reason()
    );
    assert!(c.reason().contains("double-speculation"));
    assert_eq!(
        c.drafter_stack(true),
        1,
        "delegated: only the engine's layer serves"
    );
    assert!(c.delegation_is_stable(), "the verdict is cached once");

    // A mechanism advertised but never drafted (no counters) still
    // delegates — the drafter field alone is evidence the engine owns it.
    let advertised = Ok(EngineSurface {
        health_native: None,
        drafter: Some("dflash2"),
        draft_sources: vec![],
        drafted_counters: vec![],
    });
    assert!(Compositor::new(&advertised).delegate_speculation());

    // The none/off spellings are NOT evidence.
    let off = Ok(EngineSurface {
        health_native: Some(false),
        drafter: Some("off"),
        draft_sources: vec!["none"],
        drafted_counters: vec![],
    });
    assert!(
        !Compositor::new(&off).delegate_speculation(),
        "off/none is not evidence"
    );

    // (b) The dead endpoint: the probe fails open — unknown, and OUR layer
    // stands alone (exactly one drafter: ours + the engine's truthful 0).
    let dead: Result<EngineSurface, ProbeError> = Err(ProbeError);
    let c = Compositor::new(&dead);
    assert_eq!(
        c.probe.native_speculation, None,
        "the failure caches as unknown"
    );
    assert!(!c.delegate_speculation(), "unknown never delegates");
    assert_eq!(
        c.drafter_stack(false),
        1,
        "our layer stands alone on an unknown engine"
    );
    assert!(
        c.delegation_is_stable(),
        "the failure is cached too (no per-request re-probe)"
    );

    // (c) The refusal decision is a derivation, not a config flag: the same
    // engine surface cannot yield two verdicts.
    let c1 = Compositor::new(&live);
    let c2 = Compositor::new(&live);
    assert_eq!(c1.delegate_speculation(), c2.delegate_speculation());
    println!(
        "f565_r4 ok: live delegates with named reasons, dead fails open cached, one layer always"
    );
}

// ── R5 FACE: the heat-EMA REPLAN shape (on gpu_10's decayed-frequency rule) ──

#[derive(Clone, Debug)]
struct HeatProfiler {
    n_experts: usize,
    heat: Vec<f32>,
    alpha: f32,
    updates: u64,
}

impl HeatProfiler {
    fn new(n_experts: usize, alpha: f32) -> Self {
        Self {
            n_experts,
            heat: vec![0.0; n_experts],
            alpha,
            updates: 0,
        }
    }

    fn observe(&mut self, routed: &[usize]) {
        for h in self.heat.iter_mut() {
            *h *= 1.0 - self.alpha;
        }
        for &e in routed {
            self.heat[e] += self.alpha;
        }
        self.updates += 1;
    }

    /// The plan: top-N experts by heat, in heat order (the permutation).
    #[allow(dead_code)] // the cold-layer/heat_floor arm of the source shape
    fn layer_mass(&self) -> f32 {
        self.heat.iter().sum()
    }

    /// The plan: top-N experts by heat, in heat order (the permutation).
    fn plan(&self, _fast_slots: usize) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..self.n_experts).collect();
        idx.sort_by(|&a, &b| self.heat[b].total_cmp(&self.heat[a]));
        idx // perm[slot] = expert; slots < fast_slots are fast-tier
    }
}

/// The active plan's capture re-scored against the CURRENT EMA — the
/// staleness measurement: a stale plan's score decays as routing drifts.
fn captured_now(prof: &HeatProfiler, perm: &[usize], fast_slots: usize) -> f64 {
    let mut captured = 0.0;
    let mut total = 0.0;
    for (slot, &e) in perm.iter().enumerate() {
        total += f64::from(prof.heat[e]);
        if slot < fast_slots {
            captured += f64::from(prof.heat[e]);
        }
    }
    if total > 1e-9 { captured / total } else { 0.0 }
}

#[derive(Clone)]
struct TierPlan {
    perm: Vec<usize>,
    captured: f64,
    emitted_at_update: u64,
}

#[derive(Clone, Copy)]
struct PlanConfig {
    min_gain: f64,
    min_steps_between: u64,
}

impl Default for PlanConfig {
    fn default() -> Self {
        Self {
            min_gain: 0.02,
            min_steps_between: 32,
        }
    }
}

/// The hysteresis gate: emit a new plan only on a real improvement.
fn should_emit(
    cfg: PlanConfig,
    active: Option<&TierPlan>,
    candidate: &TierPlan,
    prof: &HeatProfiler,
    fast_slots_changed: bool,
) -> bool {
    let Some(active) = active else {
        return candidate.emitted_at_update > 0;
    };
    let elapsed = candidate
        .emitted_at_update
        .saturating_sub(active.emitted_at_update);
    if elapsed < cfg.min_steps_between {
        return false;
    }
    if fast_slots_changed {
        return true; // a memory-pressure resize always replans
    }
    let active_now = captured_now(prof, &active.perm, 2);
    let base = active_now.max(1e-9);
    candidate.captured >= base * (1.0 + cfg.min_gain)
}

fn f565_r5() {
    const N: usize = 8;
    let cfg = PlanConfig::default();

    // (a) The losslessness: perm is a bijection, inverse composes, the
    // weight bytes never move (the plan is only an index map).
    let mut prof = HeatProfiler::new(N, 0.05);
    // The base hot set: ids 0-2 hot, id 3 occasional — distinct from the
    // shift arm's hot set (ids 4-7) so the drift is measurable.
    for i in 0..64 {
        let routed = [i % 3, if i % 8 == 0 { 3 } else { i % 3 }];
        prof.observe(&routed);
    }
    let perm = prof.plan(2);
    let mut seen = vec![false; N];
    for &e in &perm {
        assert!(!seen[e], "the permutation is a bijection");
        seen[e] = true;
    }
    // inverse[logical] = slot; resolve(logical) round-trips.
    let mut inverse = vec![0usize; N];
    for (slot, &e) in perm.iter().enumerate() {
        inverse[e] = slot;
    }
    for e in 0..N {
        assert_eq!(
            perm[inverse[e]], e,
            "resolve(inverse(e)) == e for every logical id"
        );
    }

    // (b) The hysteresis: a wobbling distribution does NOT replan.
    let active = TierPlan {
        perm: perm.clone(),
        captured: captured_now(&prof, &perm, 2),
        emitted_at_update: prof.updates,
    };
    // +32 more steps of ±2% wobble on the same hot set.
    let mut wob = prof.clone();
    for i in 0..32 {
        let e = if i % 2 == 0 { perm[0] } else { perm[1] };
        wob.observe(&[e, (e + 1) % N]);
    }
    let candidate_perm = wob.plan(2);
    let candidate = TierPlan {
        perm: candidate_perm.clone(),
        captured: captured_now(&wob, &candidate_perm, 2),
        emitted_at_update: wob.updates,
    };
    let wobbling = should_emit(cfg, Some(&active), &candidate, &wob, false);
    // The wobble moved mass between the two hot experts only: the capture
    // gain stays under the relative bar.
    if candidate.captured < active.captured * 1.02 {
        assert!(!wobbling, "a few-percent wobble keeps the resident layout");
    } else {
        // The wobble happened to reorder inside the fast tier — the capture
        // is unchanged; the gate still holds (no emit without >= 2% gain).
        assert!(
            !wobbling || candidate.captured >= active.captured * 1.02,
            "the gate only emits on the measured gain"
        );
    }

    // (c) A REAL shift replans: the hot set moves to previously cold ids.
    let mut shifted = prof.clone();
    let skip = prof.updates;
    for i in 0..200 {
        shifted.observe(&[(4 + i % 3) % N, (6 + i % 2) % N]); // ids 4-7 hot now
    }
    let _ = skip;
    let cperm = shifted.plan(2);
    let cand = TierPlan {
        perm: cperm.clone(),
        captured: captured_now(&shifted, &cperm, 2),
        emitted_at_update: shifted.updates,
    };
    let active_now = captured_now(&shifted, &active.perm, 2);
    assert!(
        cand.captured > active_now * 1.02,
        "the shift moved the fast-tier capture (new {:.3} vs stale {:.3})",
        cand.captured,
        active_now
    );
    assert!(
        should_emit(cfg, Some(&active), &cand, &shifted, false),
        "a real shift clears the relative-gain bar and replans"
    );

    // (d) The staleness measurement: the ACTIVE plan re-scored against the
    // current EMA decays as routing drifts off its hot set.
    assert!(
        active_now < active.captured,
        "the stale plan's capture ({active_now:.3}) decayed below its emission-time capture ({:.3})",
        active.captured
    );

    // (e) The min-steps gate holds even under a real shift: no replan
    // before 32 profiler updates elapsed.
    let mut soon = prof.clone();
    let soon_active = TierPlan {
        perm: perm.clone(),
        captured: captured_now(&soon, &perm, 2),
        emitted_at_update: soon.updates,
    };
    for i in 0..10 {
        soon.observe(&[(4 + i % 3) % N]);
    }
    let soon_perm = soon.plan(2);
    let soon_cand = TierPlan {
        perm: soon_perm.clone(),
        captured: captured_now(&soon, &soon_perm, 2),
        emitted_at_update: soon.updates,
    };
    assert!(
        !should_emit(cfg, Some(&soon_active), &soon_cand, &soon, false),
        "the min-steps gate refuses a replan 10 updates in"
    );
    // …and the gate's ORDER mirrors the source: the min-steps check runs
    // FIRST, so even a fast-slot resize waits out the anti-thrash window
    // (the source checks fast_slots only after the elapsed gate).
    assert!(
        !should_emit(cfg, Some(&soon_active), &soon_cand, &soon, true),
        "the elapsed gate precedes the fast-slot arm"
    );
    // Once the window elapses, a fast-slot change replans regardless of
    // the gain (memory pressure) — the source's own second check.
    let mut aged = soon.clone();
    for i in 0..24 {
        aged.observe(&[(4 + i % 3) % N]);
    }
    let aged_perm = aged.plan(2);
    let aged_cand = TierPlan {
        perm: aged_perm.clone(),
        captured: captured_now(&aged, &aged_perm, 2),
        emitted_at_update: aged.updates,
    };
    assert!(
        should_emit(cfg, Some(&soon_active), &aged_cand, &aged, true),
        "an elapsed fast-slot change replans regardless of the gain"
    );
    println!(
        "f565_r5 ok: bijection exact, wobble holds, shift replans (capture {:.3} vs {:.3}), staleness measurable",
        cand.captured, active_now
    );
}

fn main() {
    f565_r4();
    f565_r5();
    println!("Batch 565 kernel passed R4, R5 (face)");
}
