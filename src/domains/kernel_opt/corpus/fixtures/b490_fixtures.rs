//! Batch 490 `kernel_opt` fixture preflight — the Tsuki `kernel_opt` half
//! (Plan 469 / Research 502, R3 `frozen-reference-routing-for-training-side-
//! probes`). Source: raspy135/Tsuki @ `30ff7fea` (MIT, tip == pin at the T0
//! re-clone). ORIGINAL MODELS ONLY — the diagnostic re-authored as a
//! neutral std-only model of the DECISION: a two-arm routing model where
//! the LIVE arm re-rolls a discrete Top-8 selection per pass and the FROZEN
//! arm replays the reference's recorded sets; the avalanche is modeled as
//! the route-dependent logit offset the re-roll injects. The A/B shape is
//! the source's own `--route-ab` contract (KL ~ scale² under frozen;
//! avalanche-saturated under live) — priced on the DECISION axes (the
//! scale-law divergence, the flip count, the tri-state declaration), never
//! a GPU timing claim (NotBenchable-by-domain, the fixture is the law).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b490_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f490_r3a`  the scale-law divergence: under the frozen route the
//!   measured KL tracks scale² across three decades; under the live arm
//!   the KL is avalanche-saturated — the small update reads no smaller
//!   than the big one (the measurement carries no signal).
//! - `f490_r3b`  the flip-count axis: the live-vs-frozen set-flip count is
//!   itself the avalanche metric — it grows with the routing entropy of
//!   the perturbation, not with the update size.
//! - `f490_r3c`  the tri-state declaration: the route posture is declared
//!   (`frozen` | `live` | `auto`), `auto` resolving deterministically —
//!   an undeclared posture is the defect (ambient probing).
//! - `f490_r3d`  the adapter-conditioned hazard: replaying a reference
//!   route recorded on a DIFFERENT adapter measures nothing (typed
//!   refusal — the route is adapter-conditioned).

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

mod rng {
    pub struct Lcg(u64);
    impl Lcg {
        pub fn new(seed: u64) -> Self {
            Self(seed | 1)
        }
        pub fn next_u64(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0
        }
        /// Uniform [0, 1).
        pub fn unit(&mut self) -> f64 {
            (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
        }
    }
}

mod r3 {
    /// A toy `MoE` layer: 4 experts, one hot token, Top-2 routing.
    /// The router scores are deterministic given (weights, input);
    /// the UPDATE shifts the scores by `scale * drift` per expert.
    pub const EXPERTS: usize = 4;
    pub const TOPK: usize = 2;

    #[derive(Clone)]
    pub struct Model {
        /// Router scores per expert at the probe position (the "weights"
        /// side of the update: w + scale * drift).
        pub base: [f64; EXPERTS],
        pub drift: [f64; EXPERTS],
    }

    impl Model {
        pub fn apply_update(&mut self, scale: f64) {
            for e in 0..EXPERTS {
                self.base[e] += scale * self.drift[e];
            }
        }
        pub fn scores(&self) -> [f64; EXPERTS] {
            self.base
        }
        /// The Top-2 selection: the two highest scores, ties to the LOWEST
        /// index (the pinned strict tie rule — the Issue-940 family).
        pub fn top2(&self) -> [usize; TOPK] {
            let mut idx: Vec<usize> = (0..EXPERTS).collect();
            idx.sort_by(|a, b| {
                self.base[*b]
                    .partial_cmp(&self.base[*a])
                    .unwrap()
                    .then(a.cmp(b))
            });
            [idx[0], idx[1]]
        }
    }

    /// The routing-avalanche model: a set flip injects an OFFSET into the
    /// logits — one avalanche unit per flipped expert, INDEPENDENT of the
    /// update scale (that independence is the whole defect).
    pub const AVALANCHE_UNIT: f64 = 0.8;

    pub fn forward_kl(
        m: &Model,
        ref_logits: &[f64],
        scale: f64,
        reference: &[usize; TOPK], // the reference pass's recorded sets
        frozen: bool,              // the DECLARED posture
    ) -> (f64, u32) {
        // BOTH arms count flips against the REFERENCE (the avalanche
        // metric); they differ in what they CONSUME: the frozen arm
        // replays the reference sets, the live arm consumes its own
        // re-rolled sets — and pays the re-roll offset.
        let live = m.top2();
        let flips = (0..TOPK)
            .filter(|k| reference[*k] != live[*k])
            .count() as u32;
        let effective = if frozen { *reference } else { live };
        // The systematic drift term: a small parameter delta's KL is
        // quadratic in the delta (the Fisher geometry) — (served drift *
        // scale)², so it tracks scale² across the A/B grid. The served
        // SET is the consumed one (frozen where replaying), so the frozen
        // arm's drift is the reference sets' drift — the systematic part.
        let served_drift: f64 = effective.iter().map(|&e| m.drift[e]).sum();
        let systematic = (served_drift * scale).powi(2);
        let mut logits = ref_logits.to_vec();
        for l in logits.iter_mut() {
            *l += systematic;
        }
        // THE AVALANCHE TERM: a re-rolled set differs from the reference —
        // the re-rolled experts produce different partial sums, modeled as
        // AVALANCHE_UNIT per flipped slot. It rides the LIVE route only
        // and is INDEPENDENT of the update scale — that independence is
        // the whole defect the frozen replay removes.
        if !frozen && flips > 0 {
            for l in logits.iter_mut() {
                *l += AVALANCHE_UNIT * flips as f64;
            }
        }
        let kl = logits
            .iter()
            .zip(ref_logits.iter())
            .map(|(p, r)| (p - r).abs())
            .sum::<f64>();
        (kl, flips)
    }
}

#[test]
fn f490_r3a_frozen_reads_scale_squared_live_saturates() {
    use r3::*;
    // The reference: the base model's frozen logits.
    // Boundary-dense: experts 0/1 sit 0.02 apart (real MoE layers have
    // near-tied router scores); the drift swaps them at any scale — the
    // avalanche regime the frozen replay exists for.
    let ref_model = Model {
        base: [2.000_001, 2.000_000, 1.2, 0.4],
        drift: [-0.02, 0.03, 0.10, -0.02],
    };
    let ref_logits = vec![1.0, 0.8, 0.5, 0.3];
    // Three decades of step size — the source's own A/B grid.
    let scales = [0.000_3f64, 0.03, 0.3];
    let frozen_sets = ref_model.top2(); // recorded ONCE, before any update
    let mut kl_small_frozen: f64 = f64::MAX;
    let mut kl_big_frozen: f64 = 0.0;
    let mut kl_small_live: f64 = f64::MAX;
    let mut kl_big_live: f64 = 0.0;
    for &s in &scales {
        let mut m = ref_model.clone();
        m.apply_update(s);
        let (kl_f, _) = forward_kl(&m, &ref_logits, s, &frozen_sets, true);
        let (kl_l, _) = forward_kl(&m, &ref_logits, s, &frozen_sets, false);
        kl_small_frozen = kl_small_frozen.min(kl_f);
        kl_big_frozen = kl_big_frozen.max(kl_f);
        kl_small_live = kl_small_live.min(kl_l);
        kl_big_live = kl_big_live.max(kl_l);
    }
    // FROZEN: the small update's KL is far below the big one's (the
    // systematic drift is readable — KL ~ scale², three decades apart).
    assert!(
        kl_small_frozen * 10.0 < kl_big_frozen,
        "frozen: KL grows with the update ({kl_small_frozen:.2e} vs \
         {kl_big_frozen:.2e})"
    );
    // LIVE: the avalanche floor — the small update's KL is NOT smaller
    // than the big one's (the re-roll noise dominates both).
    assert!(
        kl_small_live >= 0.5 * kl_big_live,
        "live: the avalanche saturates the KL ({kl_small_live:.2e} vs \
         {kl_big_live:.2e}) — the measurement carries no signal"
    );
}

#[test]
fn f490_r3b_flip_count_is_the_avalanche_metric() {
    use r3::*;
    // Two models: one near a routing boundary (the update flips a set),
    // one far from it (no flip). The flip COUNT — not the KL — is the
    // avalanche metric: it fires on the boundary, not on magnitude.
    let boundary = Model {
        base: [2.000_1, 2.000_0, 0.1, 0.05], // experts 0,1 neck-and-neck
        drift: [-0.5, 0.5, 0.0, 0.0],      // the update swaps 0 and 1
    };
    let far = Model {
        base: [5.0, 2.0, 0.1, 0.05],
        drift: [-0.5, 0.5, 0.0, 0.0], // no rank change at any scale
    };
    let frozen_b = Model { base: boundary.base, drift: [0.0; EXPERTS] }.top2();
    let frozen_f = Model { base: far.base, drift: [0.0; EXPERTS] }.top2();
    let mut m_b = boundary.clone();
    m_b.apply_update(0.001); // a tiny update — but AT the boundary
    let (_, flips_b) = forward_kl(&m_b, &[1.0, 1.0, 1.0, 1.0], 0.001, &frozen_b, true);
    let mut m_f = far.clone();
    m_f.apply_update(0.001);
    let (_, flips_f) = forward_kl(&m_f, &[1.0, 1.0, 1.0, 1.0], 0.001, &frozen_f, true);
    assert_eq!(flips_b, 2, "the boundary model flips both Top-2 slots");
    assert_eq!(flips_f, 0, "the far model flips nothing — same update size");
    // The live arm of the boundary model pays the avalanche offset:
    let (kl_live_b, _) = forward_kl(&m_b, &[1.0, 1.0, 1.0, 1.0], 0.001, &frozen_b, false);
    let (kl_frozen_b, _) = forward_kl(&m_b, &[1.0, 1.0, 1.0, 1.0], 0.001, &frozen_b, true);
    assert!(
        kl_live_b > kl_frozen_b,
        "the flipped live route injects the offset the frozen arm never pays"
    );
}

#[test]
fn f490_r3c_tri_state_posture_declared() {
    // The route posture is DECLARED (frozen | live | auto), `auto`
    // resolving deterministically — never ambient. The resolution law is
    // the source's own: `auto` = frozen except the coda-only lane.
    #[derive(PartialEq, Eq, Debug, Clone, Copy)]
    pub enum RoutePosture {
        Frozen,
        Live,
        Auto,
    }
    let resolve = |p: RoutePosture, coda_only: bool| match p {
        RoutePosture::Frozen => Some(true),
        RoutePosture::Live => Some(false),
        RoutePosture::Auto => Some(!coda_only), // deterministic
    };
    assert_eq!(resolve(RoutePosture::Frozen, false), Some(true));
    assert_eq!(resolve(RoutePosture::Live, false), Some(false));
    assert_eq!(resolve(RoutePosture::Auto, false), Some(true));
    assert_eq!(resolve(RoutePosture::Auto, true), Some(false));
    // An undeclared posture is the defect: there is no "unset" arm that
    // silently picks a posture — the tri-state is total.
    assert_ne!(resolve(RoutePosture::Frozen, true), resolve(RoutePosture::Auto, true));
}

#[test]
fn f490_r3d_cross_adapter_replay_typed_refusal() {
    use r3::*;
    // THE HAZARD: the reference route is adapter-CONDITIONED (recorded
    // under adapter A). A probe running under adapter B must NOT replay
    // A's sets — the mismatch measures the adapter change, not the
    // update. The route record carries its adapter fingerprint; a
    // mismatch refuses typed.
    #[derive(PartialEq)]
    struct RouteRecord {
        adapter_fp: u64,
        sets: Vec<[usize; TOPK]>,
    }
    fn replay(
        rec: &RouteRecord,
        probe_fp: u64,
    ) -> Result<&Vec<[usize; TOPK]>, String> {
        if rec.adapter_fp == probe_fp {
            Ok(&rec.sets)
        } else {
            Err(format!(
                "route record adapter {:#x} != probe adapter {:#x} — the \
                 frozen replay would measure the adapter change, not the \
                 update; re-record under THIS adapter",
                rec.adapter_fp, probe_fp
            ))
        }
    }

    let rec_a = RouteRecord {
        adapter_fp: 0xA110_CA7E,
        sets: vec![[0, 1]],
    };
    let probe_adapter_fp: u64 = 0xBEEF;
    assert!(replay(&rec_a, 0xA110CA7E).is_ok(), "same adapter replays");
    let err = replay(&rec_a, probe_adapter_fp).unwrap_err();
    assert!(err.contains("re-record"), "the refusal names the remedy");
}
