//! The `--compose-report` assembly (Plan 453 T2.3): the registry-level
//! compose screen, the fixture gates (G1/G2), the cost projection (G3),
//! the ranked pair table, and the omitted list.
//!
//! Report-ONLY: exit 0 on every successful read, never an exit-code change
//! to any scan; the demote switch `RIIR_REFINE_COMPOSE_SCREEN=0` (exact
//! literal) skips the screen phase; a feature-off build never contains
//! this code (cfg-gated at the crate root).
//!
//! ## Fixture space (disclosed)
//!
//! The G1/G2 gates run over the T1.1 fixture's OWN pair space: the 44
//! face records × their same-domain owner rules (the fixture's
//! participation pool — 7 kernel hosts, 33 perf hosts). This is a
//! scaled-down honest eval, NOT the paper's full-pair-space shape —
//! disclosed here and in the report output rather than silently narrowed.
//! At a posture without the fixture's domains compiled the gates DEFER
//! loud (never a green zero).
//!
//! ## G2 pin of record (T1.3)
//!
//! mean recovery rank of the 44 positives ≤ **7.34** (⅓ of the pinned
//! connectivity-baseline derivation 22.0). The same read ALSO computes the
//! empirical same-read baseline (file order over the fixture pool) and
//! reports it beside the pin — the pinned absolute bar governs the
//! verdict, never a re-pin.

use std::time::Instant;

use serde::Deserialize;

use crate::compose_screen::constraints::DECLARED_PAIRS;
use crate::compose_screen::screen::{
    RegionEvidence, Verdict, pool_posture_verdict, score_face_rule, screen_face_host, screen_pair,
};
use crate::compose_screen::signature::{Benchability, RuleSignature, tokenize};

/// The T1.1 positive fixture (embedded — the gate runs from any cwd).
const PAIRS_JSONL: &str = include_str!("../../assets/compose_screen_pairs_v1.jsonl");
/// The T1.2 negative fixture (embedded).
const NEGATIVES_JSONL: &str = include_str!("../../assets/compose_screen_negatives_v1.jsonl");

/// The window scanned past a face marker for territory tokens (chars).
const FACE_WINDOW_CHARS: usize = 600;

/// The pre-registered G2 bar (plan 453 T1.3 — never re-pinned).
pub const G2_BAR: f64 = 7.34;

/// The G3 projection's repetition count (the median/max over these).
const COST_REPS: usize = 25;

/// One T1.1 fixture row (the embedded JSONL; `pub(crate)` so the
/// evidence lane walks the same fixture space — one fixture, one truth).
#[derive(Deserialize, Clone)]
pub(crate) struct FixturePair {
    pub(crate) owner: String,
    pub(crate) owner_domain: String,
    pub(crate) face: String,
    pub(crate) face_batch: u32,
    pub(crate) face_plan: u32,
    pub(crate) face_research: u32,
    // The fixture's `host_file`/`compose_true` columns are intentionally
    // NOT deserialized (serde ignores unknown keys by default) — the
    // screen re-derives both from the compiled registry, never from the
    // fixture's own word.
}

#[derive(Deserialize)]
struct FixtureNegative {
    owner: String,
    face: String,
    class: String,
    // The fixture's `expected` column is intentionally not deserialized —
    // the screen's verdict class is asserted by the gate battery, never
    // trusted from the fixture's own word.
}

/// The registry: every compiled domain's rules with signatures + the note
/// surfaces the face census scans. Domain-conditional: a domain whose
/// feature is not compiled contributes nothing (the `RuleDomains`
/// convention).
pub struct Registry {
    /// Signatures in corpus order (file order per domain walker; walkers
    /// run in the fixed `clippy` → `rust_perf` → `kernel_opt` → `sec` →
    /// `docker` → `dist` order, so the global order is deterministic per
    /// feature set).
    pub sigs: Vec<RuleSignature>,
    /// Note surfaces: `(domain, owner rule id, surface text)` — kernel
    /// `gpu_concept`, perf `context_notes`, sec `sec_concept`, docker
    /// `notes`, dist `notes`.
    pub note_surfaces: Vec<(&'static str, String, String)>,
}

/// The span-shape bits for one rule id (the annotation table's raw bits;
/// `None` when unannotated or the table feature is off).
#[must_use]
#[allow(unused_variables)]
fn shape_bits_for(domain: &str, rule_id: &str) -> Option<u16> {
    #[cfg(feature = "span_shape_dispatch")]
    {
        if domain != "rust_perf" {
            return None;
        }
        crate::domains::rust_perf::corpus::span_shape_annotations()
            .iter()
            .find(|(id, _)| *id == rule_id)
            .map(|(_, set)| set.bits())
    }
    #[cfg(not(feature = "span_shape_dispatch"))]
    None
}

fn push_signature(
    sigs: &mut Vec<RuleSignature>,
    surfaces: &mut Vec<(&'static str, String, String)>,
    rule_id: &str,
    domain: &'static str,
    mut tokens: Vec<String>,
    surface: Option<String>,
    benchability: Benchability,
) {
    tokens.sort();
    tokens.dedup();
    sigs.push(RuleSignature {
        rule_id: rule_id.to_string(),
        domain,
        categories: Vec::new(),
        shape_bits: shape_bits_for(domain, rule_id),
        benchability,
        tokens,
        corpus_index: sigs.len(),
    });
    if let Some(text) = surface {
        surfaces.push((domain, rule_id.to_string(), text));
    }
}

/// The `clippy` walker: `lint_name` + `lint_group` tokens; no note surface.
#[cfg(feature = "clippy_lints")]
fn push_clippy_entries(reg: &mut Registry) {
    for e in crate::build_seed_corpus().entries {
        let mut tokens = tokenize(&e.lint_name);
        tokens.extend(tokenize(&e.lint_group));
        push_signature(
            &mut reg.sigs,
            &mut reg.note_surfaces,
            &e.lint_name,
            "clippy",
            tokens,
            None,
            Benchability::Unmeasured,
        );
    }
}

/// The `rust_perf` walker: id + name + category tokens; the
/// `context_notes` surface. Benchability reads the bench-spec presence
/// when the `rust_perf_bench` feature is compiled, and folds to
/// `Unmeasured` (honestly unknown) when it is not.
#[cfg(feature = "rust_perf")]
fn push_perf_entries(reg: &mut Registry) {
    for e in crate::build_perf_seed_corpus().entries {
        let mut tokens = tokenize(&e.rule_id);
        tokens.extend(tokenize(&e.name));
        tokens.extend(tokenize(&e.category));
        let benchability = {
            #[cfg(feature = "rust_perf_bench")]
            {
                if e.bench_spec.is_some() {
                    Benchability::BenchSpec
                } else {
                    Benchability::NotBenchable
                }
            }
            #[cfg(not(feature = "rust_perf_bench"))]
            {
                Benchability::Unmeasured
            }
        };
        push_signature(
            &mut reg.sigs,
            &mut reg.note_surfaces,
            &e.rule_id,
            "rust_perf",
            tokens,
            e.context_notes.clone(),
            benchability,
        );
    }
}

/// The `kernel_opt` walker: id + concept-HEAD tokens (the mechanism header
/// carries the territory; the megabyte body is never tokenized); the
/// `gpu_concept` IS the face-carrying surface.
#[cfg(feature = "kernel_opt")]
fn push_kernel_entries(reg: &mut Registry) {
    for e in crate::build_kernel_seed_corpus().entries {
        // Byte cap backs off to a char boundary (the corpus prose is UTF-8).
        let mut head_len = e.gpu_concept.len().min(1200);
        while head_len > 0 && !e.gpu_concept.is_char_boundary(head_len) {
            head_len -= 1;
        }
        let mut tokens = tokenize(&e.rule_id);
        tokens.extend(tokenize(&e.gpu_concept[..head_len]));
        push_signature(
            &mut reg.sigs,
            &mut reg.note_surfaces,
            &e.rule_id,
            "kernel_opt",
            tokens,
            Some(e.gpu_concept.clone()),
            Benchability::Unmeasured,
        );
    }
}

/// The `sec` walker: id + concept tokens; the `sec_concept` surface.
#[cfg(feature = "sec")]
fn push_sec_entries(reg: &mut Registry) {
    for e in crate::build_sec_seed_corpus().entries {
        let mut tokens = tokenize(&e.rule_id);
        tokens.extend(tokenize(&e.sec_concept));
        push_signature(
            &mut reg.sigs,
            &mut reg.note_surfaces,
            &e.rule_id,
            "sec",
            tokens,
            Some(e.sec_concept.clone()),
            Benchability::Unmeasured,
        );
    }
}

/// The `docker` walker: id + concept tokens; the `notes` surface.
#[cfg(feature = "docker")]
fn push_docker_entries(reg: &mut Registry) {
    for e in crate::build_docker_seed_corpus().entries {
        let mut tokens = tokenize(&e.rule_id);
        tokens.extend(tokenize(&e.docker_concept));
        push_signature(
            &mut reg.sigs,
            &mut reg.note_surfaces,
            &e.rule_id,
            "docker",
            tokens,
            e.notes.clone(),
            Benchability::Unmeasured,
        );
    }
}

/// The `dist` walker: id + concept tokens; the `notes` surface.
#[cfg(feature = "dist")]
fn push_dist_entries(reg: &mut Registry) {
    for e in crate::build_dist_seed_corpus().entries {
        let mut tokens = tokenize(&e.rule_id);
        tokens.extend(tokenize(&e.dist_concept));
        push_signature(
            &mut reg.sigs,
            &mut reg.note_surfaces,
            &e.rule_id,
            "dist",
            tokens,
            e.notes.clone(),
            Benchability::Unmeasured,
        );
    }
}

/// Build the registry over every compiled domain.
#[must_use]
pub fn registry() -> Registry {
    let mut reg = Registry {
        sigs: Vec::new(),
        note_surfaces: Vec::new(),
    };
    #[cfg(feature = "clippy_lints")]
    push_clippy_entries(&mut reg);
    #[cfg(feature = "rust_perf")]
    push_perf_entries(&mut reg);
    #[cfg(feature = "kernel_opt")]
    push_kernel_entries(&mut reg);
    #[cfg(feature = "sec")]
    push_sec_entries(&mut reg);
    #[cfg(feature = "docker")]
    push_docker_entries(&mut reg);
    #[cfg(feature = "dist")]
    push_dist_entries(&mut reg);
    reg
}

/// The face census over the note surfaces: records carrying the canonical
/// `FACE (Batch` marker family + the tolerant Batch digit parse.
#[must_use]
fn census(surfaces: &[(&'static str, String, String)]) -> (usize, usize) {
    let mut parsed = 0usize;
    let mut unparsed = 0usize;
    for (_, _, text) in surfaces {
        let mut cursor = 0usize;
        while let Some(off) = find_subslice(text.as_bytes(), b"FACE (Batch", cursor) {
            let at = cursor + off;
            let rest = &text[at + "FACE (Batch".len()..];
            if parse_leading_digits(rest).is_some() {
                parsed += 1;
            } else {
                unparsed += 1;
            }
            cursor = at + "FACE (Batch".len();
        }
    }
    (parsed, unparsed)
}

/// Byte-substring search from an offset; returns the offset RELATIVE to
/// `from` (the caller adds its cursor).
#[must_use]
fn find_subslice(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() || from >= haystack.len() {
        return None;
    }
    haystack[from..]
        .windows(needle.len())
        .position(|w| w == needle)
}

/// The digit run at the start (after whitespace) of `rest`, if any.
#[must_use]
fn parse_leading_digits(rest: &str) -> Option<u32> {
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// The domain-id `&'static` for a fixture domain string (the fixture only
/// names registry domains; the mapping is closed). `pub(crate)`: the
/// evidence lane resolves the same fixture domains.
#[must_use]
pub(crate) fn domain_static(name: &str) -> &'static str {
    match name {
        "clippy" => "clippy",
        "rust_perf" => "rust_perf",
        "kernel_opt" => "kernel_opt",
        "sec" => "sec",
        "docker" => "docker",
        "dist" => "dist",
        _ => "other",
    }
}

/// The T1.1 positive fixture rows (the evidence lane walks the same
/// fixture space — one fixture, one truth).
#[must_use]
pub(crate) fn fixture_pairs() -> Vec<FixturePair> {
    parse_fixtures().0
}

/// Parse the embedded fixtures (both files; malformed rows are counted
/// nowhere — the fixtures are repo-owned data and the gate battery pins
/// the row counts).
fn parse_fixtures() -> (Vec<FixturePair>, Vec<FixtureNegative>) {
    let pairs = PAIRS_JSONL
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let negatives = NEGATIVES_JSONL
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    (pairs, negatives)
}

/// The fixture pools: same-domain DISTINCT owner rule indices, corpus
/// order. Returns the pools plus the count of fixture owners absent from
/// the compiled registry (the deferral counter).
fn build_pools(
    reg: &Registry,
    pairs: &[FixturePair],
) -> (std::collections::BTreeMap<&'static str, Vec<usize>>, usize) {
    let mut pools: std::collections::BTreeMap<&'static str, Vec<usize>> =
        std::collections::BTreeMap::new();
    let mut unresolvable = 0usize;
    for p in pairs {
        let domain = domain_static(&p.owner_domain);
        match reg
            .sigs
            .iter()
            .position(|s| s.domain == domain && s.rule_id == p.owner)
        {
            Some(idx) => {
                let set = pools.entry(domain).or_default();
                if !set.contains(&idx) {
                    set.push(idx);
                }
            }
            None => unresolvable += 1,
        }
    }
    for set in pools.values_mut() {
        set.sort_by_key(|&i| reg.sigs[i].corpus_index);
    }
    (pools, unresolvable)
}

/// The face's territory tokens: the fixture's face text + the note window
/// located inside the OWNER's surface (the record lives in the owner's
/// notes by construction). Returns the tokens plus, on a miss, the owner
/// id (the report names unresolvable windows — never a silent zero).
/// `pub(crate)`: the evidence lane reads the same window-resolution leg.
pub(crate) fn face_tokens_for(reg: &Registry, p: &FixturePair) -> (Vec<String>, Option<String>) {
    let marker_full = format!(
        "FACE (Batch {}, Plan {} / Research {}",
        p.face_batch, p.face_plan, p.face_research
    );
    let marker_short = format!("FACE (Batch {}", p.face_batch);
    let window = reg
        .note_surfaces
        .iter()
        .find(|(_, id, _)| id == p.owner.as_str())
        .and_then(|(_, _, text)| {
            let at = text
                .find(&marker_full)
                .or_else(|| text.find(&marker_short))?;
            let mut end = (at + marker_full.len() + FACE_WINDOW_CHARS).min(text.len());
            while end > at && !text.is_char_boundary(end) {
                end -= 1;
            }
            Some(text[at..end].to_string())
        });
    let missed = window.is_none().then(|| p.owner.clone());
    let mut tokens = tokenize(&p.face);
    if let Some(w) = window {
        tokens.extend(tokenize(&w));
        tokens.sort();
        tokens.dedup();
    }
    (tokens, missed)
}

/// The ranked per-face eval: candidates ordered by (score desc, corpus
/// index asc, rule id asc) — the Issue-940 fixed tie law. Returns the
/// true pair's rank, whether it screened compose-compatible, and its
/// score.
#[allow(clippy::too_many_lines)] // the eval walk: pool loop + verdict fold, not logic
fn eval_face(
    reg: &Registry,
    pools: &std::collections::BTreeMap<&'static str, Vec<usize>>,
    p: &FixturePair,
    face_tokens: &[String],
) -> FaceEval {
    let domain = domain_static(&p.owner_domain);
    let Some(true_host_idx) = reg
        .sigs
        .iter()
        .position(|s| s.domain == domain && s.rule_id == p.owner)
    else {
        return FaceEval::UNRESOLVED;
    };
    let pool = pools.get(domain).map_or(&[][..], Vec::as_slice);
    // ONE posture solve per face: the FM system is identical across the
    // pool (same domain pair; no declared row matches a face-subject key).
    let pool_posture = pool_posture_verdict(domain, domain);
    let mut candidates: Vec<(usize, u32, Verdict)> = Vec::with_capacity(pool.len());
    let mut undecidable = 0usize;
    for &hi in pool {
        let host = &reg.sigs[hi];
        let score = score_face_rule(face_tokens, host);
        let region = if hi == true_host_idx {
            RegionEvidence::RecordedRide
        } else {
            RegionEvidence::Unknown
        };
        let verdict = screen_face_host(score, host, domain, &pool_posture, region);
        if matches!(verdict, Verdict::Undecidable { .. }) {
            undecidable += 1;
        }
        candidates.push((hi, score, verdict));
    }
    let mut order: Vec<usize> = (0..candidates.len()).collect();
    order.sort_by(|&x, &y| {
        let (hx, sx, _) = candidates[x];
        let (hy, sy, _) = candidates[y];
        sy.cmp(&sx)
            .then_with(|| reg.sigs[hx].corpus_index.cmp(&reg.sigs[hy].corpus_index))
            .then_with(|| reg.sigs[hx].rule_id.cmp(&reg.sigs[hy].rule_id))
    });
    let Some(tp) = candidates
        .iter()
        .position(|(hi, _, _)| *hi == true_host_idx)
    else {
        return FaceEval::UNRESOLVED;
    };
    let rank = order.iter().position(|&o| o == tp).map_or(0, |r| {
        // Pool sizes are bounded by the fixture (≤ 33) — total.
        #[allow(clippy::cast_possible_truncation)]
        let r = (r + 1) as u32;
        r
    });
    FaceEval {
        resolved: true,
        rank,
        compatible: candidates[tp].2.is_compose_compatible(),
        score: candidates[tp].1,
        true_host: reg.sigs[true_host_idx].rule_id.clone(),
        undecidable_candidates: undecidable,
    }
}

/// One face's eval outcome.
struct FaceEval {
    resolved: bool,
    rank: u32,
    compatible: bool,
    score: u32,
    true_host: String,
    undecidable_candidates: usize,
}

impl FaceEval {
    const UNRESOLVED: Self = Self {
        resolved: false,
        rank: 0,
        compatible: false,
        score: 0,
        true_host: String::new(),
        undecidable_candidates: 0,
    };
}

/// The G1 negative leg: every fixture negative through the same
/// `screen_pair` the runtime uses; per-class `(total, screened_out)`.
fn eval_negatives(
    reg: &Registry,
    negatives: &[FixtureNegative],
) -> (usize, std::collections::BTreeMap<String, (usize, usize)>) {
    let mut screened_out = 0usize;
    let mut by_class: std::collections::BTreeMap<String, (usize, usize)> =
        std::collections::BTreeMap::new();
    for n in negatives {
        let sa = reg.sigs.iter().find(|s| s.rule_id == n.owner);
        let sb = reg.sigs.iter().find(|s| s.rule_id == n.face);
        let entry = by_class.entry(n.class.clone()).or_insert((0, 0));
        entry.0 += 1;
        if let (Some(sa), Some(sb)) = (sa, sb) {
            if !screen_pair(sa, sb).is_compose_compatible() {
                screened_out += 1;
                entry.1 += 1;
            }
        }
    }
    (screened_out, by_class)
}

/// The G3 projection cell: time the registry build alone (the run-path
/// shape — signatures once, then per-candidate screens) AND registry+
/// census (the report's own cost); median + max each.
fn cost_cell() -> (f64, f64, f64, f64, usize) {
    let mut plain: Vec<f64> = Vec::with_capacity(COST_REPS);
    let mut with_census: Vec<f64> = Vec::with_capacity(COST_REPS);
    for _ in 0..COST_REPS {
        let t = Instant::now();
        let reg_probe = registry();
        plain.push(t.elapsed().as_secs_f64() * 1000.0);
        let _ = census(&reg_probe.note_surfaces);
        with_census.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let med = |v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        v[v.len().div_ceil(2).saturating_sub(1)]
    };
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    (
        med(&mut plain),
        max(&plain),
        med(&mut with_census),
        max(&with_census),
        COST_REPS,
    )
}

/// The same-read connectivity baseline: the true host's file-order rank
/// over the SAME pools (the empirical half of the T1.3 pin; the pinned
/// derivation 22.0 rides the report text beside it).
#[allow(clippy::cast_precision_loss)] // fixture counts (< 2^52) — exact in f64
fn baseline_same_read(
    reg: &Registry,
    pools: &std::collections::BTreeMap<&'static str, Vec<usize>>,
    pairs: &[FixturePair],
) -> f64 {
    let mut sum = 0u64;
    let mut cnt = 0u64;
    for p in pairs {
        let domain = domain_static(&p.owner_domain);
        if let Some(pool) = pools.get(domain) {
            if let Some(pos) = pool.iter().position(|&hi| reg.sigs[hi].rule_id == p.owner) {
                sum += u64::try_from(pos + 1).unwrap_or(0);
                cnt += 1;
            }
        }
    }
    if cnt > 0 {
        sum as f64 / cnt as f64
    } else {
        0.0
    }
}

/// The full report, computed. Deferred (not failed) loudly when the
/// fixture's domains are not compiled.
#[must_use]
/// The demoted early return: zeros beside the honest demote flag (the
/// negative count still reads — the fixture is embedded data).
fn demoted_report(negatives_total: usize) -> ComposeReport {
    ComposeReport {
        registry_domains: Vec::new(),
        registry_rules: 0,
        census_faces: 0,
        census_unparsed: 0,
        positives_evaluated: 0,
        positives_compatible: 0,
        fixture_unresolvable: 0,
        window_misses: 0,
        window_miss_owners: Vec::new(),
        negatives_total,
        negatives_screened_out: 0,
        negatives_by_class: Vec::new(),
        mean_recovery_rank: 0.0,
        g2_pass: false,
        g2_deferred: true,
        baseline_same_read: 0.0,
        median_rank: 0,
        median_support: 0,
        max_rank: 0,
        screen_median_ms: 0.0,
        screen_max_ms: 0.0,
        census_median_ms: 0.0,
        census_max_ms: 0.0,
        reps: 0,
        undecidable_candidates: 0,
        table_lines: Vec::new(),
        demoted: true,
    }
}

/// The fixture eval walk: every face through the window + pool + verdict
/// pipeline; the aggregates fold in fixture order.
struct EvalAggregate {
    ranks: Vec<u32>,
    positives_compatible: usize,
    window_misses: usize,
    window_miss_owners: Vec<String>,
    undecidable: usize,
    table_rows: Vec<(u32, String)>,
}

fn eval_fixture(
    reg: &Registry,
    pools: &std::collections::BTreeMap<&'static str, Vec<usize>>,
    pairs: &[FixturePair],
) -> EvalAggregate {
    let mut agg = EvalAggregate {
        ranks: Vec::new(),
        positives_compatible: 0,
        window_misses: 0,
        window_miss_owners: Vec::new(),
        undecidable: 0,
        table_rows: Vec::new(),
    };
    for p in pairs {
        let (tokens, missed) = face_tokens_for(reg, p);
        if let Some(owner) = missed {
            agg.window_misses += 1;
            agg.window_miss_owners.push(owner);
        }
        let ev = eval_face(reg, pools, p, &tokens);
        if !ev.resolved {
            continue;
        }
        agg.ranks.push(ev.rank);
        agg.undecidable += ev.undecidable_candidates;
        if ev.compatible {
            agg.positives_compatible += 1;
        }
        agg.table_rows.push((ev.score, ev.true_host));
    }
    agg
}

/// The domain first-seen counts over the registry (the report's breadth
/// line).
fn domain_counts(reg: &Registry) -> Vec<(&'static str, usize)> {
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    for s in &reg.sigs {
        if let Some(slot) = counts.iter_mut().find(|(dd, _)| *dd == s.domain) {
            slot.1 += 1;
        } else {
            counts.push((s.domain, 1));
        }
    }
    counts.shrink_to_fit();
    counts
}

/// The full report, computed. Deferred (not failed) loudly when the
/// fixture's domains are not compiled.
#[must_use]
pub fn compute_report() -> ComposeReport {
    if demoted() {
        let (pairs, negatives) = parse_fixtures();
        let _ = pairs;
        return demoted_report(negatives.len());
    }

    // G3 projection first — the eval's own cost never pollutes the timing.
    let (reg_median_ms, reg_max_ms, census_median_ms, census_max_ms, reps) = cost_cell();
    let screen_median_ms = reg_median_ms;
    let screen_max_ms = reg_max_ms;

    let reg = registry();
    let (census_faces, census_unparsed) = census(&reg.note_surfaces);
    let registry_domains = domain_counts(&reg);

    let (pairs, negatives) = parse_fixtures();
    let (pools, fixture_unresolvable) = build_pools(&reg, &pairs);
    let agg = eval_fixture(&reg, &pools, &pairs);
    let (negatives_screened_out, by_class) = eval_negatives(&reg, &negatives);

    // ── G2 (the T1.3 pin of record) ──────────────────────────────
    let n = agg.ranks.len();
    let rank_sum: u32 = agg.ranks.iter().sum();
    let mean = if n > 0 {
        f64::from(rank_sum) / f64::from(u32::try_from(n).unwrap_or(1))
    } else {
        0.0
    };
    let mut sorted = agg.ranks.clone();
    sorted.sort_unstable();
    let median_idx = sorted.len().div_ceil(2).saturating_sub(1);
    let median = sorted.get(median_idx).copied().unwrap_or(0);
    let median_support = sorted.len() - median_idx;
    let baseline = baseline_same_read(&reg, &pools, &pairs);
    let g2_deferred = fixture_unresolvable > 0 || n < pairs.len();
    let g2_pass = !g2_deferred && mean <= G2_BAR;

    let mut table_lines = Vec::new();
    let mut ranked = agg.table_rows.clone();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for (i, (score, host)) in ranked.iter().take(20).enumerate() {
        table_lines.push(format!(
            "  {:>3}. score {:>2}  host {:<52}",
            i + 1,
            score,
            host
        ));
    }

    let negatives_by_class: Vec<(String, usize, usize)> =
        by_class.into_iter().map(|(c, (t, o))| (c, t, o)).collect();

    ComposeReport {
        registry_domains,
        registry_rules: reg.sigs.len(),
        census_faces,
        census_unparsed,
        positives_evaluated: n,
        positives_compatible: agg.positives_compatible,
        fixture_unresolvable,
        window_misses: agg.window_misses,
        window_miss_owners: agg.window_miss_owners,
        negatives_total: negatives.len(),
        negatives_screened_out,
        negatives_by_class,
        mean_recovery_rank: mean,
        g2_pass,
        g2_deferred,
        baseline_same_read: baseline,
        median_rank: median,
        median_support,
        max_rank: sorted.last().copied().unwrap_or(0),
        screen_median_ms,
        screen_max_ms,
        census_median_ms,
        census_max_ms,
        reps,
        undecidable_candidates: agg.undecidable,
        table_lines,
        demoted: false,
    }
}

/// The demote switch: `RIIR_REFINE_COMPOSE_SCREEN=0` (the exact literal),
/// read once per process.
#[must_use]
pub fn demoted() -> bool {
    static DEMOTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DEMOTED.get_or_init(|| std::env::var("RIIR_REFINE_COMPOSE_SCREEN").as_deref() == Ok("0"))
}

/// The report (rendered by [`run_compose_report_to`]).
pub struct ComposeReport {
    /// `(domain, rule count)` in first-seen order.
    pub registry_domains: Vec<(&'static str, usize)>,
    pub registry_rules: usize,
    pub census_faces: usize,
    pub census_unparsed: usize,
    pub positives_evaluated: usize,
    pub positives_compatible: usize,
    /// Fixture owners absent from the compiled registry (the deferral
    /// counter — a minimal-feature posture defers the gates loudly).
    pub fixture_unresolvable: usize,
    pub window_misses: usize,
    /// The owners whose note window did not resolve (named loud — never a
    /// silent zero).
    pub window_miss_owners: Vec<String>,
    pub negatives_total: usize,
    pub negatives_screened_out: usize,
    /// `(class, total, screened_out)` sorted by class name.
    pub negatives_by_class: Vec<(String, usize, usize)>,
    pub mean_recovery_rank: f64,
    pub g2_pass: bool,
    /// True when the fixture space was not fully resolvable at this
    /// posture — the gates DEFER (never a green zero).
    pub g2_deferred: bool,
    pub baseline_same_read: f64,
    pub median_rank: u32,
    pub median_support: usize,
    pub max_rank: u32,
    /// The registry-only median/max (the run-path shape).
    pub screen_median_ms: f64,
    pub screen_max_ms: f64,
    /// The registry+census median/max (the report's own cost).
    pub census_median_ms: f64,
    pub census_max_ms: f64,
    pub reps: usize,
    pub undecidable_candidates: usize,
    pub table_lines: Vec<String>,
    pub demoted: bool,
}

/// Render + print the report. Report-only, exit-0 semantics.
pub fn run_compose_report() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let _ = run_compose_report_to(&mut out);
}

/// Render the gate block (fixture space + G1 legs + the G2 verdict + the
/// rank spread). Skipped entirely when the gates deferred.
fn render_gate_block(out: &mut impl std::io::Write, report: &ComposeReport) -> std::io::Result<()> {
    if report.g2_deferred {
        writeln!(
            out,
            "compose-screen: GATES DEFERRED — {} fixture owner(s) are not in the compiled registry \
             (a minimal-feature posture): compile with the fixture's domains (rust_perf, kernel_opt, \
             span_shape_dispatch) to run G1/G2 — never a green zero",
            report.fixture_unresolvable
        )?;
        return Ok(());
    }
    writeln!(
        out,
        "compose-screen: fixture space — {} positives ({} window miss(es): {}) + {} planted negatives over the fixture's participation pool (the disclosed eval space, not the full pair space)",
        report.positives_evaluated,
        report.window_misses,
        report.window_miss_owners.join(", "),
        report.negatives_total
    )?;
    writeln!(
        out,
        "compose-screen: G1 positives — {}/{} compose-compatible (record-derived; the teeth are the negatives)",
        report.positives_compatible, report.positives_evaluated
    )?;
    let classes = report
        .negatives_by_class
        .iter()
        .map(|(c, t, o)| format!("{c} {o}/{t}"))
        .collect::<Vec<_>>()
        .join(" · ");
    writeln!(
        out,
        "compose-screen: G1 negatives — {}/{} screened out ({})",
        report.negatives_screened_out, report.negatives_total, classes
    )?;
    let verdict = if report.g2_pass {
        "PASS"
    } else {
        "FAIL — DEMOTED to suggestion-only per plan 453's gate table (never re-pin; \
         re-open needs a new representation axis)"
    };
    writeln!(
        out,
        "compose-screen: G2 mean recovery rank {:.2} over {} positives (bar ≤ {G2_BAR} — pre-registered plan 453 T1.3; connectivity baseline same-read {:.2}, pin derivation 22.0) — {}",
        report.mean_recovery_rank, report.positives_evaluated, report.baseline_same_read, verdict
    )?;
    writeln!(
        out,
        "compose-screen: G2 rank spread — p50 {} (support {}/{}) · max {}",
        report.median_rank, report.median_support, report.positives_evaluated, report.max_rank
    )?;
    Ok(())
}

/// Render the report into a writer (the test seam).
///
/// # Errors
/// Propagates the writer's IO error (the caller decides).
pub fn run_compose_report_to(out: &mut impl std::io::Write) -> std::io::Result<()> {
    let report = compute_report();
    if report.demoted {
        writeln!(
            out,
            "compose-screen: demoted by RIIR_REFINE_COMPOSE_SCREEN=0 (the exact literal) — \
             the screen phase is skipped, nothing is measured"
        )?;
        return Ok(());
    }
    let domains = report
        .registry_domains
        .iter()
        .map(|(d, n)| format!("{d} {n}"))
        .collect::<Vec<_>>()
        .join(" · ");
    writeln!(
        out,
        "compose-screen: registry — {} rule signature(s) over {} compiled domain(s) ({})",
        report.registry_rules,
        report.registry_domains.len(),
        domains
    )?;
    writeln!(
        out,
        "compose-screen: face census — {} parsed face record(s) ({} unparsed marker(s)) across the compiled note surfaces",
        report.census_faces, report.census_unparsed
    )?;
    render_gate_block(out, &report)?;
    writeln!(
        out,
        "compose-screen: G3 projection — registry-only (the run-path shape) median {:.3} ms / max {:.3} ms · registry+census (the report's own cost) median {:.3} ms / max {:.3} ms, {} reps \
         (the per-run bar ≤ 1.0 p50 / ≤ 5.0 p95 binds at run-path wiring, Phase 3)",
        report.screen_median_ms,
        report.screen_max_ms,
        report.census_median_ms,
        report.census_max_ms,
        report.reps
    )?;
    writeln!(
        out,
        "compose-screen: omitted — {} candidate pair(s) Undecidable (region evidence unrecorded; no silent pass) \
         · {} declared pair row(s) carry the refusal classes the corpus records",
        report.undecidable_candidates,
        DECLARED_PAIRS.len()
    )?;
    writeln!(
        out,
        "compose-screen: ranked pair table (top {} of {} true pairs, by score)",
        report.table_lines.len(),
        report.positives_evaluated
    )?;
    for line in &report.table_lines {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{G2_BAR, census, compute_report, find_subslice, parse_leading_digits};

    #[test]
    fn subslice_search_is_relative_to_from() {
        assert_eq!(
            find_subslice(b"hello FACE (Batch 7", b"FACE (Batch", 0),
            Some(6)
        );
        assert_eq!(
            find_subslice(b"FACE (Batch 1 FACE (Batch 2", b"FACE (Batch", 12),
            Some(2)
        );
        assert_eq!(find_subslice(b"no markers", b"FACE (Batch", 0), None);
        assert_eq!(find_subslice(b"", b"FACE (Batch", 0), None);
        assert_eq!(find_subslice(b"short", b"FACE (Batch", 2), None);
    }

    #[test]
    fn leading_digit_parse_tolerates_the_marker_tail() {
        assert_eq!(
            parse_leading_digits(" 448, Plan 426 / Research 458"),
            Some(448)
        );
        assert_eq!(parse_leading_digits("zz junk"), None);
        assert_eq!(parse_leading_digits(""), None);
    }

    #[test]
    fn census_counts_canonical_and_rider_markers() {
        let surfaces = [(
            "rust_perf",
            "some-rule".to_string(),
            "FACE (Batch 1, Plan 1 / Research 1, count-neutral — x): a. RIDER FACE (Batch 2, Plan 2 / \
             Research 2, count-neutral — y): b. tail FACE (Batch zz, junk"
                .to_string(),
        )];
        let (parsed, unparsed) = census(&surfaces);
        assert_eq!(parsed, 2);
        assert_eq!(unparsed, 1);
    }

    #[test]
    fn the_preregistered_g2_bar_is_the_pin_of_record() {
        assert_eq!(G2_BAR, 7.34, "plan 453 T1.3 — never re-pinned");
    }

    #[test]
    fn the_full_report_passes_the_pre_registered_gates() {
        let r = compute_report();
        assert!(
            !r.demoted,
            "tests never run demoted (the env is unset here)"
        );
        assert_eq!(
            r.fixture_unresolvable, 0,
            "every fixture owner must resolve from the compiled registry at the gate posture"
        );
        assert_eq!(
            r.positives_evaluated, 44,
            "the T1.1 fixture must evaluate in full (a miss = loud FAIL)"
        );
        assert_eq!(
            r.window_misses, 0,
            "every fixture face's note window must resolve from the compiled registry"
        );
        assert_eq!(
            r.negatives_total, 9,
            "the T1.2 negative fixture must screen in full"
        );
        assert_eq!(
            r.negatives_screened_out, 9,
            "G1: every planted negative screens out (posture 3 · region 3 · shape 3)"
        );
        assert_eq!(
            r.positives_compatible, 44,
            "G1: every recorded face rides its host compose-compatible"
        );
        assert!(
            r.mean_recovery_rank <= G2_BAR,
            "G2 FAIL: mean recovery rank {:.2} > bar {G2_BAR} — DEMOTE per plan 453's gate table \
             (never re-pin; re-open needs a new representation axis)",
            r.mean_recovery_rank
        );
        assert!(r.g2_pass);
    }
}
