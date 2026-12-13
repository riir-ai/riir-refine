//! Batch 490 — the Tsuki `kernel_opt` half (Plan 469 / Research 502). ONE
//! rule, `frozen-reference-routing-for-training-side-probes` (category D —
//! Dispatch, the training-side probe lane), from `raspy135/Tsuki` @
//! `30ff7feae401f88439d5949af16921a6f3725ff6` (MIT, tip == pin verified at
//! the batch T0 re-clone 2026-12-11 — the verdict's pin unmoved, two-pin
//! diff EMPTY). The mineable surface is host orchestration only (the CUDA
//! tap/VJP kernels live in sibling smalltide — disclosed). Faces: R4
//! (f32-side-branch eval fidelity) rides `entries_gpu_04`'s side-branch
//! family count-neutral.
//!
//! NOTHING INVENTED: the quote read at the pinned clone this session
//! (dream.rs:617-621 + the --route-ab A/B body dream.rs:2618+; the
//! Phase-0b residue reads). ORIGINAL fixture: `b490_fixtures.rs`.
//!
//! Fixture: `../kernel_opt/fixtures/b490_fixtures.rs` (standalone-compiled
//! AND executed at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

// Data table, not logic — the one rule's inline A/B fixture strings push
// entries() past the too_many_lines ceiling (issue 284; the corpus house
// shape, 189 sibling files carry the same allow).
#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- dispatch: a training-side probe replaying a FROZEN reference
        // route, so the probe measures systematic drift, never routing
        // avalanche jitter. --
        KernelRule {
            rule_id: "frozen-reference-routing-for-training-side-probes".to_string(),
            gpu_concept: "MECHANISM (frozen-route linearization; category D — Dispatch, the training-side probe lane): a measurement probe or guard pass run on top of a training update must REPLAY the reference pass's discrete routing decisions (the Top-8 expert sets, the quantizer's per-block code choices — any argmax-shaped discrete selection) instead of re-rolling them live, so the measured delta is the systematic drift of the update and not the scale-independent routing-avalanche jitter that a re-rolled route injects at every perturbed position. THE SOURCE (raspy135/Tsuki @ 30ff7feae401f88439d5949af16921a6f3725ff6, MIT, tip == pin at the T0 re-clone; body verbatim at the pin): src/dream.rs:617-619 'Frozen-route linearization: probes and the KL guard replay the reference pass's Top-8 expert sets, so the forward pass is smooth in the update and the measured KL is the systematic drift rather than the scale-independent routing-avalanche jitter (see `--route-ab`).' — the route source is a tri-state knob (`frozen` | `live` | `auto`, dream.rs:620-624, `auto` defaulting frozen except the coda-only lane) so the probe posture is DECLARED, never ambient; the record-then-replay mechanism is `set_dream_route_record(true)` + the recorded Top-8 sets (dream.rs:2637-2640, the live pass records routes to COUNT Top-8 set flips while the frozen pass replays them). THE PRE-REGISTERED A/B IS THE DIAGNOSTIC CONTRACT (dream.rs:2618-2626 verbatim): 'OPTIONAL CONTROLLED A/B (`--route-ab`): live Top-8 routing vs frozen expert sets, on the SAME adapter and the SAME Canary inputs, across three decades of step size. A smooth (systematic) response has KL ~ scale^2; a routing avalanche has KL independent of scale.' — the frozen arm makes KL ~ scale² READABLE; under live routing the KL floor is set by the avalanche, independent of the update size, and a small-update diagnostic reads pure noise. THE MECHANISM IS TWO PASSES, NOT A FLAG: the reference pass RECORDS its discrete selections; every probe/guard pass REPLAYS them; the count of set-flips between the live pass and the frozen baseline is itself the avalanche metric (flip_sum). ADJUDICATIONS (in-rule, T1.1 dedup at landing HEAD — vocabularies frozen.?route|route.?lineariz, routing.?avalanche|route.*jitter, Top.?8.*expert.*set|expert.*set.*replay): ZERO corpus owners on the training-side probe axis (the b412 fixture's `frozen.route(4)` is a method call in a test fixture, not the concept; the frozen.route grep read); `a8-activation-route-stability-guard` (gpu_18, B105) is the SERVE-SIDE cousin — same token, different plane: B105 re-runs the full dispatch after an operand-class downgrade to keep SERVING activations stable; THIS keeps TRAINING-SIDE MEASUREMENTS smooth under an update — compose-cite both directions, never merge (an update-perturbed probe is not an operand downgrade); the route-retirement/construction families (gpu_103 route retirement, gpu_168 route-bound-at-construction) own the serving router's LIFECYCLE — a frozen reference route for measurement is neither; `topk-before-softmax-renorm-identity` (gpu_183) owns the top-k arithmetic identity — the selection HERE is replayed, not recomputed. THE MEASUREMENT-HONESTY SIBLING: gpu-bench-input-values-power-throttling (entries_106) owns the input-VALUES axis of a lying bench; THIS owns the ROUTE axis — a probe whose discrete selections re-roll between arms measures the re-roll, not the update; both are 'pin the uncontrolled axis before claiming a delta'. REGIME: training-side probes, KL guards, drift meters, attribution taps — any measurement pass stacked on a model whose forward makes argmax-shaped discrete selections (MoE Top-8 routing, quantizer code selection, draft-tree picks); A/B cells across update scales. ANTI-REGIME: serving inference (the live route IS the product there — freezing it would serve stale routing; B105's plane); probes over a continuous-only forward (no discrete selections to freeze — nothing to replay); the reference route recorded on a DIFFERENT adapter than the probe runs (the route is adapter-conditioned — replay across an adapter change measures nothing); a probe needing the LIVE route's actual compute (the live arm exists in the tri-state — declare it, never half-freeze). GRADE: NotBenchable-by-domain — the win metric is measurement VALIDITY (KL ~ scale² vs KL-overflowed-by-avalanche), a diagnostic property no latency validator hosts; the fixture prices the DECISION shape: the frozen arm's KL tracks scale² while the live arm's KL saturates on the same synthetic routing-avalanche model, plus the flip-count axis and the tri-state declaration. Fixture: fixtures/b490_fixtures.rs f490_r3a-c. Plan 469 / Research 502 R3 (verdict round-2 AGREE; gpu_18 the serve-side cousin cited in-rule). Batch 490 / Plan 469 / Research 502.".to_string(),
            ref_shape: r#"// ref_shape: the probe re-rolls the routing at every perturbed
// position — the KL it measures mixes the update's drift with the
// avalanche the re-roll injects, so a small update reads as noise.

// ---- inline A/B helpers (self-contained: the arm compiles standalone
// under `rustc --edition 2021 --test`; the semantics mirror
// b490_fixtures.rs's working f490_r3 model — Top-8 over 16 experts,
// one avalanche unit per flipped slot, scale-independent) ----
const EXPERTS: usize = 16;
const TOPK: usize = 8;
/// one avalanche unit per flipped slot — INDEPENDENT of the update
/// scale (that independence is the whole defect).
const AVALANCHE_UNIT: f64 = 0.8;

/// the probe's canary inputs: the reference logits the forward serves
/// against, one per probe position.
struct Batch {
    ref_logits: Vec<f64>,
}

/// the source's tri-state route posture (frozen | live | auto) —
/// declared, never ambient; this arm always drives Live.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RouteMode {
    Frozen,
    Live,
    Auto,
}

#[derive(Clone)]
struct Model {
    /// router scores per expert (the "weights" side of the update)
    base: [f64; EXPERTS],
    /// the update's per-expert drift direction (apply_update moves base)
    drift: [f64; EXPERTS],
    /// the reference pass's Top-8 sets — recorded once, before any
    /// update, and never moved by one
    recorded_top8: [usize; TOPK],
    /// the scale of the most recent apply_update (0.0 = pristine)
    update_scale: f64,
}

impl Model {
    fn new(base: [f64; EXPERTS], drift: [f64; EXPERTS]) -> Self {
        let mut m = Model {
            base,
            drift,
            recorded_top8: [0; TOPK],
            update_scale: 0.0,
        };
        m.recorded_top8 = m.top8(); // the reference pass, pre-update
        m
    }
    fn apply_update(&mut self, scale: f64) {
        self.update_scale = scale;
        for e in 0..EXPERTS {
            self.base[e] += scale * self.drift[e];
        }
    }
    /// The Top-8 selection over the CURRENT scores; ties to the LOWEST
    /// index (the pinned strict tie rule).
    fn top8(&self) -> [usize; TOPK] {
        let mut idx: Vec<usize> = (0..EXPERTS).collect();
        idx.sort_by(|a, b| {
            self.base[*b]
                .partial_cmp(&self.base[*a])
                .unwrap()
                .then(a.cmp(b))
        });
        let mut out = [0; TOPK];
        out.copy_from_slice(&idx[..TOPK]);
        out
    }
    /// The forward re-rolls the selection LIVE at every layer (this is
    /// the ref posture — there is no recorded route to consult): the
    /// systematic drift is quadratic in the update, and every flipped
    /// slot injects one avalanche offset INDEPENDENT of scale.
    fn forward(&self, canary: &Batch, _mode: RouteMode) -> Vec<f64> {
        let live = self.top8();
        let flips = (0..TOPK)
            .filter(|k| self.recorded_top8[*k] != live[*k])
            .count() as u32;
        let served_drift: f64 = live.iter().map(|&e| self.drift[e]).sum();
        let systematic = (served_drift * self.update_scale).powi(2);
        let avalanche = AVALANCHE_UNIT * flips as f64;
        canary
            .ref_logits
            .iter()
            .map(|&l| l + systematic + avalanche)
            .collect()
    }
}

/// the L1 distance standing in for the KL guard's read
fn kl(ref_logits: &[f64], logits: &[f64]) -> f64 {
    ref_logits
        .iter()
        .zip(logits.iter())
        .map(|(p, r)| (p - r).abs())
        .sum()
}

fn probe_kl_live(model: &Model, ref_logits: &[f64], scale: f64,
                 canary: &Batch) -> f64 {
    let mut perturbed = model.clone();
    perturbed.apply_update(scale);
    // the forward re-runs its Top-8 selection LIVE at every layer:
    let logits = perturbed.forward(canary, RouteMode::Live);
    kl(ref_logits, &logits) //avalanche-dominated at small scale
}

#[test]
fn avalanche_drowns_a_small_update() {
    // Experts 7/8 sit 1.2e-5 apart at the Top-8 cut (the boundary
    // regime the frozen replay exists for): the drift swaps them at
    // ANY nonzero scale, so both probe scales flip exactly one slot.
    let m = Model::new(
        [5.0, 4.5, 4.0, 3.5, 3.0, 2.5, 2.0, 1.000012, 1.000000, 0.9,
         0.8, 0.7, 0.6, 0.5, 0.4, 0.3],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.5, 0.5, 0.0, 0.0, 0.0,
         0.0, 0.0, 0.0, 0.0],
    );
    let ref_logits = vec![1.0, 0.9, 0.8, 0.7];
    let canary = Batch { ref_logits: ref_logits.clone() };
    let kl_small = probe_kl_live(&m, &ref_logits, 0.0003, &canary);
    let kl_big = probe_kl_live(&m, &ref_logits, 0.3, &canary);
    // the avalanche floor: the small update's KL is NOT smaller
    // than the big one's — the measurement carries no signal.
    assert!(kl_small > 0.5 * kl_big, "avalanche floor: the
        small-update KL cannot shrink below the re-roll noise");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the reference pass RECORDS its Top-8 sets once; the
// probe REPLAYS them — the measured KL is the systematic drift and
// reads scale² across the same decades.

// ---- inline A/B helpers (self-contained: the arm compiles standalone
// under `rustc --edition 2021 --test`; the semantics mirror
// b490_fixtures.rs's working f490_r3 model — the same helper shapes the
// ref arm carries, so the pair's `use super::*` glob is cleanly
// shadowed) ----
const EXPERTS: usize = 16;
const TOPK: usize = 8;

/// the probe's canary inputs: the reference logits the forward serves
/// against, one per probe position.
struct Batch {
    ref_logits: Vec<f64>,
}

#[derive(Clone)]
struct Model {
    /// router scores per expert (the "weights" side of the update)
    base: [f64; EXPERTS],
    /// the update's per-expert drift direction (apply_update moves base)
    drift: [f64; EXPERTS],
    /// the reference pass's Top-8 sets — recorded once, before any
    /// update, and never moved by one
    recorded_top8: [usize; TOPK],
    /// the scale of the most recent apply_update (0.0 = pristine)
    update_scale: f64,
}

impl Model {
    fn new(base: [f64; EXPERTS], drift: [f64; EXPERTS]) -> Self {
        let mut m = Model {
            base,
            drift,
            recorded_top8: [0; TOPK],
            update_scale: 0.0,
        };
        m.recorded_top8 = m.top8(); // the reference pass, pre-update
        m
    }
    fn apply_update(&mut self, scale: f64) {
        self.update_scale = scale;
        for e in 0..EXPERTS {
            self.base[e] += scale * self.drift[e];
        }
    }
    /// The Top-8 selection over the CURRENT scores; ties to the LOWEST
    /// index (the pinned strict tie rule).
    fn top8(&self) -> [usize; TOPK] {
        let mut idx: Vec<usize> = (0..EXPERTS).collect();
        idx.sort_by(|a, b| {
            self.base[*b]
                .partial_cmp(&self.base[*a])
                .unwrap()
                .then(a.cmp(b))
        });
        let mut out = [0; TOPK];
        out.copy_from_slice(&idx[..TOPK]);
        out
    }
    /// The forward REPLAYS the recorded route (this is the opt posture):
    /// the served sets are the recorded ones, so the systematic drift is
    /// the only term — no re-roll, no avalanche offset.
    fn forward_with_routes(&self, canary: &Batch, routes: &FrozenRoutes) -> Vec<f64> {
        routes
            .top8
            .iter()
            .zip(canary.ref_logits.iter())
            .map(|(set, &l)| {
                let served_drift: f64 =
                    set.iter().map(|&e| self.drift[e as usize]).sum();
                l + (served_drift * self.update_scale).powi(2)
            })
            .collect()
    }
}

/// the reference sets, recorded ONCE from the pristine model — one set
/// per probe position
fn record_routes(model: &Model, canary: &Batch) -> FrozenRoutes {
    let set: [u32; TOPK] = model.recorded_top8.map(|e| e as u32);
    FrozenRoutes {
        top8: vec![set; canary.ref_logits.len()],
    }
}

/// the L1 distance standing in for the KL guard's read
fn kl(ref_logits: &[f64], logits: &[f64]) -> f64 {
    ref_logits
        .iter()
        .zip(logits.iter())
        .map(|(p, r)| (p - r).abs())
        .sum()
}

#[derive(Clone)]
struct FrozenRoutes {
    top8: Vec<[u32; TOPK]>, // per probe position, the reference sets
}

fn probe_kl_frozen(model: &Model, ref_logits: &[f64], scale: f64,
                   canary: &Batch, routes: &FrozenRoutes) -> f64 {
    let mut perturbed = model.clone();
    perturbed.apply_update(scale);
    // replay the REFERENCE route at every layer (the record pass ran
    // once, before any update; the count of live-vs-frozen set flips
    // is itself the avalanche metric, not the KL's).
    let logits = perturbed.forward_with_routes(canary, routes);
    kl(ref_logits, &logits)
}

#[test]
fn frozen_route_reads_scale_squared() {
    let m = Model::new(
        [5.0, 4.5, 4.0, 3.5, 3.0, 2.5, 2.0, 1.000012, 1.000000, 0.9,
         0.8, 0.7, 0.6, 0.5, 0.4, 0.3],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.5, 0.5, 0.0, 0.0, 0.0,
         0.0, 0.0, 0.0, 0.0],
    );
    let ref_logits = vec![1.0, 0.9, 0.8, 0.7];
    let canary = Batch { ref_logits: ref_logits.clone() };
    let routes = record_routes(&m, &canary); // ONE record pass
    let kl_a = probe_kl_frozen(&m, &ref_logits, 0.0003, &canary, &routes);
    let kl_b = probe_kl_frozen(&m, &ref_logits, 0.3, &canary, &routes);
    // systematic drift: KL ~ scale^2 across three decades of scale —
    // 0.0003 -> 0.3 is 1000x, so KL grows ~10^6x and the small arm
    // sits far BELOW the big one (the drift signal is readable).
    assert!(kl_a * 1e6 < kl_b * 1e3, "KL tracks scale^2 under the
        frozen route; the avalanche is gone from the measurement");
}
"#.to_string(),
        },
    ]
}
