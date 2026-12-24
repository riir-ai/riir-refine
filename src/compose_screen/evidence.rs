//! The assembled-fixture-evidence lane (Plan 453 T3.1–T3.4) — the
//! `compose-evidence` verb, the compose-mass accounting, and the
//! mining-queue feed.
//!
//! ## The evidence shape (T3.1/T3.2 — the guide's item 4, spelled)
//!
//! Per fixture pair (owner rule × face record): the cheap legs are
//! MEASURED before any compile (both snippets parse through the corpus's
//! standing parse gate, the face marker window resolves in the owner's
//! surface, the joint posture resolves feasible, the region relation is
//! the record's own ride) and their conjunction is the PREDICTION. The
//! ORACLE is one composition arm: the pair's fixed material assembled into
//! ONE file (one module per material — namespace isolation by
//! construction) and compiled ONCE (`rustc --edition 2021 --crate-type
//! lib`). This is the only compile the evidence adds — cheaper than the
//! from-scratch leg (a dedicated authored fixture program per pair), more
//! targeted than the corpus sweep. The face is a PROSE record (a
//! compose-not-merge adjudication in the owner's notes) and carries no
//! code of its own — its mechanism rides the owner's material by
//! construction; the record names that scope per pair (`arm_scope`).
//!
//! The record asserts NOTHING about inputs outside the batteries: a pair
//! whose snippets are missing or unparseable, whose marker window does
//! not resolve, or whose posture leg does not resolve feasible is
//! UNCOVERED (named, never folded) — the round-2 honesty law. A posture
//! without the fixture's domains (`rust_perf` + `kernel_opt`) covers
//! nothing and prints NO-COVERAGE loud — the report lane's DEFER shape,
//! runtime (never a green zero).
//!
//! ## G4 (the pre-registered bar)
//!
//! prediction == oracle on every covered pair (zero disagreements = the
//! bar). A disagreement is FAIL loud and names the pair + the arm's
//! stderr tail — the parse-gate proxy over-promised for that material,
//! never advisory-silenced. The demote discipline on a G4 FAIL: the
//! prediction legs demote to observational (the arm verdict stays the
//! record's truth), recorded in the same landing.
//!
//! ## Compose-mass (T3.3)
//!
//! `compose-mass: evidence-backed K pairs (M assembly-covered, N gate-only)
//! over C rules — ratio R` — LEVEL counters only (K = M + N; C = distinct
//! owner rules; R = K/C). The evidence verb prints it and persists it;
//! the score-bench tail re-prints it from the persisted record and carries
//! the counters on its history row (tracked per landing).
//!
//! ## Mining-queue feed (T3.4)
//!
//! Rule-rule pairs the screen leaves UNDECIDABLE (no declared row, no
//! region evidence) but whose territory tokens overlap ≥ 2 — the typed
//! prefilter — ranked by score, capped. Each becomes one content-addressed
//! intake row under `.refine/misses/compose-screen/` (the corpus-gap lane
//! shape: the row name IS the data, idempotent per content, the `--misses`
//! queue prints them). Report-only: no actuation into fix dispatch — that
//! is owner-gated and out of this plan.
//!
//! ## The G4 re-open instrument (the `.plans/453` prereg, 2026-12-13)
//!
//! The first G4 run's falsifier fired (bench 180: 30/40, 10 named
//! disagreements — the parse-gate proxy over-promised on raw snippet
//! material). The prereg landed as `ed35b484` requires the re-open to
//! run over a COMPILE-ELIGIBLE population under a FAIRER instrument:
//! (E1) every `use`/extern reference's root must resolve against the
//! PINNED DEP SET {std, `rayon`, `rustc_hash`, `memchr`} (the three named
//! offenders from bench 180) — anything outside is INELIGIBLE-DEP;
//! (E2) no file-scope-illegal top-level material (the module-level
//! `let` class) and the assembly parses at item granularity — else
//! INELIGIBLE-SCAFFOLD; (E3) the material is Rust at all — else
//! INELIGIBLE-NOT-RUST. The audit compile itself moves from bare
//! `rustc --crate-type lib` to a SCRATCH CARGO PROJECT pinning the
//! three crates at concrete versions (the run records the pins AND the
//! resolved versions), so external-ref material compiles FAIRLY
//! instead of auto-failing; the 30 s per-compile deadline, the
//! pid-scoped dir and the stderr-drain thread carry over unchanged.
//! Population floor: eligible >= 30 of the assembly-covered pairs —
//! below it the run REFUSES LOUD (BELOW-FLOOR; a filter that eats the
//! population is vacuity). The bar stays zero-disagreement, scoped to
//! eligible pairs; an arm DEADLINE is an instrument outcome, not a
//! disagreement — loud, capped at 2, a third deadline re-runs each
//! timed-out arm ONCE, and an arm still dead after the re-run (or any
//! arm the posture could not spawn) makes the instrument invalid
//! (FAIL-INSTRUMENT). Census and scoring run in the SAME process, one
//! read; the record carries per-pair eligibility classes + the pinned
//! dep versions beside the existing `compose_evidence_v1` fields
//! (additive schema — the v1 fields and the observational summary are
//! untouched).
//!
//! ## Posture
//!
//! Report-only, exit 0 on every read; the demote switch
//! `RIIR_REFINE_COMPOSE_SCREEN=0` (the exact literal) measures nothing.
//! The arm compile lane runs `cargo check --lib` in the scratch posture
//! under a 30 s deadline per compile into a pid-scoped temp dir (the
//! shared-temp-path law) and removes it when the run ends; the
//! from-scratch reference leg keeps the bare `rustc --test` posture
//! (it is a std-only authored fixture program).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::compose_screen::report::{domain_static, face_tokens_for, fixture_pairs, registry};
use crate::compose_screen::screen::{Verdict, pool_posture_verdict, score_face_rule, screen_pair};
use crate::compose_screen::signature::RuleSignature;

/// Where the evidence record persists (box-local state; the committed
/// record of numbers is the landing's bench doc).
pub const EVIDENCE_RELPATH: &str = ".refine/compose_evidence.json";

/// Where the mining-queue intake rows land (the `--misses` queue).
pub const MINING_DIR_RELPATH: &str = ".refine/misses/compose-screen";

/// The per-compile deadline. A snippet compile that exceeds it is a typed
/// `Timeout` arm verdict, never an unbounded child (the fleet
/// remote-command law applies to children too: nothing outlives its
/// purpose).
const RUSTC_DEADLINE: Duration = Duration::from_secs(30);

/// The bounded stderr tail a `CompileFail` arm carries in the record.
const STDERR_TAIL_LINES: usize = 8;

/// The mining-queue cap: the top-K undecidable candidates queued per run.
pub const MINING_QUEUE_CAP: usize = 12;

// ── the G4 re-open instrument (the .plans/453 prereg) ───────────────────

/// The pinned external dep roots (E1): std plus the three named offenders
/// from bench 180. A `use`/extern root outside this set is INELIGIBLE-DEP.
const PINNED_DEP_ROOTS: [&str; 4] = ["std", "rayon", "rustc_hash", "memchr"];

/// Roots that resolve inside the assembly itself (never external).
const INTRA_ROOTS: [&str; 3] = ["crate", "self", "super"];

/// The re-open population floor: eligible >= 30 of the assembly-covered
/// pairs, else the run refuses (BELOW-FLOOR — a filter that eats the
/// population is vacuity; the prereg pins the number).
const REOPEN_POPULATION_FLOOR: usize = 30;

/// Loud deadline arms tolerated before the instrument re-runs the timed-out
/// arms once; an arm still dead after the re-run makes the instrument
/// invalid (the prereg's cap law).
const REOPEN_DEADLINE_CAP: usize = 2;

/// The scratch-cargo dep pins (concrete versions present in this box's
/// registry cache; the run records pin + resolved verbatim). The dep KEY
/// is the PACKAGE name — `rustc-hash` (hyphen); the LIB name the corpus
/// snippets import (`rustc_hash`) is cargo's automatic normalization.
const SCRATCH_DEP_PINS: [(&str, &str); 3] = [
    ("rayon", "=1.12.0"),
    ("rustc-hash", "=2.1.4"),
    ("memchr", "=2.8.4"),
];

/// The scratch posture's own pre-build (dependency resolution + compile)
/// deadline — instrument setup, wider than the per-arm deadline.
const SCRATCH_PREBUILD_DEADLINE: Duration = Duration::from_secs(120);

/// The typed prefilter: two shared territory tokens minimum before a
/// rule-rule pair is scored/screened for the mining queue.
const TOKEN_PREFILTER_MIN: usize = 2;

/// The from-scratch reference fixture for the cost delta (a real authored
/// fixture program, compiled `--test` the way batch entries compile
/// theirs). PINNED — advances per landing in the same commit as the
/// record that quotes it; a missing file skips the reference leg LOUD
/// (the delta line then carries the arm walls only, named).
const FROM_SCRATCH_REFERENCE: &str = "src/domains/rust_perf/corpus/fixtures/b478_perf_fixtures.rs";

// ── verdict + record types ──────────────────────────────────────────────

/// One composition arm's compile outcome.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "verdict")]
pub enum ArmVerdict {
    /// The assembled fixture compiled.
    Compiled,
    /// The compile refused — the tail names the first errors (bounded).
    CompileFail { stderr_tail: String },
    /// rustc could not be spawned / awaited (typed refusal, never a pass).
    SpawnRefused { reason: String },
    /// The compile exceeded [`RUSTC_DEADLINE`] and was killed.
    Timeout { secs: u64 },
}

impl ArmVerdict {
    /// Whether the arm's oracle verdict is compile-pass.
    #[must_use]
    pub const fn is_compiled(&self) -> bool {
        matches!(self, ArmVerdict::Compiled)
    }

    /// Grep-stable class name for the report table.
    #[must_use]
    pub const fn class_name(&self) -> &'static str {
        match self {
            ArmVerdict::Compiled => "compiled",
            ArmVerdict::CompileFail { .. } => "compile-fail",
            ArmVerdict::SpawnRefused { .. } => "spawn-refused",
            ArmVerdict::Timeout { .. } => "timeout",
        }
    }
}

/// One arm run (the verdict + its wall time).
#[derive(Debug, Clone, Serialize)]
pub struct ArmOutcome {
    pub wall_ms: f64,
    #[serde(flatten)]
    pub verdict: ArmVerdict,
}

/// Per-pair coverage. `Uncovered` asserts NOTHING about the pair's
/// composition (the round-2 honesty law) — it names the missing leg.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "coverage")]
pub enum Coverage {
    /// Every gate leg ran; the composition arm ran; the record covers
    /// this pair.
    Covered,
    /// A leg could not run — named, counted, excluded from the rate.
    Uncovered { why: String },
}

/// One fixture pair's evidence record (T3.2). The legs are measured, the
/// prediction is the cheap legs' conjunction, the oracle verdict is
/// written down, the agreement is the comparison — per pair.
#[derive(Debug, Clone, Serialize)]
pub struct PairEvidence {
    pub owner: String,
    pub owner_domain: String,
    pub face_batch: u32,
    pub face_plan: u32,
    pub face_research: u32,
    /// The corpus's standing parse gate per snippet (`None` = snippet
    /// unavailable in this build).
    pub parse_buggy: Option<bool>,
    pub parse_fixed: Option<bool>,
    /// The face marker window resolved in the owner's note surface.
    pub face_record_resolved: bool,
    /// The joint posture leg (the same FM system the screen solves).
    pub posture_feasible: bool,
    /// The region relation: the record rides its owner by construction.
    pub region: &'static str,
    /// The arm's scope disclosure (the face is prose and rides the owner).
    pub arm_scope: &'static str,
    #[serde(flatten)]
    pub coverage: Coverage,
    /// `Some` = the covered prediction (cheap legs' conjunction).
    pub prediction: Option<bool>,
    /// The oracle: the composition arm's compile outcome (covered pairs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm: Option<ArmOutcome>,
    /// prediction == oracle (covered pairs only).
    pub agreement: Option<bool>,
    /// The G4 re-open census classes (the prereg; covered pairs only).
    /// Empty = eligible. Class spellings: `INELIGIBLE-DEP(<root>)`,
    /// `INELIGIBLE-SCAFFOLD(...)` (the named let/item-parse classes),
    /// `INELIGIBLE-NOT-RUST`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ineligible: Vec<String>,
}

/// The G4 summary over the covered pairs.
#[derive(Debug, Clone, Serialize)]
pub struct G4Summary {
    pub covered: usize,
    pub uncovered: usize,
    pub agreements: usize,
    pub disagreements: usize,
    pub verdict: &'static str,
    /// The named disagreement/uncovered rows (owner + class + tail).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub named_rows: Vec<String>,
}

/// The measured cost summary (T3.1's "the ONLY compile the evidence
/// adds" + G4's assembled-vs-from-scratch delta).
#[derive(Debug, Clone, Serialize)]
pub struct CostSummary {
    pub arm_median_ms: f64,
    pub arm_p95_ms: f64,
    /// Tail support of the p95 read (`n - idx` — the percentile law:
    /// support under 10 is weak and the render says so).
    pub arm_p95_tail_support: usize,
    pub arm_total_ms: f64,
    pub arms_run: usize,
    /// The from-scratch reference wall (seconds) — `None` when the pinned
    /// reference fixture was missing or no arms ran (the leg is skipped
    /// LOUD, never a fabricated delta).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_scratch_reference_s: Option<f64>,
    pub from_scratch_reference_source: &'static str,
    /// `reference_s` / (`arm_median_ms` / 1000) — `None` beside the reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<f64>,
}

/// The compose-mass LEVEL counters (T3.3). K = M + N; R = K/C.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComposeMass {
    /// Evidence-backed pairs (every pair carries a record).
    pub k: usize,
    /// Assembly-covered pairs (the arm ran).
    pub m: usize,
    /// Gate-only pairs (legs recorded, no arm).
    pub n: usize,
    /// Distinct owner rules over the evidence space.
    pub c: usize,
    /// K / C (2 decimals; 0.0 when C = 0).
    pub ratio: f64,
}

/// One pinned scratch-cargo dependency: the pin written to the generated
/// manifest and the version the run actually resolved (from Cargo.lock).
#[derive(Debug, Clone, Serialize)]
pub struct ScratchDep {
    pub crate_name: String,
    /// The concrete pin spelling (`=x.y.z`).
    pub pin: String,
    /// The resolved version (the lock is the run's own pin of record).
    pub resolved: String,
}

/// The G4 re-open fold (the prereg) — scoped to census-eligible pairs.
/// `verdict`: PASS | FAIL | BELOW-FLOOR | FAIL-INSTRUMENT |
/// INSTRUMENT-REFUSED.
#[derive(Debug, Clone, Serialize)]
pub struct G4ReopenSummary {
    pub population_floor: usize,
    pub eligible: usize,
    pub ineligible_dep: usize,
    pub ineligible_scaffold: usize,
    pub ineligible_not_rust: usize,
    /// Deadline arms among eligible pairs (instrument outcomes — loud,
    /// never disagreements; the cap is [`REOPEN_DEADLINE_CAP`]).
    pub deadline_arms: usize,
    /// Deadline arms re-run once under the third-deadline law.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub deadline_retried: Vec<String>,
    /// A required arm the posture could not run (spawn-refused), or a
    /// timed-out arm that stayed dead through its one re-run.
    pub instrument_invalid: bool,
    pub agreements: usize,
    pub disagreements: usize,
    pub verdict: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub named_rows: Vec<String>,
}

/// The persisted record (schema `compose_evidence_v1`).
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceRecord {
    pub schema: &'static str,
    /// Unix epoch seconds at write time.
    pub generated_epoch_secs: u64,
    pub rustc: String,
    pub pairs: Vec<PairEvidence>,
    pub g4: G4Summary,
    pub cost: CostSummary,
    pub compose_mass: ComposeMass,
    /// The mining feed's outcome (rows written / skipped).
    pub mining_written: usize,
    pub mining_skipped_existing: usize,
    /// The G4 re-open posture's pinned scratch deps (absent on a run
    /// that never armed the prereg instrument — additive schema).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scratch_deps: Option<Vec<ScratchDep>>,
    /// The G4 re-open fold (absent on a run that never armed it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g4_reopen: Option<G4ReopenSummary>,
}

impl EvidenceRecord {
    const SCHEMA: &'static str = "compose_evidence_v1";
}

// ── assembly + compile ──────────────────────────────────────────────────

/// Snake-case module name for a rule id (kebab ids sanitize; anything
/// non-alphanumeric folds to `_`; a leading digit gets the `m_` prefix).
#[must_use]
fn module_name(rule_id: &str) -> String {
    let mut s: String = rule_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        s.insert(0, 'm');
    }
    s
}

/// Assemble the pair's fixed material into ONE file: a header naming the
/// pair + the arm, then one module per material (namespace isolation by
/// construction). An inner attribute (`#!`) at a snippet's head cannot
/// live inside a module — typed refusal, the pair goes uncovered.
///
/// # Errors
///
/// The inner-attribute refusal (named material).
pub fn assemble_fixed_file(label: &str, materials: &[(&str, &str)]) -> Result<String, String> {
    let mut out = String::from(
        "// composed fixture — plan 453 evidence arm (assembled, never from-scratch)\n\
         // pair: ",
    );
    out.push_str(label);
    out.push_str(
        "\n// arm: the pair's fixed material(s) in ONE file, compiled ONCE\n\
         // (both fixes applied — the fixed form is what remains).\n",
    );
    for (name, snippet) in materials {
        let s = snippet.trim_start();
        if s.starts_with("#!") {
            return Err(format!(
                "material {name} starts with an inner attribute — cannot wrap in a module"
            ));
        }
        out.push_str("\nmod ");
        out.push_str(&module_name(name));
        out.push_str(" {\n");
        out.push_str(s);
        if !s.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("}\n");
    }
    Ok(out)
}

// ── the E1–E3 eligibility census (the prereg; one read, same process) ──

/// E1: every `use`/extern-crate root in the ASSEMBLED file must resolve
/// against the pinned dep set (or an intra-assembly root). Returns the
/// offending roots (sorted, deduped).
#[must_use]
fn census_e1_offending_roots(file: &syn::File) -> Vec<String> {
    // The use-tree ROOT: `use a::b::{c, d};` roots at `a` — the leading
    // path segments before the brace group, or the first ident of the tree.
    fn walk_tree(tree: &syn::UseTree, prefix: Option<&str>, check: &mut impl FnMut(&str)) {
        match tree {
            syn::UseTree::Path(p) => {
                let root = p.ident.to_string();
                match prefix {
                    Some(outer) => check(outer), // deeper: the outer root binds
                    None => walk_tree(&p.tree, Some(root.as_str()), check),
                }
            }
            syn::UseTree::Name(n) => {
                let root = n.ident.to_string();
                match prefix {
                    Some(outer) => check(outer),
                    None => check(&root),
                }
            }
            syn::UseTree::Rename(r) => {
                let root = r.ident.to_string();
                match prefix {
                    Some(outer) => check(outer),
                    None => check(&root),
                }
            }
            syn::UseTree::Glob(_) => {
                if let Some(outer) = prefix {
                    check(outer);
                }
            }
            syn::UseTree::Group(g) => {
                for t in &g.items {
                    walk_tree(t, prefix, check);
                }
            }
        }
    }
    // The assembly wraps each material in a module — the use items live
    // INSIDE the mod's content, so the walk descends nested mods.
    fn walk_items(items: &[syn::Item], check: &mut impl FnMut(&str)) {
        for item in items {
            match item {
                syn::Item::Use(u) => walk_tree(&u.tree, None, check),
                syn::Item::ExternCrate(e) => check(&e.ident.to_string()),
                syn::Item::Mod(m) => {
                    if let Some((_, content)) = &m.content {
                        walk_items(content, check);
                    }
                }
                _ => {}
            }
        }
    }
    let mut bad = BTreeSet::new();
    let mut check_root = |root: &str| {
        if !PINNED_DEP_ROOTS.contains(&root) && !INTRA_ROOTS.contains(&root) {
            bad.insert(root.to_string());
        }
    };
    walk_items(&file.items, &mut check_root);
    bad.into_iter().collect()
}

/// E2's named class: a depth-0 `let` statement at a material's top level
/// (the module-level-`let` class from bench 180). Text-level scan — the
/// class is a TEXT property (such a snippet also fails the parse gate and
/// is uncovered before the census; this scan keeps the census honest on
/// any future direct-material scoring). Blind spots (documented, and
/// over-capture is visible in the record, never silent): braces inside
/// string literals skew the depth counter; a `let` only ever preceded by
/// `}` on the same line is missed.
#[must_use]
fn has_file_scope_let(snippet: &str) -> bool {
    let mut depth: i32 = 0;
    for line in snippet.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        let at_depth_zero = depth <= 0;
        if at_depth_zero
            && (trimmed.starts_with("let ") || trimmed.starts_with("let\t") || trimmed == "let")
        {
            return true;
        }
        for c in trimmed.chars() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
    }
    false
}

/// The full census over one pair's materials + assembled file. Empty =
/// COMPILE-ELIGIBLE. The legs run in E3 → E2 → E1 order but EVERY class
/// is evaluated and named (the prereg: disclosed per pair, never folded).
#[must_use]
fn eligibility_census(materials: &[(&str, &str)], assembled: &str) -> Vec<String> {
    let mut out = Vec::new();
    // E2's named let class FIRST (text-level, per material): a let-class
    // material is exactly why an assembly fails item-granularity parse, so
    // it decides the scaffold class over the NOT-RUST fallback.
    for (name, snippet) in materials {
        if has_file_scope_let(snippet) {
            out.push(format!("INELIGIBLE-SCAFFOLD(let:{name})"));
        }
    }
    if let Ok(file) = syn::parse_file(assembled) {
        // E1 (the assembly parses — the roots are readable).
        for root in census_e1_offending_roots(&file) {
            out.push(format!("INELIGIBLE-DEP({root})"));
        }
    } else {
        // The assembly does not parse at item granularity. E3 decides
        // the residual class: is ANY of the material Rust at all?
        let any_rust = materials.iter().any(|(_, s)| syn::parse_file(s).is_ok());
        out.push(if any_rust || !out.is_empty() {
            "INELIGIBLE-SCAFFOLD(assembly-parse)".to_string()
        } else {
            "INELIGIBLE-NOT-RUST".to_string()
        });
    }
    out.sort();
    out.dedup();
    out
}

/// The stderr tail, bounded to the last [`STDERR_TAIL_LINES`] lines.
#[must_use]
fn stderr_tail(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines().collect();
    let start = lines.len().saturating_sub(STDERR_TAIL_LINES);
    lines[start..].join("\n")
}

/// Wall milliseconds since `start`.
#[must_use]
fn wall_ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// The rustc identity line for the record (best-effort; empty on refusal).
#[must_use]
fn rustc_version(rustc: &str) -> String {
    Command::new(rustc)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

// ── the scratch-cargo posture (the prereg's instrument) ─────────────────

/// The scratch project the arm compile runs in: a generated cargo package
/// pinning the three named external crates, so external-ref material
/// compiles FAIRLY (bench 180's E0432 class) instead of auto-failing.
struct ScratchPosture {
    /// The project root (inside the run's pid-scoped dir).
    root: PathBuf,
    /// Pin + resolved versions, recorded verbatim in the run record.
    deps: Vec<ScratchDep>,
}

/// One `cargo check --lib` in the scratch posture under a deadline: write
/// `content` to src/lib.rs, run cargo, drain stderr on a thread (the
/// `compile_once` shape — a full pipe buffer must never deadlock the
/// wait), kill at the deadline. The target dir is the posture's own
/// (pid-scoped by construction).
fn cargo_check_once(posture: &ScratchPosture, content: &str, deadline: Duration) -> ArmOutcome {
    let lib = posture.root.join("src").join("lib.rs");
    if let Err(e) = std::fs::write(&lib, content) {
        return ArmOutcome {
            wall_ms: 0.0,
            verdict: ArmVerdict::SpawnRefused {
                reason: format!("write {}: {e}", lib.display()),
            },
        };
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut cmd = Command::new(&cargo);
    cmd.args(["check", "--lib", "--manifest-path"])
        .arg(posture.root.join("Cargo.toml"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    cmd.env("CARGO_TARGET_DIR", posture.root.join("target"));
    // The batch-corpus compile posture: warnings never fail an arm.
    cmd.env("RUSTFLAGS", "--cap-lints=allow");
    let start = Instant::now();
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return ArmOutcome {
                wall_ms: wall_ms(start),
                verdict: ArmVerdict::SpawnRefused {
                    reason: format!("spawn {cargo}: {e}"),
                },
            };
        }
    };
    let mut stderr_pipe = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut buf = String::new();
        if let Some(h) = stderr_pipe.as_mut() {
            let _ = h.read_to_string(&mut buf);
        }
        buf
    });
    let hard = start + deadline;
    let verdict = loop {
        match child.try_wait() {
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                break ArmVerdict::SpawnRefused {
                    reason: format!("wait: {e}"),
                };
            }
            Ok(Some(status)) => {
                let stderr = reader.join().unwrap_or_default();
                break if status.success() {
                    ArmVerdict::Compiled
                } else {
                    ArmVerdict::CompileFail {
                        stderr_tail: stderr_tail(&stderr),
                    }
                };
            }
            Ok(None) => {
                if Instant::now() >= hard {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    break ArmVerdict::Timeout {
                        secs: deadline.as_secs(),
                    };
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    };
    ArmOutcome {
        wall_ms: wall_ms(start),
        verdict,
    }
}

/// Resolve one crate's version out of a Cargo.lock body (the run's own pin
/// of record). `None` = the crate is absent from the lock.
#[must_use]
fn locked_version(lock: &str, crate_name: &str) -> Option<String> {
    for block in lock.split("[[package]]") {
        let mut name: Option<String> = None;
        let mut ver: Option<String> = None;
        for line in block.lines() {
            let t = line.trim();
            if let Some(v) = t.strip_prefix("name = ") {
                name = Some(v.trim_matches('"').to_string());
            } else if let Some(v) = t.strip_prefix("version = ") {
                ver = Some(v.trim_matches('"').to_string());
            }
        }
        if name.as_deref() == Some(crate_name) {
            return ver;
        }
    }
    None
}

/// Generate + pre-build the scratch posture in the run's pid-scoped dir:
/// manifest (concrete dep pins), empty lib, one `cargo check` to resolve +
/// compile the deps once so per-arm walls measure arm compiles only. A
/// failure here REFUSES the instrument (typed `Err` naming the stage) —
/// never a silent fall-back to the bare-rustc instrument the prereg
/// replaced.
fn setup_scratch_project(run_dir: &Path) -> Result<ScratchPosture, String> {
    let root = run_dir.join("scratch");
    std::fs::create_dir_all(root.join("src"))
        .map_err(|e| format!("create {}: {e}", root.display()))?;
    let mut manifest = String::from(
        "# compose-evidence scratch posture (plan 453 G4 re-open prereg):\n\
         # the audit compile pinned to the three named external crates so\n\
         # external-ref material compiles FAIRLY. Generated per run.\n\
         [package]\nname = \"compose_evidence_scratch\"\nversion = \"0.0.0\"\n\
         edition = \"2021\"\npublish = false\n\n[dependencies]\n",
    );
    for (crate_name, pin) in SCRATCH_DEP_PINS {
        manifest.push_str(crate_name);
        manifest.push_str(" = \"");
        manifest.push_str(pin);
        manifest.push_str("\"\n");
    }
    manifest.push_str("\n[workspace]\n");
    let manifest_path = root.join("Cargo.toml");
    std::fs::write(&manifest_path, manifest)
        .map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    let posture = ScratchPosture {
        root: root.clone(),
        deps: Vec::new(),
    };
    let prebuild = cargo_check_once(&posture, "", SCRATCH_PREBUILD_DEADLINE);
    if !prebuild.verdict.is_compiled() {
        return Err(format!(
            "scratch prebuild {} ({} ms)",
            prebuild.verdict.class_name(),
            prebuild.wall_ms
        ));
    }
    let lock_path = posture.root.join("Cargo.lock");
    let lock = std::fs::read_to_string(&lock_path)
        .map_err(|e| format!("read {}: {e}", lock_path.display()))?;
    let mut deps = Vec::new();
    for (crate_name, pin) in SCRATCH_DEP_PINS {
        let resolved = locked_version(&lock, crate_name)
            .ok_or_else(|| format!("{crate_name} missing from the scratch lock"))?;
        deps.push(ScratchDep {
            crate_name: crate_name.to_string(),
            pin: pin.to_string(),
            resolved,
        });
    }
    Ok(ScratchPosture { root, deps })
}

// ── snippet bank ────────────────────────────────────────────────────────

type SnippetKey = (String, String); // (domain, rule_id)

/// The (buggy, fixed) snippets for exactly the needed (domain, rule) keys,
/// from the compiled domains' corpus builders (existing metadata only).
/// At a posture without a fixture domain the bank simply lacks its keys —
/// the pairs go UNCOVERED by name (never a green zero).
#[must_use]
fn collect_owner_snippets(needed: &BTreeSet<SnippetKey>) -> BTreeMap<SnippetKey, (String, String)> {
    let mut out = BTreeMap::new();
    #[cfg(feature = "rust_perf")]
    if needed.iter().any(|(d, _)| d == "rust_perf") {
        for e in crate::build_perf_seed_corpus().entries {
            let key = ("rust_perf".to_string(), e.rule_id.clone());
            if needed.contains(&key) {
                out.insert(key, (e.buggy_code, e.fixed_code));
            }
        }
    }
    #[cfg(feature = "kernel_opt")]
    if needed.iter().any(|(d, _)| d == "kernel_opt") {
        for e in crate::build_kernel_seed_corpus().entries {
            let key = ("kernel_opt".to_string(), e.rule_id.clone());
            if needed.contains(&key) {
                out.insert(key, (e.ref_shape, e.opt_pattern));
            }
        }
    }
    out
}

// ── percentile helper (the percentile-index law) ────────────────────────

/// Nearest-rank percentile over a sorted slice. Returns the value and the
/// TAIL SUPPORT (`n - idx`) — an index landing on `n - 1` reports the
/// maximum, and the support is what says so (support < 10 is weak; the
/// render prints it beside the number).
#[must_use]
pub fn percentile(sorted: &[f64], p: f64) -> (f64, usize) {
    let n = sorted.len();
    if n == 0 {
        return (0.0, 0);
    }
    // Nearest-rank needs the float→rank conversion; n is bounded by the
    // fixture magnitudes (≤ hundreds), far under any precision edge.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let idx = (((n as f64) * p).ceil() as usize)
        .saturating_sub(1)
        .min(n - 1);
    (sorted[idx], n - idx)
}

// ── the run ─────────────────────────────────────────────────────────────

/// Run the whole evidence lane and render it. Exit 0 on every read; the
/// demote switch measures nothing; a posture without the fixture's
/// domains covers nothing and prints NO-COVERAGE loud.
///
/// # Errors
///
/// Render I/O only (the lane itself never fails a run).
pub fn run_compose_evidence_to(out: &mut impl std::io::Write) -> std::io::Result<()> {
    if crate::compose_screen::report::demoted() {
        writeln!(
            out,
            "compose-evidence: demoted (RIIR_REFINE_COMPOSE_SCREEN=0) — the evidence lane measures nothing"
        )?;
        return Ok(());
    }
    run_evidence_inner(out)
}

/// The verb entry (stdout; write failures ignored — the compose-report
/// law: a broken pipe never fails a report-only lane).
pub fn run_compose_evidence() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let _ = run_compose_evidence_to(&mut out);
}

/// The real walk.
#[allow(clippy::too_many_lines)] // the walk: legs + arm + record + render, one pass
fn run_evidence_inner(out: &mut impl std::io::Write) -> std::io::Result<()> {
    let started = Instant::now();
    let pairs = fixture_pairs();
    let reg = registry();
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let rustc_id = rustc_version(&rustc);
    writeln!(
        out,
        "compose-evidence: plan 453 T3.1–T3.4 — assembled fixture evidence over the compose-screen fixture space"
    )?;
    let rustc_label = if rustc_id.is_empty() {
        "unavailable"
    } else {
        rustc_id.as_str()
    };
    writeln!(
        out,
        "registry: {} signature(s); pairs: {} fixture pair(s); rustc: {rustc_label}",
        reg.sigs.len(),
        pairs.len()
    )?;
    if pairs.is_empty() {
        // The fixtures are repo-owned data; an empty walk is a loud
        // refusal to measure (never a green zero).
        writeln!(
            out,
            "compose-evidence: the fixture pair set is EMPTY — refusing to measure (never a green zero)"
        )?;
        return Ok(());
    }

    // Per-domain pool posture once (the same FM system across a pool).
    let mut pool_posture: BTreeMap<&'static str, bool> = BTreeMap::new();
    for p in &pairs {
        let domain = domain_static(&p.owner_domain);
        pool_posture.entry(domain).or_insert_with(|| {
            matches!(
                pool_posture_verdict(domain, domain),
                crate::compose_screen::feasibility::Feasibility::Feasible { .. }
            )
        });
    }

    // The snippet bank for exactly the needed keys.
    let needed: BTreeSet<SnippetKey> = pairs
        .iter()
        .map(|p| (domain_static(&p.owner_domain).to_string(), p.owner.clone()))
        .collect();
    let bank = collect_owner_snippets(&needed);

    // Pid-scoped temp dir (the shared-temp-path law).
    let dir = std::env::temp_dir().join(format!("compose-evidence-{}", std::process::id()));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        writeln!(
            out,
            "compose-evidence: cannot create the compile dir {}: {e} — the lane measures nothing",
            dir.display()
        )?;
        return Ok(());
    }

    // The scratch posture (the prereg's instrument). A refusal here is a
    // typed instrument outcome: arms stay unrun, the fold reports
    // INSTRUMENT-REFUSED — never a silent fall-back to bare rustc.
    let (posture, posture_refused) = match setup_scratch_project(&dir) {
        Ok(p) => (Some(p), None),
        Err(why) => (None, Some(why)),
    };
    if let Some(why) = &posture_refused {
        writeln!(
            out,
            "compose-evidence: the scratch posture REFUSED ({why}) — arms skipped, the re-open verdict is INSTRUMENT-REFUSED"
        )?;
    }
    let posture_ref = posture.as_ref();

    let mut records = Vec::with_capacity(pairs.len());
    for p in &pairs {
        records.push(evidence_for_pair(
            p,
            &reg,
            &bank,
            &pool_posture,
            posture_ref,
        ));
    }
    let covered = records
        .iter()
        .filter(|r| r.coverage == Coverage::Covered)
        .count();

    // The posture hint: zero coverage at a build missing the fixture's
    // domains is the DEFER shape — named, never a green zero.
    if covered == 0 && (!cfg!(feature = "rust_perf") || !cfg!(feature = "kernel_opt")) {
        writeln!(
            out,
            "compose-evidence: NO COVERAGE — the fixture's domains (rust_perf + kernel_opt) are \
             not compiled into this build; rebuild with \
             --features compose_screen,rust_perf,kernel_opt (never a green zero)"
        )?;
    }

    // The from-scratch reference (one authored fixture program, --test) —
    // only when arms ran (the delta needs both halves).
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let reference_path = manifest_dir.join(FROM_SCRATCH_REFERENCE);
    let reference = if covered == 0 {
        writeln!(
            out,
            "compose-evidence: from-scratch reference SKIPPED — no arms ran, the delta needs both halves"
        )?;
        None
    } else if reference_path.is_file() {
        match std::fs::read_to_string(&reference_path) {
            Ok(content) => {
                let (outcome, _) = compile_reference(&dir, "from_scratch_reference", &content);
                Some(outcome)
            }
            Err(e) => {
                writeln!(
                    out,
                    "compose-evidence: from-scratch reference unreadable ({}: {e}) — the delta leg is skipped LOUD",
                    reference_path.display()
                )?;
                None
            }
        }
    } else {
        writeln!(
            out,
            "compose-evidence: from-scratch reference missing ({FROM_SCRATCH_REFERENCE}) — the delta leg is skipped LOUD"
        )?;
        None
    };

    // The prereg's third-deadline law: if deadline arms exceed the cap,
    // re-run each timed-out arm ONCE (same instrument, fresh deadline); an
    // arm still dead after the re-run invalidates the instrument.
    let mut deadline_retried: Vec<String> = Vec::new();
    let eligible_deadlines: Vec<usize> = records
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            is_reopen_eligible(r)
                && matches!(&r.arm, Some(a) if matches!(a.verdict, ArmVerdict::Timeout { .. }))
        })
        .map(|(i, _)| i)
        .collect();
    let mut instrument_invalid = posture_refused.is_some();
    if eligible_deadlines.len() > REOPEN_DEADLINE_CAP {
        for i in eligible_deadlines {
            let p = &pairs[i];
            let content = assemble_pair_material(p, &bank).ok();
            if let (Some(content), Some(posture)) = (content, posture_ref) {
                let retry = cargo_check_once(posture, &content, RUSTC_DEADLINE);
                deadline_retried.push(format!(
                    "{} (retry {})",
                    p.owner,
                    retry.verdict.class_name()
                ));
                let prediction = records[i].prediction;
                records[i].arm = Some(retry);
                records[i].agreement = match (&prediction, &records[i].arm) {
                    (Some(pred), Some(outcome)) => Some(*pred == outcome.verdict.is_compiled()),
                    _ => None,
                };
            }
        }
        if records.iter().any(|r| {
            is_reopen_eligible(r)
                && matches!(&r.arm, Some(a) if matches!(a.verdict, ArmVerdict::Timeout { .. }))
        }) {
            instrument_invalid = true;
        }
    }
    // Any eligible arm the posture could not spawn invalidates the
    // instrument too (a required arm has no measured verdict).
    if records.iter().any(|r| {
        is_reopen_eligible(r)
            && matches!(&r.arm, Some(a) if matches!(a.verdict, ArmVerdict::SpawnRefused { .. }))
    }) {
        instrument_invalid = true;
    }

    // The re-open fold (the prereg) — scoped to eligible pairs.
    let g4_reopen = reopen_summary(
        &records,
        posture_refused.as_deref(),
        instrument_invalid,
        deadline_retried,
    );

    // Summaries.
    let g4 = g4_summary(&records);
    let cost = cost_summary(&records, reference);
    let owners: BTreeSet<&str> = records.iter().map(|r| r.owner.as_str()).collect();
    let compose_mass = ComposeMass {
        k: records.len(),
        m: covered,
        n: records.len() - covered,
        c: owners.len(),
        ratio: if owners.is_empty() {
            0.0
        } else {
            f64::from(u32::try_from(records.len()).unwrap_or(u32::MAX))
                / f64::from(u32::try_from(owners.len()).unwrap_or(1))
        },
    };

    // The mining feed (T3.4) — top undecidable rule-rule candidates.
    let (mining_written, mining_skipped) = emit_mining_rows(&reg);

    let record = EvidenceRecord {
        schema: EvidenceRecord::SCHEMA,
        generated_epoch_secs: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
        rustc: rustc_id,
        pairs: records,
        g4: g4.clone(),
        cost: cost.clone(),
        compose_mass: compose_mass.clone(),
        mining_written,
        mining_skipped_existing: mining_skipped,
        scratch_deps: posture.map(|p| p.deps.clone()),
        g4_reopen: Some(g4_reopen.clone()),
    };
    let record_path = std::env::current_dir().map_or_else(
        |_| PathBuf::from(EVIDENCE_RELPATH),
        |root| root.join(EVIDENCE_RELPATH),
    );
    if let Some(parent) = record_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(&record) {
        Ok(bytes) => {
            if let Err(e) = std::fs::write(&record_path, bytes) {
                writeln!(
                    out,
                    "compose-evidence: record persist failed ({}): {e} — the console verdict stands",
                    record_path.display()
                )?;
            }
        }
        Err(e) => writeln!(
            out,
            "compose-evidence: record serialize failed: {e} — the console verdict stands"
        )?,
    }

    render(out, &record, &record_path)?;
    let _ = std::fs::remove_dir_all(&dir);
    writeln!(out, "wall: {:.1} s", started.elapsed().as_secs_f64())?;
    Ok(())
}

/// One pair's evidence walk: the cheap legs, the coverage decision, and —
/// when covered — the ONE compile.
fn evidence_for_pair(
    p: &crate::compose_screen::report::FixturePair,
    reg: &crate::compose_screen::report::Registry,
    bank: &BTreeMap<SnippetKey, (String, String)>,
    pool_posture: &BTreeMap<&'static str, bool>,
    posture: Option<&ScratchPosture>,
) -> PairEvidence {
    let domain = domain_static(&p.owner_domain);
    let (_, window_missed) = face_tokens_for(reg, p);
    let snippets = bank
        .get(&(domain.to_string(), p.owner.clone()))
        .map(|(b, f)| (Some(syn_parses(b)), Some(syn_parses(f))));
    let (parse_buggy, parse_fixed) = snippets.unwrap_or((None, None));
    let posture_feasible = pool_posture.get(domain).copied().unwrap_or(false);

    let coverage = coverage_decision(
        parse_buggy,
        parse_fixed,
        window_missed.as_ref(),
        posture_feasible,
        domain,
    );

    // The assembly attempt is part of the COVERAGE decision, not the
    // oracle: a material that cannot be wrapped (an inner attribute at
    // its head) is outside the batteries — named uncovered, never folded
    // into a compile verdict (the round-2 honesty law).
    let assembled = match &coverage {
        Coverage::Covered => Some(assemble_pair_material(p, bank)),
        Coverage::Uncovered { .. } => None,
    };
    let (coverage, assembled) = match (coverage, assembled) {
        (Coverage::Covered, Some(Err(why))) => (Coverage::Uncovered { why }, None),
        (Coverage::Covered, Some(Ok(content))) => (Coverage::Covered, Some(content)),
        (uncovered, _) => (uncovered, None),
    };

    // Prediction: the cheap legs' conjunction (covered pairs only).
    let prediction = match &coverage {
        Coverage::Covered => Some(parse_buggy.unwrap_or(false) && parse_fixed.unwrap_or(false)),
        Coverage::Uncovered { .. } => None,
    };

    // The G4 re-open census (the prereg; same process, one read) —
    // covered pairs only, over exactly the material the arm compiles.
    let ineligible = match (&coverage, &assembled) {
        (Coverage::Covered, Some(content)) => {
            let domain = domain_static(&p.owner_domain);
            let material = bank
                .get(&(domain.to_string(), p.owner.clone()))
                .map_or(String::new(), |(_, f)| f.clone());
            eligibility_census(&[(p.owner.as_str(), material.as_str())], content)
        }
        _ => Vec::new(),
    };
    let eligible = matches!(&coverage, Coverage::Covered) && ineligible.is_empty();

    // The arm: ONE compile of the assembled fixed material, in the
    // scratch posture (the prereg's instrument). A posture that refused
    // setup leaves the arm unrun — the instrument verdict names it; no
    // silent fall-back to the bare-rustc instrument it replaces.
    let arm = match (&coverage, &assembled, posture) {
        (Coverage::Covered, Some(content), Some(posture)) => {
            Some(cargo_check_once(posture, content, RUSTC_DEADLINE))
        }
        _ => None,
    };

    let agreement = match (&prediction, &arm) {
        (Some(pred), Some(outcome)) => Some(*pred == outcome.verdict.is_compiled()),
        _ => None,
    };
    let _ = eligible; // the fold reads coverage + ineligible below

    PairEvidence {
        owner: p.owner.clone(),
        owner_domain: domain.to_string(),
        face_batch: p.face_batch,
        face_plan: p.face_plan,
        face_research: p.face_research,
        parse_buggy,
        parse_fixed,
        face_record_resolved: window_missed.is_none(),
        posture_feasible,
        region: "recorded-ride",
        arm_scope: "owner-material (the face is a prose record; its mechanism rides the owner's body)",
        coverage,
        prediction,
        arm,
        agreement,
        ineligible,
    }
}

/// Whether a record is in the re-open scoring population: assembly-covered
/// AND census-eligible (the prereg's population definition).
#[must_use]
fn is_reopen_eligible(r: &PairEvidence) -> bool {
    matches!(r.coverage, Coverage::Covered) && r.ineligible.is_empty()
}

/// The coverage decision: every leg must be runnable before the arm owes
/// anything (the round-2 honesty law — each gap names itself).
fn coverage_decision(
    parse_buggy: Option<bool>,
    parse_fixed: Option<bool>,
    window_missed: Option<&String>,
    posture_feasible: bool,
    domain: &'static str,
) -> Coverage {
    if parse_buggy.is_none() || parse_fixed.is_none() {
        Coverage::Uncovered {
            why: format!(
                "owner snippets unavailable in this build (domain {domain} not compiled or rule absent)"
            ),
        }
    } else if !parse_buggy.unwrap_or(false) || !parse_fixed.unwrap_or(false) {
        Coverage::Uncovered {
            why: "a snippet fails the corpus's standing parse gate — the material cannot assemble"
                .into(),
        }
    } else if let Some(missed_owner) = window_missed {
        Coverage::Uncovered {
            why: format!("face marker window unresolved in the owner's surface ({missed_owner})"),
        }
    } else if !posture_feasible {
        Coverage::Uncovered {
            why: "the joint posture leg does not resolve feasible — no arm is owed".into(),
        }
    } else {
        Coverage::Covered
    }
}

/// `syn::parse_file` — the corpus's standing parse gate.
/// Assemble the pair's fixed material (the coverage-side half of the
/// composition arm): typed refusal on an inner-attribute head.
fn assemble_pair_material(
    p: &crate::compose_screen::report::FixturePair,
    bank: &BTreeMap<SnippetKey, (String, String)>,
) -> Result<String, String> {
    let domain = domain_static(&p.owner_domain);
    let fixed = bank
        .get(&(domain.to_string(), p.owner.clone()))
        .map_or(String::new(), |(_, f)| f.clone());
    let label = format!(
        "{} (Batch {}, Plan {} / Research {})",
        p.owner, p.face_batch, p.face_plan, p.face_research
    );
    assemble_fixed_file(&label, &[(p.owner.as_str(), fixed.as_str())])
}

/// `syn::parse_file` — the corpus's standing parse gate.
#[must_use]
fn syn_parses(code: &str) -> bool {
    syn::parse_file(code).is_ok()
}

/// Compile the from-scratch reference (`--test`, the batch-entry
/// discipline) under the same deadline shape.
fn compile_reference(dir: &Path, stem: &str, content: &str) -> (ArmOutcome, PathBuf) {
    let path = dir.join(format!("{stem}.rs"));
    if std::fs::write(&path, content).is_err() {
        return (
            ArmOutcome {
                wall_ms: 0.0,
                verdict: ArmVerdict::SpawnRefused {
                    reason: "reference write failed".into(),
                },
            },
            path,
        );
    }
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let obj = dir.join(format!("{stem}_ref"));
    let mut cmd = Command::new(&rustc);
    cmd.args(["--edition", "2021", "--test", "--cap-lints=allow"])
        .arg("-o")
        .arg(&obj)
        .arg(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let start = Instant::now();
    let verdict = match cmd.output() {
        Ok(o) if o.status.success() => ArmVerdict::Compiled,
        Ok(_) => ArmVerdict::CompileFail {
            stderr_tail: "from-scratch reference compile failed (tail suppressed)".into(),
        },
        Err(e) => ArmVerdict::SpawnRefused {
            reason: format!("spawn {rustc}: {e}"),
        },
    };
    (
        ArmOutcome {
            wall_ms: wall_ms(start),
            verdict,
        },
        path,
    )
}

/// The G4 fold over the covered pairs.
#[must_use]
fn g4_summary(records: &[PairEvidence]) -> G4Summary {
    let mut covered = 0usize;
    let mut agreements = 0usize;
    let mut disagreements = 0usize;
    let mut rows = Vec::new();
    for r in records {
        match &r.coverage {
            Coverage::Covered => covered += 1,
            Coverage::Uncovered { why } => {
                rows.push(format!("UNCOVERED {} — {why}", r.owner));
            }
        }
        if r.agreement == Some(true) {
            agreements += 1;
        } else if r.agreement == Some(false) {
            disagreements += 1;
            let arm = r.arm.as_ref().map_or_else(
                || "arm-missing".to_string(),
                |a| format!("{} ({} ms)", a.verdict.class_name(), a.wall_ms),
            );
            rows.push(format!(
                "DISAGREEMENT {} ({} × Batch {}): prediction {} vs oracle {arm}",
                r.owner,
                r.owner_domain,
                r.face_batch,
                r.prediction.unwrap_or(false),
            ));
        }
    }
    let verdict = if disagreements == 0 && covered > 0 {
        "PASS"
    } else if covered == 0 {
        "NO-COVERAGE"
    } else {
        "FAIL"
    };
    G4Summary {
        covered,
        uncovered: records.len() - covered,
        agreements,
        disagreements,
        verdict,
        named_rows: rows,
    }
}

/// The G4 re-open fold (the prereg): eligible = covered ∧ census-eligible;
/// the bar is ZERO prediction-vs-oracle disagreements among eligible pairs;
/// deadline arms are instrument outcomes (capped, re-run, never
/// disagreements); the population floor refuses below 30; a refused
/// posture is its own verdict. Precedence: INSTRUMENT-REFUSED >
/// BELOW-FLOOR > FAIL-INSTRUMENT > FAIL > PASS.
#[must_use]
fn reopen_summary(
    records: &[PairEvidence],
    posture_refused: Option<&str>,
    instrument_invalid: bool,
    deadline_retried: Vec<String>,
) -> G4ReopenSummary {
    let mut eligible = 0usize;
    let mut ineligible_dep = 0usize;
    let mut ineligible_scaffold = 0usize;
    let mut ineligible_not_rust = 0usize;
    let mut agreements = 0usize;
    let mut disagreements = 0usize;
    let mut deadline_arms = 0usize;
    let mut rows: Vec<String> = Vec::new();
    for r in records {
        if !matches!(r.coverage, Coverage::Covered) {
            continue; // uncovered pairs are the old summary's rows
        }
        if !r.ineligible.is_empty() {
            for class in &r.ineligible {
                if class.starts_with("INELIGIBLE-DEP") {
                    ineligible_dep += 1;
                } else if class.starts_with("INELIGIBLE-SCAFFOLD") {
                    ineligible_scaffold += 1;
                } else {
                    ineligible_not_rust += 1;
                }
            }
            rows.push(format!(
                "REOPEN-INELIGIBLE {} — {}",
                r.owner,
                r.ineligible.join(", ")
            ));
            continue;
        }
        eligible += 1;
        match (&r.arm, r.agreement) {
            (Some(_), Some(true)) => agreements += 1,
            (Some(a), Some(false)) if matches!(a.verdict, ArmVerdict::CompileFail { .. }) => {
                disagreements += 1;
                rows.push(format!(
                    "REOPEN-DISAGREEMENT {} ({} x Batch {}): prediction {} vs oracle {} ({} ms)",
                    r.owner,
                    r.owner_domain,
                    r.face_batch,
                    r.prediction.unwrap_or(false),
                    a.verdict.class_name(),
                    a.wall_ms
                ));
            }
            (Some(a), _) if matches!(a.verdict, ArmVerdict::Timeout { .. }) => {
                deadline_arms += 1;
                rows.push(format!(
                    "REOPEN-DEADLINE {} — instrument outcome (never a disagreement)",
                    r.owner
                ));
            }
            _ => {}
        }
    }
    let verdict = if posture_refused.is_some() {
        "INSTRUMENT-REFUSED"
    } else if eligible < REOPEN_POPULATION_FLOOR {
        "BELOW-FLOOR"
    } else if instrument_invalid {
        "FAIL-INSTRUMENT"
    } else if disagreements > 0 {
        "FAIL"
    } else {
        "PASS"
    };
    let mut named_rows = rows;
    if let Some(why) = posture_refused {
        named_rows.insert(0, format!("REOPEN-INSTRUMENT-REFUSED — {why}"));
    }
    named_rows.extend(deadline_retried.iter().map(|d| format!("REOPEN-RETRY {d}")));
    G4ReopenSummary {
        population_floor: REOPEN_POPULATION_FLOOR,
        eligible,
        ineligible_dep,
        ineligible_scaffold,
        ineligible_not_rust,
        deadline_arms,
        deadline_retried,
        instrument_invalid,
        agreements,
        disagreements,
        verdict,
        named_rows,
    }
}

/// The cost fold (arm walls + the reference delta).
#[must_use]
fn cost_summary(records: &[PairEvidence], reference: Option<ArmOutcome>) -> CostSummary {
    let mut walls: Vec<f64> = records
        .iter()
        .filter_map(|r| r.arm.as_ref().map(|a| a.wall_ms))
        .collect();
    walls.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = walls.iter().sum();
    let (median, _) = percentile(&walls, 0.5);
    let (p95, p95_support) = percentile(&walls, 0.95);
    let (ref_s, delta) = match reference {
        Some(outcome) if outcome.verdict.is_compiled() && median > 0.0 => {
            let s = outcome.wall_ms / 1000.0;
            (Some(s), Some(s / (median / 1000.0)))
        }
        _ => (None, None),
    };
    CostSummary {
        arm_median_ms: median,
        arm_p95_ms: p95,
        arm_p95_tail_support: p95_support,
        arm_total_ms: total,
        arms_run: walls.len(),
        from_scratch_reference_s: ref_s,
        from_scratch_reference_source: FROM_SCRATCH_REFERENCE,
        delta,
    }
}

/// The console render (T3.3's line lives here verbatim — the score-bench
/// tail prints the same one from the persisted record).
fn render(
    out: &mut impl std::io::Write,
    record: &EvidenceRecord,
    record_path: &Path,
) -> std::io::Result<()> {
    let g4 = &record.g4;
    for r in record.pairs.iter().filter(|r| r.agreement == Some(false)) {
        if let Some(arm) = &r.arm {
            if let ArmVerdict::CompileFail { stderr_tail } = &arm.verdict {
                writeln!(
                    out,
                    "compose-evidence: oracle tail for {} (Batch {}): {}",
                    r.owner, r.face_batch, stderr_tail
                )?;
            }
        }
    }
    writeln!(
        out,
        "covered: {} / {} pair(s) — {} uncovered (named below)",
        g4.covered,
        record.pairs.len(),
        g4.uncovered
    )?;
    writeln!(
        out,
        "G4 agreement: {}/{} (zero disagreements = the bar) — {}",
        g4.agreements, g4.covered, g4.verdict
    )?;
    for row in &g4.named_rows {
        writeln!(out, "  {row}")?;
    }
    if let Some(deps) = &record.scratch_deps {
        let joined = deps
            .iter()
            .map(|d| format!("{} {} (resolved {})", d.crate_name, d.pin, d.resolved))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(out, "scratch posture: {joined}")?;
    }
    if let Some(ro) = &record.g4_reopen {
        writeln!(
            out,
            "G4 re-open (the .plans/453 prereg): eligible {}/{} covered (floor {}) — {} INELIGIBLE-DEP / {} SCAFFOLD / {} NOT-RUST",
            ro.eligible,
            g4.covered,
            ro.population_floor,
            ro.ineligible_dep,
            ro.ineligible_scaffold,
            ro.ineligible_not_rust
        )?;
        writeln!(
            out,
            "G4 re-open bar (zero prediction-vs-oracle disagreements among eligible): {}/{} — deadline arms {} (cap {}) — {}",
            ro.agreements, ro.eligible, ro.deadline_arms, REOPEN_DEADLINE_CAP, ro.verdict
        )?;
        for row in &ro.named_rows {
            writeln!(out, "  {row}")?;
        }
    }
    let cost = &record.cost;
    write!(
        out,
        "cost: arm median {:.0} ms / p95 {:.0} ms (tail support {}) over {} arm(s); total {:.1} s",
        cost.arm_median_ms,
        cost.arm_p95_ms,
        cost.arm_p95_tail_support,
        cost.arms_run,
        cost.arm_total_ms / 1000.0
    )?;
    match (cost.from_scratch_reference_s, cost.delta) {
        (Some(s), Some(d)) => writeln!(
            out,
            " — from-scratch reference ({}) {:.1} s — delta {d:.0}x",
            cost.from_scratch_reference_source, s
        )?,
        (Some(s), None) => writeln!(
            out,
            " — from-scratch reference ({}) {:.1} s — delta undefined (zero arm median)",
            cost.from_scratch_reference_source, s
        )?,
        (None, _) => writeln!(
            out,
            " — from-scratch reference SKIPPED ({})",
            cost.from_scratch_reference_source
        )?,
    }
    writeln!(out, "{}", compose_mass_line(&record.compose_mass))?;
    writeln!(
        out,
        "mining feed: {} row(s) written, {} skipped (existing) — {}/",
        record.mining_written, record.mining_skipped_existing, MINING_DIR_RELPATH
    )?;
    writeln!(
        out,
        "record: {} (schema {})",
        record_path.display(),
        record.schema
    )?;
    Ok(())
}

// ── compose-mass (T3.3) ─────────────────────────────────────────────────

/// The canonical compose-mass line (LEVEL counters only). Absence reads
/// named-absent at the call sites — never a silent zero.
#[must_use]
pub fn compose_mass_line(mass: &ComposeMass) -> String {
    format!(
        "compose-mass: evidence-backed {} pairs ({} assembly-covered, {} gate-only) over {} rules — ratio {:.2}",
        mass.k, mass.m, mass.n, mass.c, mass.ratio
    )
}

/// Read the persisted record's compose-mass counters (`None` = no record
/// or an unreadable one — the score-bench tail prints named-absent).
#[must_use]
pub fn compose_mass_counters(root: &Path) -> Option<ComposeMass> {
    #[derive(Deserialize)]
    struct MassOnly {
        compose_mass: ComposeMass,
    }
    let bytes = std::fs::read(root.join(EVIDENCE_RELPATH)).ok()?;
    serde_json::from_slice::<MassOnly>(&bytes)
        .ok()
        .map(|m| m.compose_mass)
}

// ── mining-queue feed (T3.4) ────────────────────────────────────────────

/// One mining candidate: an undecidable rule-rule pair the typed prefilter
/// admitted.
#[derive(Debug, Clone, Serialize)]
pub struct MiningCandidate {
    pub a: String,
    pub a_domain: &'static str,
    pub b: String,
    pub b_domain: &'static str,
    pub score: u32,
    pub omitted: Vec<&'static str>,
}

/// The top undecidable rule-rule candidates over a signature set: the
/// inverted-token prefilter (≥ 2 shared territory tokens — the cheap
/// typed cut), the screen over survivors, the Issue-940 tie law
/// (score desc, corpus order, id), capped at [`MINING_QUEUE_CAP`].
///
/// Pure over the signatures — no registry build, no I/O (the gate battery
/// drives this with synthetic registries).
#[must_use]
pub fn mining_candidates_from(sigs: &[RuleSignature]) -> Vec<MiningCandidate> {
    // Inverted token index → pair co-occurrence counts.
    let mut inverted: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, s) in sigs.iter().enumerate() {
        for t in &s.tokens {
            inverted.entry(t.as_str()).or_default().push(i);
        }
    }
    let mut co: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for list in inverted.values() {
        if list.len() < 2 {
            continue;
        }
        for (x, &i) in list.iter().enumerate() {
            for &j in list.iter().skip(x + 1) {
                let key = if i < j { (i, j) } else { (j, i) };
                *co.entry(key).or_default() += 1;
            }
        }
    }
    let mut candidates: Vec<MiningCandidate> = Vec::new();
    for ((i, j), shared) in co {
        if shared < TOKEN_PREFILTER_MIN {
            continue;
        }
        let (a, b) = (&sigs[i], &sigs[j]);
        // Only UNDECIDABLE pairs queue — a refused pair is settled, a
        // compose-compatible pair is already adjudicated by the screen.
        if let Verdict::Undecidable { omitted } = screen_pair(a, b) {
            candidates.push(MiningCandidate {
                a: a.rule_id.clone(),
                a_domain: a.domain,
                b: b.rule_id.clone(),
                b_domain: b.domain,
                score: score_face_rule(&a.tokens, b),
                omitted,
            });
        }
    }
    candidates.sort_by(|x, y| {
        y.score
            .cmp(&x.score)
            .then_with(|| x.a.cmp(&y.a))
            .then_with(|| x.b.cmp(&y.b))
    });
    candidates.truncate(MINING_QUEUE_CAP);
    candidates
}

/// The content-addressed row id for a candidate (blake3 over the canonical
/// pair line — idempotent per content, the corpus-gap lane shape).
#[must_use]
fn candidate_digest(c: &MiningCandidate) -> String {
    let h = blake3::hash(format!("compose-screen-v1\n{}\n{}\n", c.a, c.b).as_bytes());
    h.to_hex()[..8].to_string()
}

/// Row-name component sanitizer (rule ids are kebab; be defensive anyway).
#[must_use]
fn sanitize_row_component(rule_id: &str) -> String {
    rule_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Write the intake rows (idempotent: an existing row is skipped).
/// Returns `(written, skipped_existing)`.
fn emit_mining_rows(reg: &crate::compose_screen::report::Registry) -> (usize, usize) {
    let candidates = mining_candidates_from(&reg.sigs);
    if candidates.is_empty() {
        return (0, 0);
    }
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let dir = root.join(MINING_DIR_RELPATH);
    if std::fs::create_dir_all(&dir).is_err() {
        return (0, 0);
    }
    let mut written = 0usize;
    let mut skipped = 0usize;
    for c in &candidates {
        let digest = candidate_digest(c);
        let path = dir.join(format!(
            "compose-screen-{}__{}-{}.md",
            sanitize_row_component(&c.a),
            sanitize_row_component(&c.b),
            digest
        ));
        if path.is_file() {
            skipped += 1;
            continue;
        }
        let omitted = c.omitted.join(", ");
        let body = format!(
            "# compose-screen: {} × {} — undecidable, high territory overlap\n\n\
             - **score:** {} (shared territory tokens ≥ {TOKEN_PREFILTER_MIN})\n\
             - **domains:** {} × {}\n\
             - **omitted:** {omitted}\n\
             - **digest:** {digest}\n\
             - **captured:** by `cargo refine compose-evidence` (plan 453 T3.4, report-only)\n\n\
             The compose screen leaves this rule-rule pair UNDECIDABLE: the typed legs look\n\
             composable but the corpus records no region evidence for the pair. The ask is an\n\
             AUTHORING adjudication (a compose/not note at the next touch of either rule), never\n\
             an automatic merge. Screen discipline: dual evidence, dedup grep, owner\n\
             adjudication — the same battery the face records went through.\n",
            c.a, c.b, c.score, c.a_domain, c.b_domain
        );
        if std::fs::write(&path, body).is_ok() {
            written += 1;
        }
    }
    (written, skipped)
}

/// The `--misses` queue section (the corpus-gap lane shape): parse the row
/// names, order newest-first, render the table. `None` when nothing is
/// queued — the expected state, skipped silently.
#[must_use]
pub fn misses_section(root: &Path, limit: Option<usize>) -> Option<String> {
    let dir = root.join(MINING_DIR_RELPATH);
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut rows: Vec<(String, Option<std::time::SystemTime>)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name()?.to_string_lossy().to_string();
        // `compose-screen-{a}__{b}-{digest8}.md` — the row name IS the data.
        let stem = name.strip_prefix("compose-screen-")?.strip_suffix(".md")?;
        let Some((pair, _digest)) = stem.rsplit_once('-') else {
            continue;
        };
        let mtime = entry.metadata().ok().and_then(|m| m.modified().ok());
        rows.push((pair.replace("__", " × "), mtime));
    }
    if rows.is_empty() {
        return None;
    }
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let total = rows.len();
    let mut out = String::with_capacity(64 + rows.len() * 48);
    let _ = write!(
        out,
        "## Compose-screen mining intake (plan 453 T3.4)\n\
         \n\
         {total} queued candidate(s) — undecidable rule-rule pairs with ≥ {TOKEN_PREFILTER_MIN} shared territory tokens\n\
         One row per (pair, content digest): re-running against the same corpus queues nothing.\n\
         \n\
         | rank | pair |\n|---|---|\n"
    );
    for (i, (pair, _)) in rows.iter().enumerate() {
        if let Some(n) = limit {
            if i >= n {
                break;
            }
        }
        let _ = writeln!(out, "| {} | {} |", i + 1, pair);
    }
    Some(out)
}

// ── tests (pure halves — no rustc, no registry build) ───────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compose_screen::signature::Benchability;

    #[test]
    fn module_name_sanitizes_kebab_and_leading_digits() {
        assert_eq!(
            module_name("bounded-batch-buffer-pool"),
            "bounded_batch_buffer_pool"
        );
        assert_eq!(module_name("9-lives"), "m9_lives");
        assert_eq!(module_name("odd/space id"), "odd_space_id");
    }

    #[test]
    fn assemble_wraps_each_material_and_refuses_inner_attrs() {
        let out = assemble_fixed_file("pair-a", &[("rule-one", "fn a() {}\n")]).unwrap();
        assert!(out.contains("mod rule_one {"));
        assert!(out.contains("fn a() {}"));
        assert!(out.contains("pair: pair-a"));
        let err = assemble_fixed_file("pair-b", &[("rule-two", "#![no_std]\nfn b() {}\n")]);
        assert!(err.is_err(), "inner attribute must refuse");
    }

    #[test]
    fn assemble_is_deterministic() {
        let a = assemble_fixed_file("p", &[("x", "fn f() {}\n")]).unwrap();
        let b = assemble_fixed_file("p", &[("x", "fn f() {}\n")]).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn stderr_tail_bounds_to_the_last_lines() {
        let mut s = String::new();
        for i in 0..20 {
            let _ = writeln!(s, "line{i}");
        }
        let tail = stderr_tail(&s);
        assert_eq!(tail.lines().count(), STDERR_TAIL_LINES);
        assert!(tail.ends_with("line19"));
    }

    #[test]
    fn percentile_never_lands_on_n_and_reports_support() {
        let v: Vec<f64> = (1..=100).map(f64::from).collect();
        let (p50, sup50) = percentile(&v, 0.5);
        assert_eq!(p50, 50.0);
        assert_eq!(sup50, 51, "tail support = n - idx (values 50..=100)");
        let (p95, sup95) = percentile(&v, 0.95);
        assert_eq!(p95, 95.0);
        assert_eq!(sup95, 6);
        // n ≤ 1/(1-p): the index lands on n-1 — the support says so.
        let small: Vec<f64> = (1..=5).map(f64::from).collect();
        let (max, sup) = percentile(&small, 0.95);
        assert_eq!(max, 5.0);
        assert_eq!(sup, 1);
    }

    #[test]
    fn arm_verdict_classes_are_grep_stable() {
        assert_eq!(ArmVerdict::Compiled.class_name(), "compiled");
        assert_eq!(
            ArmVerdict::CompileFail {
                stderr_tail: String::new()
            }
            .class_name(),
            "compile-fail"
        );
    }

    #[test]
    fn compose_mass_line_carries_the_level_counters() {
        let mass = ComposeMass {
            k: 44,
            m: 41,
            n: 3,
            c: 40,
            ratio: 1.1,
        };
        let line = compose_mass_line(&mass);
        assert!(line.contains("evidence-backed 44 pairs"));
        assert!(line.contains("41 assembly-covered"));
        assert!(line.contains("3 gate-only"));
        assert!(line.contains("over 40 rules"));
        assert!(line.contains("ratio 1.10"));
    }

    #[test]
    fn g4_fold_counts_agreements_and_names_uncovered() {
        let mk = |pred: Option<bool>, arm: Option<ArmOutcome>, cov: Coverage| -> PairEvidence {
            let agreement = match (pred, &arm) {
                (Some(p), Some(a)) => Some(p == a.verdict.is_compiled()),
                _ => None,
            };
            PairEvidence {
                owner: "r".into(),
                owner_domain: "rust_perf".into(),
                face_batch: 1,
                face_plan: 1,
                face_research: 1,
                parse_buggy: Some(true),
                parse_fixed: Some(true),
                face_record_resolved: true,
                posture_feasible: true,
                region: "recorded-ride",
                arm_scope: "test",
                coverage: cov,
                prediction: pred,
                arm,
                agreement,
                ineligible: Vec::new(),
            }
        };
        let compiled = ArmOutcome {
            wall_ms: 1.0,
            verdict: ArmVerdict::Compiled,
        };
        let failed = ArmOutcome {
            wall_ms: 1.0,
            verdict: ArmVerdict::CompileFail {
                stderr_tail: "x".into(),
            },
        };
        let records = vec![
            mk(Some(true), Some(compiled), Coverage::Covered),
            mk(Some(true), Some(failed), Coverage::Covered),
            mk(
                None,
                None,
                Coverage::Uncovered {
                    why: "snippet missing".into(),
                },
            ),
        ];
        let g4 = g4_summary(&records);
        assert_eq!(g4.covered, 2);
        assert_eq!(g4.uncovered, 1);
        assert_eq!(g4.agreements, 1);
        assert_eq!(g4.disagreements, 1);
        assert_eq!(g4.verdict, "FAIL");
        assert!(g4.named_rows.iter().any(|r| r.contains("DISAGREEMENT r")));
        assert!(g4.named_rows.iter().any(|r| r.contains("UNCOVERED r")));
    }

    #[test]
    fn g4_no_coverage_is_its_own_verdict() {
        let records: Vec<PairEvidence> = Vec::new();
        assert_eq!(g4_summary(&records).verdict, "NO-COVERAGE");
    }

    #[test]
    fn candidate_digest_is_content_addressed_and_stable() {
        let c = MiningCandidate {
            a: "rule-a".into(),
            a_domain: "rust_perf",
            b: "rule-b".into(),
            b_domain: "rust_perf",
            score: 5,
            omitted: vec!["region-evidence-unrecorded"],
        };
        let d1 = candidate_digest(&c);
        let d2 = candidate_digest(&c);
        assert_eq!(d1, d2);
        assert_eq!(d1.len(), 8);
    }

    #[test]
    fn mining_prefilter_needs_two_shared_tokens() {
        // a × b share {cache, pool} → undecidable → queued.
        // a × c and b × c share only {cache} → prefiltered out.
        let sig = |id: &str, idx: usize, toks: &[&str]| RuleSignature {
            rule_id: id.to_string(),
            domain: "rust_perf",
            categories: Vec::new(),
            shape_bits: None,
            benchability: Benchability::Unmeasured,
            tokens: toks.iter().map(|t| (*t).to_string()).collect(),
            corpus_index: idx,
        };
        let sigs = vec![
            sig("rule-a", 0, &["cache", "pool", "alpha"]),
            sig("rule-b", 1, &["cache", "pool", "beta"]),
            sig("rule-c", 2, &["cache", "gamma", "delta"]),
        ];
        let cands = mining_candidates_from(&sigs);
        assert_eq!(cands.len(), 1, "the 1-token pairs must prefilter out");
        assert_eq!(cands[0].a, "rule-a");
        assert_eq!(cands[0].b, "rule-b");
        assert!(cands[0].score >= 2);
        assert!(cands[0].omitted.contains(&"region-evidence-unrecorded"));
    }

    #[test]
    fn mining_cap_holds() {
        // 30 rules over 6 token groups — far more undecidable pairs than
        // the cap; the queue never exceeds MINING_QUEUE_CAP.
        let sigs: Vec<RuleSignature> = (0..30)
            .map(|i| RuleSignature {
                rule_id: format!("rule-{i:02}"),
                domain: "rust_perf",
                categories: Vec::new(),
                shape_bits: None,
                benchability: Benchability::Unmeasured,
                tokens: (0..5).map(|t| format!("tok{}x{}", i % 6, t)).collect(),
                corpus_index: i,
            })
            .collect();
        assert!(mining_candidates_from(&sigs).len() <= MINING_QUEUE_CAP);
    }

    #[test]
    fn record_schema_name_is_pinned() {
        assert_eq!(EvidenceRecord::SCHEMA, "compose_evidence_v1");
    }

    #[test]
    fn compose_mass_counters_reads_the_persisted_record() {
        let dir =
            std::env::temp_dir().join(format!("compose-evidence-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("tmp dir");
        let mass = ComposeMass {
            k: 44,
            m: 40,
            n: 4,
            c: 40,
            ratio: 1.1,
        };
        let record = EvidenceRecord {
            schema: EvidenceRecord::SCHEMA,
            generated_epoch_secs: 1,
            rustc: "test".into(),
            pairs: Vec::new(),
            g4: G4Summary {
                covered: 40,
                uncovered: 4,
                agreements: 30,
                disagreements: 10,
                verdict: "FAIL",
                named_rows: Vec::new(),
            },
            cost: CostSummary {
                arm_median_ms: 70.0,
                arm_p95_ms: 70.4,
                arm_p95_tail_support: 3,
                arm_total_ms: 2672.0,
                arms_run: 40,
                from_scratch_reference_s: None,
                from_scratch_reference_source: FROM_SCRATCH_REFERENCE,
                delta: None,
            },
            compose_mass: mass.clone(),
            mining_written: 12,
            mining_skipped_existing: 0,
            scratch_deps: None,
            g4_reopen: None,
        };
        let path = dir.join(EVIDENCE_RELPATH);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("parent");
        }
        std::fs::write(&path, serde_json::to_string(&record).expect("ser")).expect("write");
        // The reader resolves EVIDENCE_RELPATH under the GIVEN root — point
        // it at the test dir by joining the relative path ourselves (the
        // reader joins the same constant, so the file must sit at
        // `<dir>/.refine/compose_evidence.json`).
        let read = compose_mass_counters(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(read, Some(mass));
        // Absence reads None (named-absent at the callers), never a zero.
        let empty = dir.join("nothing");
        assert_eq!(compose_mass_counters(&empty), None);
    }
    // ── the G4 re-open census + fold (the .plans/453 prereg fixtures) ──

    fn wrap_as(owner: &str, snippet: &str) -> String {
        assemble_fixed_file(owner, &[(owner, snippet)]).expect("assemble")
    }

    impl PairEvidence {
        /// Fixture helper: rename the owner.
        fn with_owner(mut self, owner: String) -> Self {
            self.owner = owner;
            self
        }
    }

    #[test]
    fn census_e1_names_only_non_pinned_dep_roots() {
        // Pinned roots pass: std + the three named offenders.
        let ok = wrap_as(
            "a",
            "use std::collections::HashMap;\nuse rayon::prelude::*;\nuse rustc_hash::FxHashMap;\nuse memchr::memchr;\nfn f() {}\n",
        );
        assert_eq!(
            eligibility_census(&[("a", "use memchr::memchr;\nfn f() {}\n")], &ok),
            [] as [String; 0]
        );
        // A non-pinned external root is INELIGIBLE-DEP, named.
        let bad = wrap_as("b", "use tokio::runtime::Runtime;\nfn g() {}\n");
        let classes = eligibility_census(&[("b", "fn g() {}\n")], &bad);
        assert!(
            classes.iter().any(|c| c == "INELIGIBLE-DEP(tokio)"),
            "named classes: {classes:?}"
        );
        // Intra roots never count as external.
        let intra = wrap_as(
            "c",
            "use crate::h;\nuse self::i;\nuse super::j;\nfn k() {}\n",
        );
        assert_eq!(
            eligibility_census(&[("c", "fn k() {}\n")], &intra),
            [] as [String; 0]
        );
    }

    #[test]
    fn census_e2_names_the_module_level_let_class() {
        let classes = eligibility_census(
            &[("d", "fn h() {}\nlet notes = \"marker\";\n")],
            "unparseable @@@ assembly",
        );
        // The assembly does not parse at item granularity -> the scaffold
        // class; the material is Rust at all, so NOT-RUST never fires.
        assert!(
            classes
                .iter()
                .any(|c| c == "INELIGIBLE-SCAFFOLD(assembly-parse)"),
            "named classes: {classes:?}"
        );
        assert!(!classes.iter().any(|c| c.contains("NOT-RUST")));
        // The let class on an assembly that DOES parse is impossible for a
        // file-scoped let (it fails parse first) — the text scan is the
        // direct-material safety net; exercise it through the failing path.
        assert!(has_file_scope_let("fn h() {}\nlet x = 1;\n"));
        assert!(!has_file_scope_let("fn h() { let x = 1; }\n"));
        assert!(!has_file_scope_let("// let commented = 1;\nfn h() {}\n"));
    }

    #[test]
    fn census_e3_not_rust_is_its_own_class() {
        let classes = eligibility_census(&[("e", "this is not rust @@@ ---")], "@@@ also not");
        assert!(
            classes.iter().any(|c| *c == "INELIGIBLE-NOT-RUST"),
            "named classes: {classes:?}"
        );
    }

    fn reopen_record(pred: bool, arm: ArmOutcome, ineligible: Vec<String>) -> PairEvidence {
        PairEvidence {
            owner: "r".into(),
            owner_domain: "rust_perf".into(),
            face_batch: 1,
            face_plan: 1,
            face_research: 1,
            parse_buggy: Some(true),
            parse_fixed: Some(true),
            face_record_resolved: true,
            posture_feasible: true,
            region: "recorded-ride",
            arm_scope: "test",
            coverage: Coverage::Covered,
            prediction: Some(pred),
            agreement: Some(pred == arm.verdict.is_compiled()),
            arm: Some(arm),
            ineligible,
        }
    }

    #[test]
    fn reopen_fold_pass_is_zero_disagreements_over_eligible() {
        let records: Vec<PairEvidence> = (0..30)
            .map(|i| {
                reopen_record(
                    true,
                    ArmOutcome {
                        wall_ms: 1.0,
                        verdict: ArmVerdict::Compiled,
                    },
                    Vec::new(),
                )
                .with_owner(format!("r{i}"))
            })
            .collect();
        let ro = reopen_summary(&records, None, false, Vec::new());
        assert_eq!(ro.eligible, 30);
        assert_eq!(ro.disagreements, 0);
        assert_eq!(ro.verdict, "PASS");
    }

    #[test]
    fn reopen_fold_below_floor_refuses_loud() {
        let records: Vec<PairEvidence> = (0..5)
            .map(|i| {
                reopen_record(
                    true,
                    ArmOutcome {
                        wall_ms: 1.0,
                        verdict: ArmVerdict::Compiled,
                    },
                    Vec::new(),
                )
                .with_owner(format!("r{i}"))
            })
            .collect();
        let ro = reopen_summary(&records, None, false, Vec::new());
        assert_eq!(ro.verdict, "BELOW-FLOOR");
    }

    #[test]
    fn reopen_fold_deadline_is_never_a_disagreement_and_caps() {
        // Two deadlines are loud instrument outcomes; the verdict stays
        // governed by the remaining eligible arms' agreements.
        let mut records: Vec<PairEvidence> = (0..30)
            .map(|i| {
                if i < 2 {
                    reopen_record(
                        true,
                        ArmOutcome {
                            wall_ms: 30_000.0,
                            verdict: ArmVerdict::Timeout { secs: 30 },
                        },
                        Vec::new(),
                    )
                } else {
                    reopen_record(
                        true,
                        ArmOutcome {
                            wall_ms: 1.0,
                            verdict: ArmVerdict::Compiled,
                        },
                        Vec::new(),
                    )
                }
                .with_owner(format!("r{i}"))
            })
            .collect();
        let ro = reopen_summary(&records, None, false, Vec::new());
        assert_eq!(ro.deadline_arms, 2);
        assert_eq!(ro.disagreements, 0);
        assert_eq!(ro.verdict, "PASS");
        // A disagreement fires the falsifier even beside deadlines.
        records[5].arm = Some(ArmOutcome {
            wall_ms: 2.0,
            verdict: ArmVerdict::CompileFail {
                stderr_tail: "E0425".into(),
            },
        });
        records[5].agreement = Some(false);
        let ro = reopen_summary(&records, None, false, Vec::new());
        assert_eq!(ro.disagreements, 1);
        assert_eq!(ro.verdict, "FAIL");
    }

    #[test]
    fn reopen_fold_instrument_refused_and_invalid_verdicts() {
        let records: Vec<PairEvidence> = (0..30)
            .map(|i| {
                reopen_record(
                    true,
                    ArmOutcome {
                        wall_ms: 1.0,
                        verdict: ArmVerdict::Compiled,
                    },
                    Vec::new(),
                )
                .with_owner(format!("r{i}"))
            })
            .collect();
        let refused = reopen_summary(&records, Some("prebuild timeout"), false, Vec::new());
        assert_eq!(refused.verdict, "INSTRUMENT-REFUSED");
        let invalid = reopen_summary(&records, None, true, Vec::new());
        assert_eq!(invalid.verdict, "FAIL-INSTRUMENT");
    }

    #[test]
    fn reopen_fold_ineligible_pairs_leave_the_population_named() {
        let mut records: Vec<PairEvidence> = (0..32)
            .map(|i| {
                let ineligible = match i.cmp(&2) {
                    std::cmp::Ordering::Less => vec!["INELIGIBLE-DEP(tokio)".to_string()],
                    std::cmp::Ordering::Equal => {
                        vec!["INELIGIBLE-SCAFFOLD(let:m)".to_string()]
                    }
                    std::cmp::Ordering::Greater => Vec::new(),
                };
                reopen_record(
                    true,
                    ArmOutcome {
                        wall_ms: 1.0,
                        verdict: ArmVerdict::Compiled,
                    },
                    ineligible,
                )
                .with_owner(format!("r{i}"))
            })
            .collect();
        records.truncate(32);
        let ro = reopen_summary(&records, None, false, Vec::new());
        assert_eq!(ro.eligible, 29);
        assert_eq!(ro.ineligible_dep, 2);
        assert_eq!(ro.ineligible_scaffold, 1);
        assert_eq!(ro.verdict, "BELOW-FLOOR"); // 29 < 30 — the floor holds
        assert!(
            ro.named_rows
                .iter()
                .any(|r| r.contains("REOPEN-INELIGIBLE r0"))
        );
    }

    #[test]
    fn locked_version_reads_the_scratch_lock() {
        let lock = "version = 4\n[[package]]\nname = \"memchr\"\nversion = \"2.8.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n[[package]]\nname = \"rayon\"\nversion = \"1.12.0\"\n";
        assert_eq!(locked_version(lock, "memchr").as_deref(), Some("2.8.4"));
        assert_eq!(locked_version(lock, "rayon").as_deref(), Some("1.12.0"));
        assert_eq!(locked_version(lock, "absent"), None);
    }
}
