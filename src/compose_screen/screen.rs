//! The compose screen (Plan 453 T2.2): typed match (territory + shape) then
//! joint feasibility (posture via the exact-rational leg, region via the
//! declared relation, unknown interactions RECORDED as omitted — the
//! honest-omission law, never a silent pass).
//!
//! The screen is PURE metadata math: deterministic, no env, no clock; the
//! verdict order is fixed (shape → posture → region) so a pair hitting
//! several legs always reports the cheapest refusal class.

use crate::compose_screen::constraints::{DeclaredClass, declared_for};
use crate::compose_screen::feasibility::{Feasibility, System};
use crate::compose_screen::signature::{RuleSignature, domain_verify_features, territory_overlap};

/// One candidate pair's screen verdict. `ComposeCompatible` is the ONLY
/// positive verdict; everything else screens the pair out (the G1 bar reads
/// it that way).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Typed match passed and the joint legs resolved feasible.
    ComposeCompatible {
        /// The territory-overlap score (the ranking axis).
        score: u32,
    },
    /// Both sides carry span-shape annotations and the masks are disjoint —
    /// one span cannot carry both patterns (machine-derived).
    RefusedShape,
    /// The joint posture system refused (declared exclusivity the FM leg
    /// caught, or a typed budget/nonlinear refusal on the system).
    RefusedPosture {
        /// The refusal's recorded/derived reason.
        reason: String,
    },
    /// The declared region relation is the overlap-conflict class.
    RefusedRegion {
        /// The declared basis.
        basis: &'static str,
    },
    /// Unknown interactions exist and the corpus records no evidence —
    /// the honest omission (rule-rule pairs without recorded region
    /// evidence). NEVER folded into a positive verdict.
    Undecidable {
        /// The omitted interaction classes, one entry each.
        omitted: Vec<&'static str>,
    },
}

impl Verdict {
    /// Whether the pair is screened IN as compose-compatible.
    #[must_use]
    pub const fn is_compose_compatible(&self) -> bool {
        matches!(self, Verdict::ComposeCompatible { .. })
    }

    /// The verdict's class name for the report table (grep-stable).
    #[must_use]
    pub const fn class_name(&self) -> &'static str {
        match self {
            Verdict::ComposeCompatible { .. } => "compose-compatible",
            Verdict::RefusedShape => "refused:shape",
            Verdict::RefusedPosture { .. } => "refused:posture",
            Verdict::RefusedRegion { .. } => "refused:region",
            Verdict::Undecidable { .. } => "undecidable",
        }
    }
}

/// The region evidence the CALLER supplies for a face-host candidate: a
/// face record RIDES its recorded host by construction (the record lives
/// in the host's own note surface — the edit is nested inside the host's
/// own pattern), while any OTHER host candidate carries no region evidence.
///
/// The flag is ownership-derived from the RECORD, never from the ranking
/// score — the score stays ownership-blind (the G2 recovery metric reads
/// scores only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionEvidence {
    /// The candidate host carries the face record (nested by construction).
    RecordedRide,
    /// No region evidence recorded (→ the omitted list).
    Unknown,
}

/// Screen one RULE×RULE pair (the negatives' kind, and the future
/// new-rule-candidate surface): typed shape leg, declared posture leg,
/// declared region leg, then the honest omission for pairs with no
/// recorded evidence.
#[must_use]
pub fn screen_pair(a: &RuleSignature, b: &RuleSignature) -> Verdict {
    // Leg 1 — typed shape (machine-derived, cheapest).
    if !RuleSignature::shapes_compatible(a, b) {
        return Verdict::RefusedShape;
    }
    // Leg 2 — declared posture (the FM-encoded exclusivities).
    if let Some(p) = declared_for(&a.rule_id, &b.rule_id) {
        match p.class {
            DeclaredClass::Posture {
                posture_a,
                posture_b,
            } => {
                let reason = posture_conflict_reason(posture_a, posture_b, p.basis);
                return Verdict::RefusedPosture { reason };
            }
            DeclaredClass::Region => {
                return Verdict::RefusedRegion { basis: p.basis };
            }
        }
    }
    // No declared row: the posture union resolves (same-registry feature
    // sets compose); region evidence is absent → the honest omission.
    let _ = domain_verify_features(a.domain);
    let _ = domain_verify_features(b.domain);
    Verdict::Undecidable {
        omitted: vec!["region-evidence-unrecorded"],
    }
}

/// Screen one FACE×HOST candidate. `score` is precomputed by the caller
/// (the ranking owns scoring once per face-pool walk); the feasibility
/// legs that depend ONLY on the face's domain-pool posture verdict are
/// passed in by the caller (`pool_posture`) so the FM solve runs once per
/// face, not once per candidate.
#[must_use]
pub fn screen_face_host(
    score: u32,
    host: &RuleSignature,
    face_domain: &'static str,
    pool_posture: &Feasibility,
    region: RegionEvidence,
) -> Verdict {
    // Leg 1 — typed shape (machine-derived).
    if !RuleSignature::shapes_compatible(&shape_proxy(face_domain), host) {
        return Verdict::RefusedShape;
    }
    // Leg 2 — the pool's posture verdict (computed once per face; the FM
    // system is identical across the pool — same domain pair, no declared
    // row matches a face-subject key).
    match pool_posture {
        Feasibility::Infeasible { conflict } => {
            return Verdict::RefusedPosture {
                reason: conflict.clone(),
            };
        }
        Feasibility::UndecidableBudget { vars, rows } => {
            return Verdict::RefusedPosture {
                reason: format!("joint posture system over budget (vars {vars}, rows {rows})"),
            };
        }
        Feasibility::UndecidableNonlinear { omitted } => {
            return Verdict::RefusedPosture {
                reason: format!("{omitted} nonlinear constraint(s) recorded omitted"),
            };
        }
        Feasibility::Feasible { .. } => {}
    }
    // Leg 3 — region.
    match region {
        RegionEvidence::RecordedRide => Verdict::ComposeCompatible { score },
        RegionEvidence::Unknown => Verdict::Undecidable {
            omitted: vec!["region-evidence-unrecorded"],
        },
    }
}

/// Build the face-pool posture system: the union of the face's host-domain
/// verify features + the pool host's domain verify features, resolved
/// through the FM leg (same for every candidate of one face — same domain
/// pair, and no declared row matches a face-subject key).
#[must_use]
pub fn pool_posture_verdict(face_domain: &str, host_domain: &str) -> Feasibility {
    let mut feats: Vec<&str> = Vec::new();
    let mut var_of = std::collections::BTreeMap::new();
    let push_feat = |f: &'static str,
                     var_of: &mut std::collections::BTreeMap<&str, u32>,
                     feats: &mut Vec<&'static str>| {
        if !var_of.contains_key(f) {
            // Var ids are bounded by MAX_VARS (64) — total conversion.
            #[allow(clippy::cast_possible_truncation)]
            let id = var_of.len() as u32;
            var_of.insert(f, id);
            feats.push(f);
        }
    };
    for f in domain_verify_features(face_domain) {
        push_feat(f, &mut var_of, &mut feats);
    }
    for f in domain_verify_features(host_domain) {
        push_feat(f, &mut var_of, &mut feats);
    }
    let mut system = match System::new(var_of.len()) {
        Ok(s) => s,
        Err(e) => return e,
    };
    // Requirement rows: every unioned verify feature must hold.
    for (i, f) in feats.iter().enumerate() {
        // Row indices are bounded by MAX_VARS (64) — total conversion.
        #[allow(clippy::cast_possible_truncation)]
        let var = i as u32;
        let label = match *f {
            "clippy_verify" => "require:clippy_verify",
            "rust_perf_verify" => "require:rust_perf_verify",
            "kernel_verify" => "require:kernel_verify",
            "docker_verify" => "require:docker_verify",
            _ => "require:feature",
        };
        if let Err(e) = system.add_row(crate::compose_screen::feasibility::LinRow::new(
            vec![(var, 1)],
            true,
            1,
            label,
        )) {
            return e;
        }
    }
    // No declared exclusivity matches a face-subject key (subjects are not
    // rule ids) — the declared rows are checked by `screen_pair` for
    // rule-rule pairs. The union here is resolvable by construction, which
    // the FM leg verifies exactly.
    system.solve()
}

/// A face candidate's shape proxy: the face inherits its host-domain's
/// unannotated posture (face records carry no span-shape annotation of
/// their own — the honest wildcard), so the shape leg only refuses when
/// BOTH sides are annotated with disjoint masks — never for a face.
#[must_use]
fn shape_proxy(face_domain: &'static str) -> RuleSignature {
    RuleSignature {
        rule_id: String::new(),
        domain: face_domain, // 'static from the domain tables
        categories: Vec::new(),
        shape_bits: None, // the honest wildcard — the face's own span is the host's
        benchability: crate::compose_screen::signature::Benchability::Unmeasured,
        tokens: Vec::new(),
        corpus_index: 0,
    }
}

/// The typed refusal reason for a declared posture pair: the FM system
/// encodes both posture classes as indicators with the exclusivity row +
/// the requirement rows, and the exact leg refuses it (the reason carries
/// the declared basis + the conflict label).
#[must_use]
fn posture_conflict_reason(
    posture_a: &'static str,
    posture_b: &'static str,
    basis: &'static str,
) -> String {
    let mut system = match System::new(2) {
        Ok(s) => s,
        Err(e) => return format!("posture system build refused: {e:?}"),
    };
    let exclusivity = crate::compose_screen::feasibility::LinRow::new(
        vec![(0, 1), (1, 1)],
        false,
        1,
        "exclude:postures",
    );
    let req_a = crate::compose_screen::feasibility::LinRow::new(vec![(0, 1)], true, 1, posture_a);
    let req_b = crate::compose_screen::feasibility::LinRow::new(vec![(1, 1)], true, 1, posture_b);
    for row in [exclusivity, req_a, req_b] {
        if let Err(e) = system.add_row(row) {
            return format!("posture system refused at build: {e:?}");
        }
    }
    match system.solve() {
        Feasibility::Infeasible { conflict } => {
            format!("{basis} — joint posture refused ({conflict})")
        }
        other => format!(
            "posture system unexpectedly non-refusing: {other:?} — the declared row did not encode"
        ),
    }
}

/// Convenience: the territory score between a face token set and a rule.
#[must_use]
pub fn score_face_rule(face_tokens: &[String], rule: &RuleSignature) -> u32 {
    territory_overlap(face_tokens, &rule.tokens)
}
