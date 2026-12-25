//! `--fix --verify` — the compile gate as tooling (Issue 015).
//!
//! The Bench 019 §G5 real-file run proved the manual compile gate is the
//! real safety net for parse-only proposers: run 1 wrote 30 edits, 6 errors
//! in 4 files; the proposers were hardened at root cause; run 2 landed
//! clean. But the hardened gates are deliberately CONSERVATIVE because
//! `--fix` is parse-only — the usize gate skips plain-path capacity bounds
//! (consts, associated consts, locals) even when they are `usize` in
//! context, and `redundant_closure` stays demoted because fn-path rewrites
//! lose call-site coercions.
//!
//! This module closes the loop IN the tool: apply → `cargo check
//! --all-targets` → map rustc's JSON errors back to files + lines →
//! revert ONLY the offending edits (line-matched span-level; whole-file as
//! the fallback) → re-check → report. With rustc backing the revert, the
//! parse-only gates can be loosened under `--verify` (plain-path capacity
//! bounds attempted; `redundant_closure` restored behind
//! [`crate::domains::clippy_lints::proposers::VERIFY_LINTS`]).
//!
//! This is the `rust_perf_verify` / `clippy_verify` pattern (already
//! shipped, opt-in) applied to the EDIT path instead of the draft path.
//!
//! ## The verify loop
//!
//! 1. **Baseline** — `cargo check` on the UNMODIFIED tree. If it already
//!    fails, abort + write nothing (a broken tree cannot host a
//!    verification; errors would be unattributable).
//! 2. **Write** — splice + write every fixed file.
//! 3. **Check** — `cargo check --all-targets --message-format=json`
//!    (`--all-targets` because edit sites live in `#[cfg(test)]` code too
//!    — `collapse_detector`'s `N_TRACES` const, caught by the G5 run;
//!    plain `cargo check` would "verify" them without compiling them).
//! 4. **Attribute** — parse error-level diagnostics → `(file, line-range)`
//!    set. For each edited file with error lines:
//!    - edits whose final-source line falls inside an error span are the
//!      suspects → **span-level revert**: the edit's replacement text is
//!      located on the error line (validated byte-exact against the
//!      recorded replacement; any mismatch degrades to whole-file), and
//!      the recorded original text is spliced back;
//!    - no edit on the error lines (e.g. a signature change breaking a
//!      caller elsewhere in the same file) → **whole-file revert**.
//! 5. **Cascade rule** — if errors point ONLY at files we did not edit,
//!    the culprit is an edit's semantic ripple (a changed signature used
//!    across files) and cannot be attributed: revert ALL edited files
//!    whole. Conservative by design — the tool's promise is "kept edits
//!    compile", not "kept edits are maximally many".
//! 6. Loop (bounded by the edit count) until a clean check or everything
//!    is reverted.
//!
//! ## The i250 cfg-gate escalation
//!
//! The loop's posture is whatever `--verify-args` spells — by default the
//! crate's default features, which compile cfg-gated modules to NOTHING
//! (the green-zero class). A kept edit inside such a module therefore
//! read "verified" uncompiled — the defect classes the 2026-11-24 fleet
//! census mined (deref-drops in `cfg(cuda)` verifier code, `const fn`
//! rewrites behind feature gates, ...) all landed through exactly that
//! hole. The AUTO posture now escalates: when no `--verify-args` is
//! passed and an edited file carries a cfg region the posture cannot
//! provably compile ([`cfg_gate_escalation_packages`]), that package's
//! checks (baseline + rounds) run with `--all-features` — the baseline
//! runs at the escalated posture INSTEAD of the default one, so the
//! clean path costs no extra check. A package whose escalated baseline
//! does not compile (pre-existing all-features breakage) falls back to
//! the default posture mid-verify and keeps the incumbent semantics +
//! the post-verify audits; the fallback is disclosed on the report,
//! never a refusal. Demote: `RIIR_REFINE_VERIFY_ALL_FEATURES=0` (the
//! exact literal). A caller-passed `--verify-args` owns the posture —
//! no escalation.
//!
//! ## Failure-mode honesty
//!
//! - Interrupted mid-verify (Ctrl-C): the tree holds exactly what
//!   `--fix --write` would have produced — never worse than the
//!   non-verify path, but unverified.
//! - `cargo check` fails to RUN (bad `--verify-args`, broken manifest):
//!   all edits are reverted + the error reported — unverified writes are
//!   never left behind by a failed verification.
//! - A check that exits non-zero with NO attributable diagnostics (the
//!   cargo process killed mid-run — OOM, user kill — output lost, or a
//!   cargo-level refusal that emitted artifact JSON): the same refusal as
//!   the arm above. A killed re-check is indistinguishable from a clean
//!   pass on the JSON alone and USED to read as one — every kept edit
//!   would have ridden an incomplete verification (katgpt-rs Issue 841).
//!   The exit status is the completion sentinel: no keep may ride a
//!   check that did not complete ([`check_verdict`]).
//! - Warnings do not fail the check (no `-D warnings`): verification
//!   proves the edits COMPILE, not that they are warning-free.
//! - `--all-targets` still skips targets whose manifest row carries
//!   `required-features` the invocation's posture does not enable — the
//!   target compiles to NOTHING and a kept edit there reads "verified"
//!   uncompiled (the `bench_694` casualty, katgpt-rs `877d477cc`). The
//!   post-verify required-features audit (P43, [`required_features_unverified_edits`])
//!   names those edits — and files no target covers at all — report-only,
//!   the same disclosure discipline as the cfg audit below.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;

// Plan 019 T0.3: the subprocess + path-walk substrate moved to
// `compile_oracle` so the `rustc_errors` driver can consume it without the
// `latent_retrieval` tree. Re-exported here for back-compat — the bin and
// Re-exported here for back-compat — the bin and
// the tests reach them through `fix_verify::`.
pub use crate::compile_oracle::{
    CARGO_SPAWN_FAIL_PREFIX, CheckRunner, CheckVerdict, PackageGraph, check_verdict,
    owning_package_root, resolve_reported_path, workspace_root,
};

/// One `verify()` prelude's package bookkeeping: the owning-package roots
/// (sorted), the touched-file → package index, and each package's derived
/// required-features gap (Issue 259 T3).
type PkgBaseline = (Vec<PathBuf>, Vec<usize>, HashMap<PathBuf, Vec<String>>);

/// One edit, positioned for revert: its final-source line, its replacement
/// text (to locate it on the error line), and the original text to restore.
#[derive(Debug, Clone)]
pub struct EditAtLine {
    pub rule_id: String,
    /// 1-based line of the edit in the FINAL (fixed) source.
    pub final_line: usize,
    /// The spliced-in replacement text (used to locate + validate the
    /// span before reverting).
    pub replacement: String,
    /// The original source text of the replaced span (put back on revert).
    pub restore: String,
    /// Issue 148 T-b: the rejected candidate set captured at edit time —
    /// the matcher's proposed rule ids for the span minus this edit's
    /// rule. Carried so the POST-VERIFY record path (which sees edits only
    /// after the gate) can stamp the label. Empty = no candidate set was
    /// resolved (span not found / non-latent build) — recorded as `None`,
    /// never as an erasing `Some(&[])`.
    pub rejected: Vec<String>,
}

/// One file's fix, ready for verification: the original text, the fixed
/// text, and the positioned edit records.
#[derive(Debug, Clone)]
pub struct FileEditSet {
    pub path: PathBuf,
    pub original: String,
    pub fixed: String,
    pub edits: Vec<EditAtLine>,
}

/// A revert that happened, for the report.
#[derive(Debug, Clone)]
pub struct RevertRecord {
    pub path: PathBuf,
    pub rule_id: String,
    pub line: usize,
    /// `true` when the whole file went back to its original (either no
    /// edit matched the error lines, or the span-level validation failed).
    pub whole_file: bool,
    /// Plan 462 T2.2: `true` when the verify loop's behavioral leg reverted
    /// this edit — it compiled but computed differently over the battery.
    /// Downstream consumers MUST classify it beside (never as) a compile-gate
    /// revert (the T4.2 ordering law: the behavioral verdict precedes the
    /// quality/attestation stamps).
    pub behavioral: bool,
    /// The behavioral counterexample when `behavioral` (byte-bounded): the
    /// battery input + both sides' outputs/crash classes + the battery
    /// digest the divergence was scored against (the T5.1 intake row's
    /// identity fields). `None` on every other revert class.
    pub counterexample: Option<BehavCounterexample>,
}

/// A behavioral counterexample, byte-bounded (T2.2): each field is truncated
/// to [`BEHAV_FIELD_MAX_BYTES`] so a long string output cannot bloat the
/// record or the downstream intake row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BehavCounterexample {
    pub input: String,
    pub original: String,
    pub candidate: String,
    pub battery_digest: String,
}

/// The per-field byte bound for a [`BehavCounterexample`] (the steer-side
/// `FIELD_MAX_BYTES` convention at the same order of magnitude; the digest
/// is a fixed 64-hex and never truncated).
pub const BEHAV_FIELD_MAX_BYTES: usize = 512;

/// Truncate a counterexample field on a char boundary (the steer guidance
/// builder's bounded-field shape).
#[must_use]
pub fn bounded_field(s: &str) -> String {
    if s.len() <= BEHAV_FIELD_MAX_BYTES {
        return s.to_string();
    }
    let mut end = BEHAV_FIELD_MAX_BYTES;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = s[..end].to_string();
    out.push('…');
    out
}

/// The outcome of a [`FixVerifier::verify`] run.
#[derive(Debug, Clone, Default)]
pub struct VerifyReport {
    /// Whether the cargo loop ran at all (false: nothing to verify).
    pub ran: bool,
    /// Whether the baseline (pre-edit) check passed. `false` → nothing
    /// was written; the tree is untouched.
    pub baseline_clean: bool,
    /// Files whose edits (all or part) survived.
    pub kept_files: usize,
    /// Edits that survived.
    pub kept_edits: usize,
    /// Edits reverted, with granularity.
    pub reverted: Vec<RevertRecord>,
    /// cargo check invocations (baseline + rounds).
    pub n_checks: usize,
    /// Per-package re-checks SKIPPED because the package was clean in the
    /// previous round and no revert reached it — its own files nor any
    /// (transitive, any-kind) dependency (Issue 171 T0b). Each skip is a
    /// check whose verdict is already known: same inputs, same verdict.
    pub skipped_checks: usize,
    /// Why verification could not run (cargo missing, spawn failure...).
    pub error: Option<String>,
    /// Whether the verify loop exited through a CLEAN check (`true`), or
    /// exhausted its rounds with compile errors still outstanding
    /// (`false`) — P104. Kept edits under a `false` verdict were never
    /// proven to compile: the fix lane stamps them `verified = false`
    /// and prints the UNVERIFIED-KEPT tail
    /// ([`render_unverified_kept_tail`]). A run that restored everything
    /// reports `false` with `kept_edits == 0` (nothing kept, nothing to
    /// disclose).
    pub ended_clean: bool,
    /// Per-class refusal tallies (plan 329 P2 — the sccache per-cause
    /// stats doctrine): WHY verification refused, first-class.
    /// Output-only; the run roll-up prints the tally.
    pub refusals: RefusalTally,
    /// i250 cfg-gate escalation: packages whose checks ran at
    /// `--all-features` (post-fallback survivors, sorted). These packages'
    /// cfg-gated edits were genuinely compiled by the gate — the P20
    /// audit reads them against the all-features set.
    pub escalated_pkgs: Vec<PathBuf>,
    /// Issue 259 T3: per package, the required-features the derived
    /// verify posture enabled BEYOND the invocation posture — the packages
    /// whose baseline proved the gated targets compile with these
    /// features. The P43 audit reads the augmented set, so a kept edit in
    /// a covered gated target is no longer marked unverified. A package
    /// that fell back (see `feature_fallbacks`) never appears here.
    pub verified_features: std::collections::BTreeMap<PathBuf, Vec<String>>,
    /// Packages whose derived required-features baseline did not compile
    /// (pre-existing breakage in the gated targets, the unedited tree) —
    /// the package checks at the invocation posture instead, disclosed.
    pub feature_fallbacks: Vec<PathBuf>,
    /// Packages whose escalation fell back to the default posture
    /// mid-verify: the escalated (pre-edit) baseline did not compile —
    /// pre-existing all-features breakage, disclosed, never a refusal
    /// (sorted).
    pub escalation_fallbacks: Vec<PathBuf>,
    /// Packages verifying at their combo registry's compatible feature
    /// set instead of `--all-features` (the deliberate mutual-exclusion
    /// pin class — the 2026-12-23 intake): (package, the row's reason)
    /// sorted by package. The P20 audit reads these against the
    /// registered set, not all-features.
    pub combo_registry_pkgs: Vec<(PathBuf, String)>,
    /// Unregistered combo-pin discoveries: (package, the diagnostic
    /// signature) — the escalation's all-features baseline broke naming a
    /// deliberate exclusion; the run-end disclosure tells the operator to
    /// file the registry row (never a silent fallback).
    pub combo_pin_discoveries: Vec<(PathBuf, String)>,
    /// Plan 462 T2.4 — the behavioral leg's audit counts (all zero when the
    /// leg is compiled off or the env is unset — the G3 identity): kept
    /// edits the leg SCORED, of which these were kept on `Equivalent` (the
    /// rest were `Divergent` and reverted — see `behav_divergent_reverted`),
    /// and kept edits the leg could NOT score (`Unsupported`, never a pass).
    pub behav_scored: u32,
    pub behav_divergent_reverted: u32,
    pub behav_unscored: u32,
    /// Per-reason `Unsupported` counts (arity/domain changes, unresolvable
    /// target fn, driver-compile failures...) — disclosed in the scored-
    /// fraction audit, never silently (the G2.5 floor reads the total).
    pub behav_unscored_reasons: std::collections::BTreeMap<String, u32>,
    /// The (`path`, `final_line`) sites kept on an `Equivalent` behavioral
    /// verdict — the heal lane's `OutcomeRow` behavioral stamp join (T2.3).
    pub behav_kept_equivalent: Vec<(PathBuf, usize)>,
    /// Edits skipped because the run's scored-fn budget
    /// (`RIIR_REFINE_BEHAV_MAX_PER_RUN`, default 64) was exhausted — loud
    /// disclosed skip, never silent.
    pub behav_budget_skipped: u32,
    /// The behavioral leg's wall time (driver builds + runs) — the run
    /// roll-up's cost disclosure (T2.5).
    pub behav_wall_ms: u64,
}

/// Per-class refusal tallies (plan 329 P2 — the sccache per-cause stats
/// doctrine). Fixed shape, fixed field order: the run roll-up prints the
/// nonzero classes in exactly this order, no maps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RefusalTally {
    /// `CARGO_SPAWN_FAIL_PREFIX` errors — cargo never ran.
    pub spawn_failure: u32,
    /// The other `run_check` `Err` arm: non-zero exit with no JSON
    /// (the enriched cargo-refusal message), or the zero-JSON tightening.
    pub cargo_refusal: u32,
    /// `CheckVerdict::Incomplete` — non-zero exit with artifact JSON but
    /// no error diagnostics: the check did not complete.
    pub incomplete_check: u32,
    /// The baseline (pre-edit) check failed — tree already broken.
    pub baseline_broken: u32,
    /// No Cargo.toml above an edited path.
    pub no_manifest: u32,
    /// fs write failure splicing a fix.
    pub write_failed: u32,
    /// Rounds exhausted with errors outstanding AND edits still kept
    /// (`ended_clean == false && kept_edits > 0`) — the P104
    /// unverified-kept verdict.
    pub loop_exhausted: u32,
}

impl RefusalTally {
    /// True when every class is zero (the roll-up prints nothing).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Field-wise sum into `self` (the run roll-up aggregates per-report
    /// tallies).
    pub fn add(&mut self, other: &Self) {
        self.spawn_failure += other.spawn_failure;
        self.cargo_refusal += other.cargo_refusal;
        self.incomplete_check += other.incomplete_check;
        self.baseline_broken += other.baseline_broken;
        self.no_manifest += other.no_manifest;
        self.write_failed += other.write_failed;
        self.loop_exhausted += other.loop_exhausted;
    }

    /// Empty → `String::new()`; else one line naming only the nonzero
    /// classes in fixed field order, e.g.
    /// `verify refusals: spawn_failure 1 · incomplete_check 2`.
    #[must_use]
    pub fn rollup_line(&self) -> String {
        let rows = [
            ("spawn_failure", self.spawn_failure),
            ("cargo_refusal", self.cargo_refusal),
            ("incomplete_check", self.incomplete_check),
            ("baseline_broken", self.baseline_broken),
            ("no_manifest", self.no_manifest),
            ("write_failed", self.write_failed),
            ("loop_exhausted", self.loop_exhausted),
        ];
        let parts: Vec<String> = rows
            .iter()
            .filter(|(_, n)| *n > 0)
            .map(|(k, n)| format!("{k} {n}"))
            .collect();
        if parts.is_empty() {
            String::new()
        } else {
            format!("verify refusals: {}", parts.join(" · "))
        }
    }
}

/// One cargo check result: the JSON-lines stdout + the exit status.
struct CheckOutcome {
    json: String,
    exit_ok: bool,
}

/// Verifier applying the compile gate to a batch of file edits.
///
/// ## Performance
///
/// Each round spawns `cargo check --all-targets` per owning package —
/// seconds, not µs (the first round is the slow one; reverts re-use
/// cargo's incremental cache). This is a landing-time tool, not a hot
/// path.
pub struct FixVerifier {
    runner: CheckRunner,
    /// i250 cfg-gate escalation: packages whose checks (baseline + rounds)
    /// run with `--all-features`, armed by the caller from
    /// [`cfg_gate_escalation_packages`].
    escalated_pkgs: std::collections::HashSet<PathBuf>,
    /// Packages whose escalation fell back mid-verify (the escalated
    /// baseline did not compile). Interior-mutable: the baseline discovers
    /// a fallback while `verify` holds `&self`.
    escalation_fallbacks: std::cell::RefCell<std::collections::HashSet<PathBuf>>,
    /// The combo registry's row per package (compatible set + reason),
    /// loaded lazily; a package absent from the map is unregistered or
    /// its registry was unreadable — the load error surfaces once in the
    /// report. Interior-mutable for the same reason as the fallbacks.
    combo_postures: std::cell::RefCell<std::collections::BTreeMap<PathBuf, (Vec<String>, String)>>,
    /// Combo-pin discoveries: (package, the diagnostic signature) for
    /// escalated packages whose all-features baseline broke with the
    /// mutual-exclusion signature in the errors. Interior-mutable; drained
    /// onto the report at the end of `verify`.
    combo_pin_discoveries: std::cell::RefCell<Vec<(PathBuf, String)>>,
    /// The most recent baseline check's raw JSON (the discovery detector
    /// reads the combo-pin signature out of it right after the baseline
    /// verdict).
    last_baseline_json: std::cell::RefCell<String>,
    /// Issue 171 T0b: skip re-checking packages a round's reverts could
    /// not reach. Defaults to [`scoped_recheck_default`].
    scoped_recheck: bool,
}

/// The default posture for package-scoped re-checks (Issue 171 T0b): ON
/// with the `scoped_recheck` feature, unless the kill-switch
/// `RIIR_REFINE_SCOPED_RECHECK=0` is set.
#[must_use]
pub fn scoped_recheck_default() -> bool {
    cfg!(feature = "scoped_recheck")
        && std::env::var("RIIR_REFINE_SCOPED_RECHECK").map_or(true, |v| v != "0")
}

/// i250 cfg-gate escalation default posture: armed unless the exact
/// literal demote `RIIR_REFINE_VERIFY_ALL_FEATURES=0` is set (the
/// env-switch law: a default-on arm's env is DEMOTE-ONLY — unset = ON,
/// the exact `0` restores the incumbent byte-identically).
#[must_use]
pub fn cfg_gate_escalation_default() -> bool {
    std::env::var("RIIR_REFINE_VERIFY_ALL_FEATURES").map_or(true, |v| v != "0")
}

/// The caller owns the verify posture whenever `--verify-args` is passed
/// (feature flags there could conflict with `--all-features`, and the
/// posture is then already explicit); the escalation is the AUTO posture
/// only. [`cfg_gate_escalation_default`] supplies the demote env.
#[must_use]
pub fn cfg_gate_escalation_armed(verify_args: Option<&str>) -> bool {
    verify_args.is_none() && cfg_gate_escalation_default()
}

/// The escalation combo-family registry row (the 2026-12-23 intake): a
/// package whose feature table carries a DELIBERATE mutual-exclusion pin
/// (`compile_error!` on a feature pair — plan-517's
/// `migrate_fast_window` × `recovery_fast_window` the first instance) can
/// NEVER compile at `--all-features`, so the cfg-gate escalation's
/// escalated posture is unreachable there. The registry names the pin's
/// COMPATIBLE feature set: the package escalates to that set instead and
/// the gated edits genuinely compile.
#[derive(serde::Deserialize, Debug, Clone)]
struct ComboRegistryRow {
    /// The feature set the package's escalation posture verifies at (the
    /// pin's compatible side). Empty refuses the whole row at load — a
    /// registry that verifies at the default posture is not an escalation.
    compatible_features: Vec<String>,
    /// Why the pin exists (the plan/issue cite + the excluded pair) — the
    /// disclosure line's provenance.
    #[serde(default)]
    reason: String,
}

/// The registry file: `{ "packages": { "<package dir name>": row } }`,
/// keyed by the package DIRECTORY NAME (not the abs path — the file lives
/// in the package's own workspace and moves with it; a same-named
/// directory in a foreign workspace is a different pin only if someone
/// copies the file there, which is their custody call).
#[derive(serde::Deserialize, Debug, Clone, Default)]
struct ComboRegistry {
    #[serde(default)]
    packages: std::collections::BTreeMap<String, ComboRegistryRow>,
}

/// Load `<workspace root>/.verify/combo_registry.json` for a package.
/// Missing file = an empty registry (the common case); a malformed file
/// is a LOUD empty (the error surfaces in the discovery disclosure) — a
/// registry that cannot be read must not silently disable the pin logic.
fn load_combo_registry(pkg: &Path) -> Result<ComboRegistry, String> {
    let path = crate::compile_oracle::workspace_root(pkg)
        .unwrap_or_else(|| pkg.to_path_buf())
        .join(".verify")
        .join("combo_registry.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ComboRegistry::default());
        }
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The registry's compatible feature set for `pkg`, if the package is
/// registered.
fn combo_compatible_features(pkg: &Path) -> Result<Option<(Vec<String>, String)>, String> {
    let reg = load_combo_registry(pkg)?;
    let key = pkg.file_name().map_or_else(
        || pkg.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    Ok(reg
        .packages
        .get(&key)
        .map(|row| (row.compatible_features.clone(), row.reason.clone())))
}

/// The combo-pin signature in a baseline check's error JSON: a diagnostic
/// whose message text names the deliberate exclusion. The detector reads
/// the RENDERED message (a `compile_error!`'s text is the pin author's
/// own wording — the only stable signature is the words themselves: the
/// literal macro name, or the mutual-exclusion phrasing plan-517's class
/// carries). A baseline error WITHOUT the signature is ordinary
/// pre-existing breakage — no discovery.
fn combo_pin_signature(json: &str) -> Option<String> {
    for line in json.lines() {
        let Ok(msg) = serde_json::from_str::<CargoMessage>(line.trim()) else {
            continue;
        };
        if msg.reason.as_deref() != Some("compiler-message") {
            continue;
        }
        let Some(diag) = msg.message else { continue };
        if !diag.level.starts_with("error") {
            continue;
        }
        let hit = |text: &str| -> Option<String> {
            let lower = text.to_ascii_lowercase();
            (lower.contains("compile_error")
                || lower.contains("mutually exclusive")
                || lower.contains("mutual-exclusion")
                || (lower.contains("conflict") && lower.contains("feature")))
            .then(|| text.chars().take(200).collect())
        };
        if let Some(found) = hit(&diag.message) {
            return Some(found);
        }
        for c in &diag.children {
            if let Some(found) = hit(&c.message) {
                return Some(found);
            }
        }
    }
    None
}

/// i250: the packages owning at least one edit behind a cfg gate the
/// default-features verify posture cannot PROVABLY compile — the set to
/// hand to [`FixVerifier::with_escalated_pkgs`]. The armed posture is
/// always the default-features baseline (arming itself requires no
/// `--verify-args`, see [`cfg_gate_escalation_armed`]), so the feature
/// sets here read the manifests with no args. `test` atoms count as
/// enabled (the `--all-targets` baseline compiles them), matching
/// [`eval_cfg`].
#[must_use]
pub fn cfg_gate_escalation_packages(files: &[FileEditSet]) -> std::collections::HashSet<PathBuf> {
    let mut out = std::collections::HashSet::new();
    let mut sets: HashMap<PathBuf, FeatureSet> = HashMap::new();
    for f in files {
        let Some(pkg) = owning_package_root(&f.path) else {
            continue;
        };
        if out.contains(&pkg) {
            continue;
        }
        let set = sets.entry(pkg.clone()).or_insert_with(|| {
            let text = std::fs::read_to_string(pkg.join("Cargo.toml")).unwrap_or_default();
            feature_set_from_args(&text, None)
        });
        if source_has_unsat_cfg_regions(&f.fixed, set) || parent_has_unsat_cfg(f, set) {
            out.insert(pkg);
        }
    }
    out
}

/// Check the same one-hop declaration gates as the post-verify audit.
fn parent_has_unsat_cfg(file: &FileEditSet, set: &FeatureSet) -> bool {
    let mut regions = Vec::new();
    push_module_decl_regions(
        file,
        &read_parent_module_sources(&file.path),
        set,
        &mut regions,
    );
    // Only declarations with no enabled alternative contribute regions.
    !regions.is_empty()
}

/// Check file-level and nested cfg regions within the edited source.
fn source_has_unsat_cfg_regions(source: &str, set: &FeatureSet) -> bool {
    let Ok(parsed) = syn::parse_file(source) else {
        // The verifier refuses unparseable output anyway; nothing to arm.
        return false;
    };
    let total = source.lines().count().max(1);
    let mut regions: Vec<CfgRegion> = Vec::new();
    // A file-level inner attr gates the whole file.
    let file_exprs: Vec<CfgExpr> = parsed.attrs.iter().filter_map(cfg_expr_from_attr).collect();
    if !file_exprs.is_empty() {
        regions.push(CfgRegion {
            start_line: 1,
            end_line: total,
            expr: conjoin(file_exprs),
            decl_parent: None,
        });
    }
    for item in &parsed.items {
        item_cfg_regions(item, &mut regions);
    }
    regions.iter().any(|r| region_gap(r, set).is_some())
}

impl Default for FixVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl FixVerifier {
    #[must_use]
    pub fn new() -> Self {
        Self {
            runner: CheckRunner::new(),
            escalated_pkgs: std::collections::HashSet::new(),
            escalation_fallbacks: std::cell::RefCell::new(std::collections::HashSet::new()),
            combo_postures: std::cell::RefCell::new(std::collections::BTreeMap::new()),
            combo_pin_discoveries: std::cell::RefCell::new(Vec::new()),
            last_baseline_json: std::cell::RefCell::new(String::new()),
            scoped_recheck: scoped_recheck_default(),
        }
    }

    /// Force package-scoped re-checks on or off (Issue 171 T0b; the GOAT
    /// gate's A/B seam — production callers take the default).
    #[must_use]
    pub fn with_scoped_recheck(mut self, on: bool) -> Self {
        self.scoped_recheck = on;
        self
    }

    /// Arm the i250 cfg-gate escalation: these packages' checks (baseline
    /// and rounds) run with `--all-features`, so cfg-gated edits are
    /// genuinely compiled before they can land. A package whose escalated
    /// baseline does not compile falls back to the default posture
    /// mid-verify (disclosed on the report), never fails the run.
    #[must_use]
    pub fn with_escalated_pkgs(mut self, pkgs: std::collections::HashSet<PathBuf>) -> Self {
        self.escalated_pkgs = pkgs;
        self
    }

    /// Append extra cargo args to every check (feature sets etc.).
    #[must_use]
    pub fn with_extra_args(mut self, args: Vec<String>) -> Self {
        self.runner = self.runner.with_extra_args(args);
        self
    }

    /// Explicit cargo binary (test/diagnostic seam — the kill-path e2e
    /// points this at a fake cargo; production callers use [`Self::new`]).
    #[must_use]
    pub fn with_cargo_bin(bin: impl Into<String>) -> Self {
        Self {
            runner: CheckRunner::new().with_cargo_bin(bin),
            escalated_pkgs: std::collections::HashSet::new(),
            escalation_fallbacks: std::cell::RefCell::new(std::collections::HashSet::new()),
            combo_postures: std::cell::RefCell::new(std::collections::BTreeMap::new()),
            combo_pin_discoveries: std::cell::RefCell::new(Vec::new()),
            last_baseline_json: std::cell::RefCell::new(String::new()),
            scoped_recheck: scoped_recheck_default(),
        }
    }

    /// Run the verify loop over `files`. On return, disk holds: the fixed
    /// content for files whose edits survived + the original content for
    /// reverted files. See the module docs for the algorithm.
    #[must_use]
    pub fn verify(&self, files: &[FileEditSet]) -> VerifyReport {
        let mut report = VerifyReport::default();
        let touched: Vec<&FileEditSet> = files.iter().filter(|f| f.fixed != f.original).collect();
        if touched.is_empty() {
            return report; // nothing to verify — trivially fine, `ran` stays false
        }
        report.ran = true;

        // Resolve every touched path to its real (canonical) form so
        // rustc's reported file names compare equal after the same
        // treatment below.
        let canon: Vec<PathBuf> = touched
            .iter()
            .map(|f| std::fs::canonicalize(&f.path).unwrap_or_else(|_| f.path.clone()))
            .collect();

        // Prelude: package grouping + the baseline (the helper owns the
        // terminal refusals; `None` = report is final, return it).
        let Some((pkgs, pkg_of, pkg_missing)) = self.prepare_baseline(&touched, &mut report) else {
            return report;
        };

        // 2. Write every fixed file (T0b-style helper: the fn is at the
        // lines gate).
        if write_all_fixed(&touched, &mut report) {
            restore_all(&touched);
            return report;
        }

        // 3-6. The loop.
        let max_rounds: usize = touched.iter().map(|f| f.edits.len()).sum::<usize>() + 2;
        // P104: set only by the loop's clean-break arm — an exhaustion
        // (or a restore-all) leaves it false.
        let mut ended_clean = false;
        let mut state = LoopState {
            current: touched.iter().map(|f| f.fixed.clone()).collect(),
            applied: touched.iter().map(|f| vec![true; f.edits.len()]).collect(),
            modified: vec![false; touched.len()],
        };
        // T0b: which packages the next round must check. Round 1 checks
        // all of them (every package received writes).
        let mut must_check: Vec<bool> = vec![true; pkgs.len()];
        let mut graph: Option<PackageGraph> = None; // lazy: only when a skip is possible
        // Plan 462 T2: the behavioral leg's per-run scored-sites set — an
        // edit scored at one clean break is never re-scored at the next.
        // Per-RUN state (never process-global: a process may verify many
        // runs). Compiles to nothing when the feature is off.
        #[cfg(feature = "behav_verify")]
        let mut behav_scored_sites: std::collections::HashSet<(PathBuf, usize)> =
            std::collections::HashSet::new();
        for _round in 0..max_rounds {
            let (error_lines, dirty) =
                match self.check_round(&pkgs, &must_check, &pkg_missing, &mut report) {
                    Ok(r) => r,
                    Err(e) => {
                        // cargo could not run — restore everything, leave
                        // nothing unverified behind.
                        report.error = Some(e);
                        restore_all(&touched);
                        self.finalize_escalation(&mut report);
                        return report;
                    }
                };

            if error_lines.is_empty() {
                // Plan 462 T2.2: the kept-edit behavioral leg runs at the
                // compile gate's clean break — BEFORE the run claims the
                // survivors verified (T4.2: the behavioral verdict precedes
                // the quality/attestation stamps). A Divergent verdict
                // reverts the edit; the loop re-checks the compile state
                // before anything is kept, so an edit is never certified on
                // a state that includes a divergent fix.
                #[cfg(feature = "behav_verify")]
                if behav_leg_armed() {
                    let reverted_any = behav_revert_step(
                        &touched,
                        &mut state,
                        &mut report,
                        &mut behav_scored_sites,
                    );
                    if reverted_any {
                        must_check = self.next_round_checks(
                            &pkgs,
                            &pkg_of,
                            &state.modified,
                            &dirty,
                            &mut graph,
                        );
                        continue;
                    }
                }
                ended_clean = true;
                break; // clean everywhere — everything still applied survives
            }
            state.modified.fill(false);
            let step =
                attribute_and_revert(&touched, &canon, &error_lines, &mut state, &mut report);
            match step {
                RevertStep::Progress => {
                    must_check =
                        self.next_round_checks(&pkgs, &pkg_of, &state.modified, &dirty, &mut graph);
                }
                RevertStep::RestoreAll(reason) => {
                    restore_all_state(&touched, &mut state);
                    for f in &touched {
                        let _ = std::fs::write(&f.path, &f.original);
                        report.reverted.push(RevertRecord {
                            path: f.path.clone(),
                            rule_id: reason.to_string(),
                            line: 0,
                            whole_file: true,
                            behavioral: false,
                            counterexample: None,
                        });
                    }
                    break;
                }
            }
        }

        // Tally.
        tally_survivors(&touched, &state, &mut report);
        report.ended_clean = ended_clean;
        tally_loop_exhaustion(&mut report, ended_clean);
        self.finalize_escalation(&mut report);
        report
    }

    /// One verify round: check every package `must_check` selects (the
    /// rest count as skipped — Issue 171 T0b), merging error diagnostics
    /// for attribution. Returns the merged error lines + which packages
    /// came back dirty. `Err` (unrunnable or incomplete — Issue 841) is
    /// returned only after every selected package ran, so the caller
    /// restores everything and keeps nothing unverified.
    #[allow(clippy::type_complexity)] // (error map, per-package dirty flags) — local tuple
    fn check_round(
        &self,
        pkgs: &[PathBuf],
        must_check: &[bool],
        missing_by_pkg: &HashMap<PathBuf, Vec<String>>,
        report: &mut VerifyReport,
    ) -> Result<(HashMap<PathBuf, Vec<(usize, usize)>>, Vec<bool>), String> {
        let mut error_lines: HashMap<PathBuf, Vec<(usize, usize)>> = HashMap::new();
        let mut run_err: Option<String> = None;
        let mut dirty: Vec<bool> = vec![false; pkgs.len()];
        for (pi, pkg) in pkgs.iter().enumerate() {
            if !must_check[pi] {
                report.skipped_checks += 1;
                continue;
            }
            let missing = missing_by_pkg.get(pkg).map_or([].as_slice(), Vec::as_slice);
            match self.classified_check(pkg, missing, report) {
                // Errors present: merge them for attribution. Clean:
                // nothing to do.
                Ok(Some(json)) => {
                    dirty[pi] = true;
                    merge_error_locations(
                        &json,
                        workspace_root(pkg).as_deref(),
                        pkg,
                        &mut error_lines,
                    );
                }
                Ok(None) => {}
                Err(e) => run_err = Some(e),
            }
        }
        match run_err {
            Some(e) => Err(e),
            None => Ok((error_lines, dirty)),
        }
    }

    /// Issue 171 T0b: which packages the next round must re-check. A
    /// package is skipped ONLY when it was checked clean this round (a
    /// skipped package carries its earlier clean verdict, inductively) AND
    /// no file this round's reverts rewrote lives in it or in any package
    /// it transitively depends on. Its inputs are then byte-identical to
    /// the clean check's, so the verdict is known. Anything unknown — the
    /// feature off, a single package, a package missing from the metadata
    /// graph — re-checks (the pre-T0b behaviour).
    fn next_round_checks(
        &self,
        pkgs: &[PathBuf],
        pkg_of: &[usize],
        modified: &[bool],
        dirty: &[bool],
        graph: &mut Option<PackageGraph>,
    ) -> Vec<bool> {
        let all = vec![true; pkgs.len()];
        if !self.scoped_recheck || pkgs.len() < 2 || dirty.iter().all(|d| *d) {
            return all;
        }
        let changed: std::collections::HashSet<PathBuf> = modified
            .iter()
            .enumerate()
            .filter(|(_, m)| **m)
            .map(|(idx, _)| {
                let p = &pkgs[pkg_of[idx]];
                std::fs::canonicalize(p).unwrap_or_else(|_| p.clone())
            })
            .collect();
        let graph = graph.get_or_insert_with(|| self.runner.package_graph(pkgs));
        pkgs.iter()
            .enumerate()
            .map(|(pi, pkg)| dirty[pi] || graph.reaches_any(pkg, &changed).unwrap_or(true))
            .collect()
    }

    /// Step 1 of the loop: the baseline check over every owning package.
    /// `Err` = cargo could not run; `Ok` with `report.baseline_clean ==
    /// false` = the tree already fails to compile (the error message is
    /// set on the report).
    fn run_baseline(
        &self,
        pkgs: &[PathBuf],
        missing_by_pkg: &HashMap<PathBuf, Vec<String>>,
        report: &mut VerifyReport,
    ) -> Result<(), String> {
        for pkg in pkgs {
            let missing = missing_by_pkg.get(pkg).map_or([].as_slice(), Vec::as_slice);
            if !self.baseline_clean_for(pkg, missing, report)? {
                report.baseline_clean = false;
                return Ok(()); // message set by the caller from the flag
            }
            if !missing.is_empty() && !report.feature_fallbacks.contains(pkg) {
                report
                    .verified_features
                    .insert(pkg.clone(), missing.to_vec());
            }
        }
        report.baseline_clean = true;
        Ok(())
    }

    /// One package's baseline verdict, with the i250 cfg-gate escalation
    /// fallback: an escalated package checks at `--all-features` first;
    /// a broken escalated baseline is PRE-EXISTING all-features breakage
    /// (this is the unedited tree), so the package falls back to the
    /// default posture and re-checks — the fallback is disclosed on the
    /// report, never a refusal. `false` = the FINAL posture's baseline is
    /// broken.
    /// One package's baseline verdict, with the i250 cfg-gate escalation
    /// fallback: an escalated package checks at `--all-features` first;
    /// a broken escalated baseline is PRE-EXISTING all-features breakage
    /// (this is the unedited tree), so the package falls back to the
    /// default posture and re-checks — the fallback is disclosed on the
    /// report, never a refusal. `false` = the FINAL posture's baseline is
    /// broken. Issue 259 T3 mirrors that doctrine for the derived
    /// required-features posture: a baseline broken AT `default + derived`
    /// is pre-existing breakage in the gated targets, so the package drops
    /// the derived features, re-checks at default, and lands on the
    /// report's `feature_fallbacks` (the P43 audit keeps its marks —
    /// nothing was proven at the gated posture).
    fn baseline_clean_for(
        &self,
        pkg: &Path,
        missing: &[String],
        report: &mut VerifyReport,
    ) -> Result<bool, String> {
        let mut clean = self.baseline_check_clean(pkg, missing, report)?;
        if !clean && self.escalation_active(pkg) && self.combo_posture(pkg).is_none() {
            // The all-features baseline broke for an UNREGISTERED package:
            // name a combo-pin signature if the errors carry one (the
            // deliberate mutual-exclusion class) — the discovery rides the
            // report either way; the fallback proceeds as before.
            if let Some(sig) = self.last_baseline_signature(pkg) {
                self.combo_pin_discoveries
                    .borrow_mut()
                    .push((pkg.to_path_buf(), sig));
            }
            report.escalation_fallbacks.push(pkg.to_path_buf());
            self.escalation_fallbacks
                .borrow_mut()
                .insert(pkg.to_path_buf());
            clean = self.baseline_check_clean(pkg, missing, report)?;
        }
        if !clean && !missing.is_empty() && !self.escalation_active(pkg) {
            // The gated targets were already broken on the unedited tree —
            // the derived posture cannot host a verification. Fall back to
            // the invocation posture, disclosed; the P43 audit keeps its
            // marks because `verified_features` will not name this package.
            report.feature_fallbacks.push(pkg.to_path_buf());
            clean = self.baseline_check_clean(pkg, &[], report)?;
        }
        Ok(clean)
    }

    /// One baseline check, counted and classified through the shared
    /// verdict (Issue 841: Errors AND Incomplete both refuse).
    fn baseline_check_clean(
        &self,
        pkg: &Path,
        missing: &[String],
        report: &mut VerifyReport,
    ) -> Result<bool, String> {
        let outcome = match self.run_check(pkg, missing) {
            Ok(o) => o,
            Err(e) => {
                tally_run_check_err(report, &e);
                return Err(e);
            }
        };
        report.n_checks += 1;
        self.last_baseline_json
            .borrow_mut()
            .clone_from(&outcome.json);
        let errors = parse_error_locations(&outcome.json);
        Ok(check_verdict(outcome.exit_ok, !errors.is_empty()) == CheckVerdict::Clean)
    }

    /// The combo-pin signature in the last baseline check's errors, if any.
    /// `pkg` is unused today (the signature is message-text only) but
    /// carried so a per-package detector has the hook.
    fn last_baseline_signature(&self, pkg: &Path) -> Option<String> {
        let _ = pkg;
        combo_pin_signature(&self.last_baseline_json.borrow())
    }

    /// One package check, classified through the shared verdict (Issue
    /// 841): `Ok(None)` = the package is clean; `Ok(Some(json))` = error
    /// diagnostics present — the caller merges them for attribution; `Err`
    /// = the check cannot be trusted — cargo unrunnable, or the check did
    /// not COMPLETE (non-zero exit, zero parseable diagnostics: the
    /// process was killed mid-run, the output was lost, or cargo refused
    /// after emitting artifact JSON). That incomplete shape is
    /// indistinguishable from a clean pass on the JSON alone and used to
    /// read as one — the caller restores everything and keeps nothing.
    fn classified_check(
        &self,
        pkg: &Path,
        missing: &[String],
        report: &mut VerifyReport,
    ) -> Result<Option<String>, String> {
        let outcome = match self.run_check(pkg, missing) {
            Ok(o) => o,
            Err(e) => {
                tally_run_check_err(report, &e);
                return Err(e);
            }
        };
        report.n_checks += 1;
        match check_verdict(
            outcome.exit_ok,
            !parse_error_locations(&outcome.json).is_empty(),
        ) {
            CheckVerdict::Clean => Ok(None),
            CheckVerdict::Errors => Ok(Some(outcome.json)),
            CheckVerdict::Incomplete => {
                report.refusals.incomplete_check += 1;
                Err(format!(
                    "cargo check in {} exited unsuccessfully with no error \
                     diagnostics — the check did not complete (killed, output \
                     lost, or a cargo-level refusal); nothing kept as verified",
                    pkg.display()
                ))
            }
        }
    }

    /// One `cargo check --all-targets --message-format=json` run in `pkg`,
    /// delegated to the shared [`CheckRunner`] (Plan 019 T0.3) with the
    /// package's posture appended (i250: `--all-features` while armed and
    /// not fallen back; Issue 259 T3: the touched targets' required-features
    /// the invocation posture does not enable). Fails (Err) only when cargo
    /// could not run at all — compile errors come back as `Ok(outcome)` with
    /// `exit_ok = false` + error diagnostics in the JSON.
    fn run_check(&self, pkg: &Path, missing: &[String]) -> Result<CheckOutcome, String> {
        let extra: Vec<String> =
            if let Some((set, _reason)) = self.combo_posture(pkg).filter(|(s, _)| !s.is_empty()) {
                // The combo registry's compatible set: the deliberate
                // mutual-exclusion pin class verifies HERE, never at
                // --all-features (the 2026-12-23 intake).
                let mut v = vec!["--features".to_string(), set.join(",")];
                if !missing.is_empty() {
                    // union with the derived required-features (repeated
                    // --features flags union in cargo)
                    v.push("--features".to_string());
                    v.push(missing.join(","));
                }
                v
            } else if self.escalation_active(pkg) {
                vec!["--all-features".to_string()]
            } else if !missing.is_empty() {
                // Repeated `--features` flags union in cargo; the derived set is
                // disjoint from the caller's `--verify-args` set by construction
                // (the derivation only keeps features the posture does not
                // enable).
                vec!["--features".to_string(), missing.join(",")]
            } else {
                Vec::new()
            };
        let extra_ref: Vec<&str> = extra.iter().map(String::as_str).collect();
        let outcome = self.runner.run_check_with(pkg, &extra_ref)?;
        Ok(CheckOutcome {
            json: outcome.json,
            exit_ok: outcome.exit_ok,
        })
    }

    /// Is `pkg` currently verifying at the escalated posture? Armed by
    /// the caller AND not yet fallen back (the fallback flips mid-verify).
    /// A registered combo-pin package escalates at its COMPATIBLE set —
    /// still "escalated" for the disclosure, but its posture never reads
    /// `--all-features`.
    fn escalation_active(&self, pkg: &Path) -> bool {
        self.escalated_pkgs.contains(pkg) && !self.escalation_fallbacks.borrow().contains(pkg)
    }

    /// The combo registry's row (compatible set + reason) for `pkg`,
    /// loaded lazily once per verifier. Load errors surface once as a
    /// discovery row (the registry must not silently disable) and read as
    /// unregistered.
    fn combo_posture(&self, pkg: &Path) -> Option<(Vec<String>, String)> {
        if !self.escalated_pkgs.contains(pkg) {
            return None;
        }
        if let Some(row) = self.combo_postures.borrow().get(pkg) {
            return Some(row.clone());
        }
        match combo_compatible_features(pkg) {
            Ok(Some(row)) => {
                self.combo_postures
                    .borrow_mut()
                    .insert(pkg.to_path_buf(), row.clone());
                Some(row)
            }
            Ok(None) => None,
            Err(e) => {
                self.combo_pin_discoveries
                    .borrow_mut()
                    .push((pkg.to_path_buf(), format!("registry unreadable: {e}")));
                None
            }
        }
    }

    /// Issue 259 T3: per package, the union of required-features across
    /// the touched files' covering targets that the invocation posture does
    /// NOT enable — the `--features` set the verify rounds and baseline
    /// must add so gated code is genuinely compiled (never default-only).
    /// Escalated packages verify at `--all-features` and are skipped
    /// (everything is enabled there). The user's `--verify-args` feature
    /// set is honored (a feature it enables is not re-added).
    fn derive_pkg_missing_features(
        &self,
        touched: &[&FileEditSet],
        pkgs: &[PathBuf],
    ) -> HashMap<PathBuf, Vec<String>> {
        let mut out: HashMap<PathBuf, Vec<String>> = HashMap::with_capacity(pkgs.len());
        let verify_args = self.runner.extra_args().join(" ");
        let fs_args = if verify_args.is_empty() {
            None
        } else {
            Some(verify_args.as_str())
        };
        let mut sets: HashMap<PathBuf, crate::manifest_gate::FeatureSet> = HashMap::new();
        for pkg in pkgs {
            if self.escalation_active(pkg) {
                continue; // --all-features enables everything
            }
            let Ok(text) = std::fs::read_to_string(pkg.join("Cargo.toml")) else {
                continue;
            };
            let set = sets
                .entry(pkg.clone())
                .or_insert_with(|| feature_set_from_args(&text, fs_args));
            let (rows, auto) = manifest_targets(&text);
            let mut missing: Vec<String> = Vec::new();
            for f in touched {
                let Ok(rel) = f.path.strip_prefix(pkg) else {
                    continue;
                };
                let rel = rel.to_string_lossy().replace('\\', "/");
                for row in covering_targets(&rel, &rows, auto) {
                    for feat in &row.required_features {
                        if !set.contains(feat) && !missing.contains(feat) {
                            missing.push(feat.clone());
                        }
                    }
                }
            }
            if !missing.is_empty() {
                missing.sort();
                out.insert(pkg.clone(), missing);
            }
        }
        out
    }

    /// The verify loop's prelude: group the touched files by owning
    /// package, then baseline the unmodified tree. A terminal refusal (no
    /// manifest, unrunnable cargo, broken baseline) fills `report` and
    /// comes back as `None` — the caller returns the report unchanged.
    ///
    /// The baseline runs on the unmodified tree (nothing has been written
    /// yet — a broken tree cannot host a verification). Issue 259 T3: the
    /// posture includes the touched targets' required-features the
    /// invocation does not enable (per package), so the gated code the
    /// edits live in is genuinely compiled before anything is kept.
    fn prepare_baseline(
        &self,
        touched: &[&FileEditSet],
        report: &mut VerifyReport,
    ) -> Option<PkgBaseline> {
        let by_pkg = match group_touched_by_pkg(touched) {
            Ok(m) => m,
            Err(path) => {
                report.refusals.no_manifest += 1;
                report.error = Some(format!("no Cargo.toml above {}", path.display()));
                self.finalize_escalation(report);
                return None;
            }
        };
        let mut pkgs: Vec<PathBuf> = by_pkg.keys().cloned().collect();
        pkgs.sort();
        // touched-file index → owning package index (T0b bookkeeping).
        let pkg_of = pkg_index_of(touched, &by_pkg);
        let pkg_missing = self.derive_pkg_missing_features(touched, &pkgs);
        if let Err(msg) = self.run_baseline(&pkgs, &pkg_missing, report) {
            report.error = Some(msg);
            self.finalize_escalation(report);
            return None;
        }
        if !report.baseline_clean {
            report.refusals.baseline_broken += 1;
            report.error = Some(
                "baseline cargo check failed — tree already broken, nothing written".to_string(),
            );
            return None;
        }
        Some((pkgs, pkg_of, pkg_missing))
    }

    /// Fold the escalation bookkeeping into the report — called at every
    /// terminal point of [`FixVerifier::verify`].
    fn finalize_escalation(&self, report: &mut VerifyReport) {
        let fb = self.escalation_fallbacks.borrow();
        report.escalated_pkgs = self
            .escalated_pkgs
            .iter()
            .filter(|p| !fb.contains(*p))
            .cloned()
            .collect();
        report.escalation_fallbacks = fb.iter().cloned().collect();
        drop(fb);
        report.escalated_pkgs.sort();
        report.escalation_fallbacks.sort();
        // The combo registry lanes: the registered postures (sorted, with
        // the row reason for the disclosure) and the discovery rows
        // (sorted by package then signature).
        let mut reg_pkgs: Vec<(PathBuf, String)> = self
            .combo_postures
            .borrow()
            .iter()
            .map(|(p, (_set, reason))| (p.clone(), reason.clone()))
            .collect();
        reg_pkgs.retain(|(p, _)| !report.escalation_fallbacks.contains(p));
        reg_pkgs.sort_by(|a, b| a.0.cmp(&b.0));
        report.combo_registry_pkgs = reg_pkgs;
        let mut discs = self.combo_pin_discoveries.borrow().clone();
        discs.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
        discs.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
        report.combo_pin_discoveries = discs;
    }
}

/// Plan 329 P2: rounds exhausted with edits still kept (`ended_clean ==
/// false` after the loop, the P104 unverified-kept verdict) — counted
/// once per `verify()` call. Split out of `verify` to keep it under the
/// function-lines gate.
fn tally_loop_exhaustion(report: &mut VerifyReport, ended_clean: bool) {
    if !ended_clean && report.kept_edits > 0 {
        report.refusals.loop_exhausted += 1;
    }
}

// ── Plan 462 T2 — the kept-edit behavioral leg ─────────────────────────
//
// The compile gate proves a fix COMPILES; this leg proves it COMPUTES the
// same over the refuter's battery. It runs at the compile gate's clean
// break (the only moment the kept set is known and the tree is clean),
// reverts `Divergent` edits, and counts everything honestly: `Unsupported`
// is unscored, never a pass (the G2.5 scored-fraction floor reads the
// counts); the driver cost is disclosed on the run roll-up (T2.5).

/// The per-run scored-fn budget (`RIIR_REFINE_BEHAV_MAX_PER_RUN`, default
/// 64). Exceeding it is a LOUD disclosed skip, never silent.
#[cfg(feature = "behav_verify")]
const BEHAV_MAX_PER_RUN_DEFAULT: usize = 64;

/// T2.1: the leg's promote-only env latch (exact `1`/`true`/`on` per the
/// env-switch law; unset keeps the boot byte-identical).
#[cfg(feature = "behav_verify")]
fn behav_leg_armed() -> bool {
    matches!(
        std::env::var("RIIR_REFINE_BEHAV_VERIFY").as_deref(),
        Ok("1" | "true" | "on")
    )
}

/// The per-run budget, env-overridable.
#[cfg(feature = "behav_verify")]
fn behav_max_per_run() -> usize {
    std::env::var("RIIR_REFINE_BEHAV_MAX_PER_RUN")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(BEHAV_MAX_PER_RUN_DEFAULT)
}

/// The driver workdir for one run — pid-scoped per the shared-temp-path
/// rule (never a fixed temp path).
#[cfg(feature = "behav_verify")]
fn behav_workdir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("refine_behav_{}", std::process::id()))
}

/// Score edit `keep` alone: the candidate module is the current text with
/// every OTHER applied edit spliced back out (validated splices; an
/// ambiguous or drifted site reads unscored, never a guess).
#[cfg(feature = "behav_verify")]
fn behav_candidate_with_only(
    text: &str,
    f: &FileEditSet,
    applied: &[bool],
    keep: usize,
) -> Option<String> {
    let mut t = text.to_string();
    // Splice from the BOTTOM up so an earlier removal cannot shift a later
    // edit's final line out from under its match.
    let mut order: Vec<usize> = (0..f.edits.len())
        .filter(|i| applied[*i] && *i != keep)
        .collect();
    order.sort_by_key(|i| std::cmp::Reverse(f.edits[*i].final_line));
    for i in order {
        let e = &f.edits[i];
        let span_start = find_replacement_on_line(&t, e.final_line, &e.replacement)?;
        let span_end = span_start + e.replacement.len();
        if t.get(span_start..span_end) != Some(e.replacement.as_str()) {
            return None; // drifted or ambiguous — refuse to guess
        }
        t.replace_range(span_start..span_end, &e.restore);
    }
    Some(t)
}

/// The top-level free fn covering `line` in `src` — the refuter's target
/// (`check`'s `name_hint`). Methods and nested fns are unreachable by the
/// driver by construction; the caller scores `None` as Unsupported.
#[cfg(feature = "behav_verify")]
fn behav_containing_fn(src: &str, line: usize) -> Option<String> {
    use syn::spanned::Spanned;
    let file = syn::parse_file(src).ok()?;
    file.items.iter().find_map(|item| {
        let syn::Item::Fn(f) = item else {
            return None;
        };
        let start = f.span().start().line;
        let end = f.span().end().line;
        (start <= line && line <= end).then(|| f.sig.ident.to_string())
    })
}

/// The T2.2 revert step, run at every compile-gate clean break while the
/// leg is armed. Returns `true` when anything was reverted (the caller
/// re-checks the compile state before keeping anything). Idempotent per
/// run via `scored` (the caller owns the per-run set): an edit scored at
/// one clean break is never re-scored at the next.
#[cfg(feature = "behav_verify")]
fn behav_revert_step(
    touched: &[&FileEditSet],
    state: &mut LoopState,
    report: &mut VerifyReport,
    scored: &mut std::collections::HashSet<(PathBuf, usize)>,
) -> bool {
    let start = std::time::Instant::now();
    let workdir = behav_workdir();
    let max_scored = behav_max_per_run();
    let mut reverted_any = false;

    for (idx, f) in touched.iter().enumerate() {
        for (ei, e) in f.edits.iter().enumerate() {
            if !state.applied[idx][ei] || scored.contains(&(f.path.clone(), e.final_line)) {
                continue;
            }
            if report.behav_scored >= u32::try_from(max_scored).unwrap_or(u32::MAX) {
                // Counted ONCE per site (the set guards the revisit the next
                // clean break would otherwise pay).
                if scored.insert((f.path.clone(), e.final_line)) {
                    report.behav_budget_skipped += 1;
                }
                continue;
            }
            scored.insert((f.path.clone(), e.final_line));
            report.behav_scored += 1;
            let Some(candidate) =
                behav_candidate_with_only(&state.current[idx], f, &state.applied[idx], ei)
            else {
                *report
                    .behav_unscored_reasons
                    .entry("splice-ambiguous".to_string())
                    .or_default() += 1;
                report.behav_unscored += 1;
                continue;
            };
            let Some(name) = behav_containing_fn(&candidate, e.final_line) else {
                *report
                    .behav_unscored_reasons
                    .entry("no-comparable-fn".to_string())
                    .or_default() += 1;
                report.behav_unscored += 1;
                continue;
            };
            let verdict = crate::behavioural_equivalence::check(
                &f.original,
                &candidate,
                &name,
                64,
                &workdir.join(format!("s{}", report.behav_scored)),
            );
            match verdict {
                crate::behavioural_equivalence::Verdict::Equivalent { .. } => {
                    report
                        .behav_kept_equivalent
                        .push((f.path.clone(), e.final_line));
                }
                crate::behavioural_equivalence::Verdict::Divergent {
                    input,
                    original,
                    candidate: cand_out,
                    battery_digest,
                } => {
                    report.behav_divergent_reverted += 1;
                    let span_ok =
                        revert_single_edit(&mut state.current[idx], &mut state.applied[idx], f, ei);
                    let _ = std::fs::write(&f.path, &state.current[idx]);
                    state.modified[idx] = true;
                    reverted_any = true;
                    report.reverted.push(RevertRecord {
                        path: f.path.clone(),
                        rule_id: e.rule_id.clone(),
                        line: e.final_line,
                        whole_file: !span_ok,
                        behavioral: true,
                        counterexample: Some(BehavCounterexample {
                            input: bounded_field(&input),
                            original: bounded_field(&original),
                            candidate: bounded_field(&cand_out),
                            battery_digest,
                        }),
                    });
                    if !span_ok {
                        revert_whole_file(&mut state.current[idx], &mut state.applied[idx], f);
                        let _ = std::fs::write(&f.path, &state.current[idx]);
                    }
                }
                crate::behavioural_equivalence::Verdict::Unsupported { reason } => {
                    report.behav_unscored += 1;
                    let bucket = reason.split(':').next().unwrap_or("other").to_string();
                    *report.behav_unscored_reasons.entry(bucket).or_default() += 1;
                }
            }
        }
    }
    report.behav_wall_ms = report
        .behav_wall_ms
        .saturating_add(u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX));
    reverted_any
}

/// The P104 SIBLING audit line (T2.4): kept+scored+equivalent /
/// kept+scored+divergent-reverted / kept+unscored / the scored fraction —
/// rendered ONLY when the leg scored or skipped something (the G3 identity:
/// a disarmed leg prints nothing). A kept edit never certifies behavior
/// unless it scored `Equivalent`; the scored fraction is the G2.5 floor's
/// audit number (pinned BEFORE the value run at the plan's T6.1).
#[must_use]
pub fn render_behav_audit(report: &VerifyReport) -> String {
    if report.behav_scored == 0 && report.behav_unscored == 0 && report.behav_budget_skipped == 0 {
        return String::new();
    }
    let kept = report.behav_scored;
    // The floor's numerator is the share of attempts that reached a REAL
    // verdict (Equivalent/Divergent) — `behav_unscored` counts attempts that
    // failed resolution or the driver, and it is a SUBSET of `behav_scored`,
    // so scored/(scored+unscored) counted the same edit on both sides (the
    // Bench-NNN cell: 1 attempt, no-comparable-fn → a 0%-resolved run
    // printed "50%"). verdicted = attempts − unscored.
    let verdicted = kept.saturating_sub(report.behav_unscored);
    let fraction = match (verdicted * 100).checked_div(kept) {
        Some(pct) => format!("{pct}%"),
        // kept == 0 means the leg attempted nothing resolvable — no fraction.
        None => "n/a".to_string(),
    };
    let mut out = format!(
        "behav audit: scored {} (equivalent-kept {}, divergent-reverted {}) · unscored {} · scored-fraction {fraction}",
        report.behav_scored,
        report.behav_kept_equivalent.len(),
        report.behav_divergent_reverted,
        report.behav_unscored,
    );
    if !report.behav_unscored_reasons.is_empty() {
        let reasons: Vec<String> = report
            .behav_unscored_reasons
            .iter()
            .map(|(k, n)| format!("{k} {n}"))
            .collect();
        let _ = write!(out, " ({})", reasons.join(", "));
    }
    if report.behav_budget_skipped > 0 {
        let _ = write!(
            out,
            " · budget-skipped {} (RIIR_REFINE_BEHAV_MAX_PER_RUN)",
            report.behav_budget_skipped
        );
    }
    let _ = write!(out, " · driver wall {} ms", report.behav_wall_ms);
    out.push('\n');
    out
}

/// Group the touched files by owning package; `Err` names the first file
/// with no Cargo.toml above it. Split out of `verify` (the lines gate).
fn group_touched_by_pkg(touched: &[&FileEditSet]) -> Result<HashMap<PathBuf, Vec<usize>>, PathBuf> {
    let mut by_pkg: HashMap<PathBuf, Vec<usize>> = HashMap::new();
    for (idx, f) in touched.iter().enumerate() {
        let Some(pkg) = owning_package_root(&f.path) else {
            return Err(f.path.clone());
        };
        by_pkg.entry(pkg).or_default().push(idx);
    }
    Ok(by_pkg)
}

/// touched-file index → owning-package index (T0b bookkeeping), packages
/// visited in sorted order so the indexes are deterministic. Split out of
/// `verify` (the lines gate).
fn pkg_index_of(touched: &[&FileEditSet], by_pkg: &HashMap<PathBuf, Vec<usize>>) -> Vec<usize> {
    let mut pkgs: Vec<&PathBuf> = by_pkg.keys().collect();
    pkgs.sort();
    let mut pkg_of = vec![0; touched.len()];
    for (pi, pkg) in pkgs.iter().enumerate() {
        for &idx in &by_pkg[*pkg] {
            pkg_of[idx] = pi;
        }
    }
    pkg_of
}

/// Plan 329 P2: classify a `run_check` `Err` into its refusal class —
/// spawn failures carry the pinned [`CARGO_SPAWN_FAIL_PREFIX`]; every
/// other `Err` is a cargo-level refusal (non-zero exit with no JSON, or
/// the zero-JSON tightening). Free fn so the unit test pins the exact
/// predicate a message change would have to break loudly.
fn tally_run_check_err(report: &mut VerifyReport, err: &str) {
    if err.starts_with(CARGO_SPAWN_FAIL_PREFIX) {
        report.refusals.spawn_failure += 1;
    } else {
        report.refusals.cargo_refusal += 1;
    }
}

/// Mutable per-file state across verify rounds.
struct LoopState {
    current: Vec<String>,
    applied: Vec<Vec<bool>>,
    /// Files rewritten by the latest `attribute_and_revert` round (T0b:
    /// their packages, and every package depending on them, re-check).
    modified: Vec<bool>,
}

/// One revert-round outcome: progress, or a terminal restore-all.
enum RevertStep {
    Progress,
    RestoreAll(&'static str),
}

/// Steps 4-5 of the loop: attribute error lines onto edits + revert the
/// suspects (span-level where validatable, whole-file otherwise). Writes
/// modified files back; appends to `report.reverted`.
fn attribute_and_revert(
    touched: &[&FileEditSet],
    canon: &[PathBuf],
    error_lines: &HashMap<PathBuf, Vec<(usize, usize)>>,
    state: &mut LoopState,
    report: &mut VerifyReport,
) -> RevertStep {
    let mut attributed_any = false;
    let mut reverted_this_round = false;
    for (idx, f) in touched.iter().enumerate() {
        let lines = match error_lines.get(&canon[idx]) {
            Some(l) => l.clone(),
            None => continue,
        };
        attributed_any = true;
        // Suspects: edits whose final line falls inside an error span.
        let suspects: Vec<usize> = f
            .edits
            .iter()
            .enumerate()
            .filter(|(i, e)| state.applied[idx][*i] && line_in_ranges(e.final_line, &lines))
            .map(|(i, _)| i)
            .collect();
        if suspects.is_empty() {
            // Error in our file but not on an edit line — the
            // semantic-ripple case. Whole-file revert.
            revert_whole_file(&mut state.current[idx], &mut state.applied[idx], f);
            report.reverted.push(RevertRecord {
                path: f.path.clone(),
                rule_id: "(whole file)".to_string(),
                line: lines.first().map_or(0, |r| r.0),
                whole_file: true,
                behavioral: false,
                counterexample: None,
            });
            reverted_this_round = true;
        } else {
            for i in suspects {
                let span_ok =
                    revert_single_edit(&mut state.current[idx], &mut state.applied[idx], f, i);
                report.reverted.push(RevertRecord {
                    path: f.path.clone(),
                    rule_id: f.edits[i].rule_id.clone(),
                    line: f.edits[i].final_line,
                    whole_file: !span_ok,
                    behavioral: false,
                    counterexample: None,
                });
                if !span_ok {
                    // Span validation failed — degrade to whole-file.
                    revert_whole_file(&mut state.current[idx], &mut state.applied[idx], f);
                }
                reverted_this_round = true;
            }
        }
        // Write the modified text back before the next check.
        let _ = std::fs::write(&f.path, &state.current[idx]);
        state.modified[idx] = true;
    }

    if !attributed_any {
        // Cascade: errors only in files we did not edit — the culprit is
        // a semantic ripple we cannot attribute.
        return RevertStep::RestoreAll("(cascade)");
    }
    if !reverted_this_round {
        // Errors persist but nothing was revertible (progress guarantee:
        // the loop always ends via this arm).
        return RevertStep::RestoreAll("(unattributed)");
    }
    RevertStep::Progress
}

/// Restore every touched file to its original (catastrophic-failure path —
/// never leave unverified writes behind).
fn restore_all(touched: &[&FileEditSet]) {
    for f in touched {
        let _ = std::fs::write(&f.path, &f.original);
    }
}

/// Step 2 of the loop: write every fixed file to disk. Returns `true` on a
/// write failure (the report carries the refusal + the message; the caller
/// restores everything).
fn write_all_fixed(touched: &[&FileEditSet], report: &mut VerifyReport) -> bool {
    for f in touched {
        if let Err(e) = std::fs::write(&f.path, &f.fixed) {
            report.refusals.write_failed += 1;
            report.error = Some(format!("write failed for {}: {e}", f.path.display()));
            return true;
        }
    }
    false
}

/// The run-end tally: which files/edits survived (split out of `verify` —
/// the lines gate).
fn tally_survivors(touched: &[&FileEditSet], state: &LoopState, report: &mut VerifyReport) {
    for (idx, _f) in touched.iter().enumerate() {
        if state.applied[idx].iter().any(|a| *a) {
            report.kept_files += 1;
            report.kept_edits += state.applied[idx].iter().filter(|a| **a).count();
        }
    }
}

/// Restore the loop state + disk for every file still holding edits.
fn restore_all_state(touched: &[&FileEditSet], state: &mut LoopState) {
    for (idx, f) in touched.iter().enumerate() {
        revert_whole_file(&mut state.current[idx], &mut state.applied[idx], f);
    }
}

/// Is 1-based `line` inside any `(start, end)` inclusive range?
fn line_in_ranges(line: usize, ranges: &[(usize, usize)]) -> bool {
    ranges.iter().any(|(s, e)| line >= *s && line <= *e)
}

/// Revert every still-applied edit in the file (back to the original).
fn revert_whole_file(current: &mut String, applied: &mut [bool], f: &FileEditSet) {
    current.clone_from(&f.original);
    applied.fill(false);
}

/// Revert ONE edit: locate its replacement on the edit's final line in
/// `current`, validate byte-exact, splice the original text back.
/// Returns `false` when the span cannot be validated (the caller degrades
/// to whole-file). Multi-line replacements are matched by their first
/// line, then the full replacement length is validated.
fn revert_single_edit(
    current: &mut String,
    applied: &mut [bool],
    f: &FileEditSet,
    i: usize,
) -> bool {
    let e = &f.edits[i];
    let Some(span_start) = find_replacement_on_line(current, e.final_line, &e.replacement) else {
        return false;
    };
    let span_end = span_start + e.replacement.len();
    if current.get(span_start..span_end) != Some(e.replacement.as_str()) {
        return false; // text drifted — not safe to surgically revert
    }
    current.replace_range(span_start..span_end, &e.restore);
    applied[i] = false;
    true
}

/// Byte offset where `replacement` starts on 1-based `line` of `text`
/// (matched by the replacement's first line — the search is bounded to
/// THE line, but the full replacement may extend past its newline).
/// `None` when the line or the text cannot be found.
fn find_replacement_on_line(text: &str, line: usize, replacement: &str) -> Option<usize> {
    if line == 0 {
        return None;
    }
    let mut seen = 0usize;
    let mut line_start = 0usize;
    if line > 1 {
        for (n, ch) in text.char_indices() {
            if ch == '\n' {
                seen += 1;
                if seen == line - 1 {
                    line_start = n + 1;
                    break;
                }
            }
        }
        if seen < line - 1 {
            return None; // fewer lines than that
        }
    }
    let line_end = text[line_start..]
        .find('\n')
        .map_or(text.len(), |n| line_start + n);
    let line_text = &text[line_start..line_end];
    let first_repl_line = replacement.lines().next().unwrap_or("");
    if first_repl_line.is_empty() {
        return None;
    }
    let col = line_text.find(first_repl_line)?;
    Some(line_start + col)
}

// Walk up from a package root to the workspace root is now
// `crate::compile_oracle::workspace_root`; the manifest walk lives
// beside it (Plan 019 T0.3).

// ── cheap manifest scans (verify-specific) ───────────────────────────────
/// Cheap text scan: does this manifest text reference the dependency
/// `dep`? Matches `dep = ...` / `dep = { ... }` under any dependencies
/// table — precise enough for a hard-skip gate (the rewrite cannot
/// compile without the dep, so a false negative only skips an edit; a
/// false positive lets cargo catch it).
#[must_use]
pub fn manifest_has_dep(manifest_text: &str, dep: &str) -> bool {
    let table_entry = format!("{dep} =");
    manifest_text
        .lines()
        .any(|l| l.trim_start().starts_with(&table_entry))
        || manifest_text.contains(&format!("\"{dep}\""))
}

/// Issue 031 H3: count the package's non-default declared features (cheap
/// text scan of the `[features]` table — keys not covered by `default`'s
/// dependency list). The `--verify` baseline runs default-features
/// `cargo check`, so code behind these features is NOT compile-gated; the
/// caller warns + suggests `--verify-args "--all-features"`. A misparse
/// yields 0 (silent) or a spurious warning — never a wrong gate.
#[must_use]
pub fn manifest_nondefault_feature_count(manifest_text: &str) -> usize {
    let (defaults, keys) = manifest_feature_names(manifest_text);
    keys.into_iter()
        .filter(|k| !defaults.iter().any(|d| d == k))
        .count()
}

// The manifest-gate parser substrate (feature tables + target rows) moved to
// the UNGATED `crate::manifest_gate` — the auto-oracle's gap-arming census
// must share the SAME parser at every feature posture (clippy_oracle
// compiles ungated, this module does not). Re-exported here so every
// existing call site — the bin's P43 arm, this suite, downstream paths —
// keeps its stable path.
pub use crate::manifest_gate::{
    AutoFlags, FeatureSet, TargetRow, covering_targets, feature_set_from_args,
    manifest_feature_names, manifest_targets,
};

// ── the post-heal cfg audit (the 2026-09-10 intake) ─────────────────────
//
// The `--verify` gate compiles at the INVOCATION's feature state, so an
// edit inside a `#[cfg(feature = …)]` region can be reported "verified"
// without ever having been compiled. Two recorded casualties: the E0631
// point-free filter closure behind `score_bench` (2026-09-09, `ce74bac` —
// verified green at default features, broke the feature build for 3 days)
// and the `pvp_karma` load-bearing `mut` dropped under a partial feature
// set (P13 — `--verify-args` was PASSED and the coarse Issue-031-H3
// warning correctly stayed silent; the set simply lacked that one
// feature). The verifier is the only honest place for this guard: the
// proposers are typeless (syn), so coercion/liveness-load-bearing
// rewrites are undecidable there.
//
// The audit is REPORT-ONLY (a mark, never a revert): it names each kept
// edit whose enclosing cfg context the baseline provably did not compile,
// plus the exact `--verify-args` re-run that would cover it.
//
// The binding-association half (P13's literal shape, 2026-09-14): an edit
// on a `let` declaring a binding that is ASSIGNED, compound-assigned,
// `&mut`-borrowed, or method-called inside a cfg'd region the baseline
// did not compile is marked too — the `unused_mut` casualty class, where
// the edit sits OUTSIDE the gate and only the load-bearing USAGE lives
// inside it. Association is name-based (v1): single-ident `let` pats only
// (tuple/struct pats and fn params out of scope), method-call receivers
// count as mutations (syn cannot see &self vs &mut self — over-marking,
// conservative), mutations inside macro bodies are invisible, and
// shadowed same-name bindings may over-mark.

/// Issue 182: one candidate parent source for an edited file — the file
/// whose `mod <name>;` declaration may gate the whole edited file. The
/// CALLER owns the file I/O (the audit stays pure syn); several candidates
/// may be supplied per edited file (see
/// [`parent_module_decl_candidates`]), ordered by preference — the audit
/// binds the first one that actually declares the module.
#[derive(Debug, Clone, PartialEq)]
pub struct ParentSource {
    /// The parent file the declaration lives in (mark provenance).
    pub path: PathBuf,
    /// The parent file's full text.
    pub content: String,
}

/// The module name an edited source file contributes to its parent's
/// tree: the file stem, or — for a `mod.rs` file — the enclosing
/// directory's name. Crate-root-shaped files (`lib.rs`, `main.rs`) have
/// no parent-module declaration and return `None`.
#[must_use]
pub fn module_name_of(file: &Path) -> Option<String> {
    let stem = file.file_stem()?.to_str()?;
    if stem == "lib" || stem == "main" {
        return None;
    }
    if stem == "mod" {
        let dir = file.parent()?;
        return dir.file_name()?.to_str().map(str::to_string);
    }
    Some(stem.to_string())
}

/// Candidate parent files whose `mod <name>;` declaration may gate this
/// file (issue 182, one hop), most-specific first. Deliberately
/// over-approximate: a candidate that does not exist is skipped by the
/// caller (read failure) and one whose text declares no matching module
/// is rejected by the audit — a wrong candidate is inert, never a wrong
/// mark. Covers both layouts — `dir/foo.rs` (decl in `dir.rs`'s sibling
/// file or `dir/mod.rs`) and `dir/foo/mod.rs` (decl in `dir.rs` or
/// `dir/mod.rs`) — plus depth-1 files whose declaration rides the crate
/// root (`lib.rs` / `main.rs`).
#[must_use]
pub fn parent_module_decl_candidates(file: &Path) -> Vec<PathBuf> {
    if module_name_of(file).is_none() {
        return Vec::new();
    }
    let Some(dir) = file.parent() else {
        return Vec::new();
    };
    let is_mod_file = file.file_stem() == Some(std::ffi::OsStr::new("mod"));
    let decl_base: &Path = if is_mod_file {
        dir.parent().unwrap_or(dir)
    } else {
        dir
    };
    let mut out: Vec<PathBuf> = Vec::new();
    if let Some(base_name) = decl_base.file_name() {
        if let Some(par) = decl_base.parent() {
            let mut sibling = std::ffi::OsString::from(base_name);
            sibling.push(".rs");
            out.push(par.join(sibling));
        }
    }
    for tail in ["mod.rs", "lib.rs", "main.rs"] {
        let cand = decl_base.join(tail);
        if !out.contains(&cand) {
            out.push(cand);
        }
    }
    out.shrink_to_fit();
    out
}

/// Load readable immediate parent candidates in module resolution order.
/// Missing or unreadable parents cannot establish a declaration.
#[must_use]
pub fn read_parent_module_sources(file: &Path) -> Vec<ParentSource> {
    parent_module_decl_candidates(file)
        .into_iter()
        .filter_map(|path| {
            if !path.is_file() {
                return None;
            }
            let content = std::fs::read_to_string(&path).ok()?;
            Some(ParentSource { path, content })
        })
        .collect()
}

/// outcome of scanning one parent source for `mod <name>;` declarations.
enum DeclScan {
    /// No file-child declaration of this module in this source — the
    /// caller may try the next candidate.
    NoDecl,
    /// Declared, with the AND-folded gate of every twin declaration
    /// (`#[cfg(a)] mod x; #[cfg(b)] mod x;` — the file compiles when ANY
    /// gate does). Empty = declared UNGATED (unconditionally compiled).
    Declared(Vec<CfgExpr>),
}

/// Scan one parent source for the `mod <name>;` declaration(s) of a
/// file-child module. Inline `mod name { … }` bodies are NOT file
/// children and are ignored; `#[path = …]`-redirected declarations are
/// out of scope (documented divergence — the audit cannot know the
/// redirect target without cargo's resolution).
fn parent_decl_gates(parent_src: &str, name: &str) -> DeclScan {
    let Ok(parsed) = syn::parse_file(parent_src) else {
        return DeclScan::NoDecl;
    };
    let mut gates: Vec<CfgExpr> = Vec::new();
    let mut declared = false;
    for item in &parsed.items {
        if let syn::Item::Mod(m) = item {
            if m.ident == name && m.content.is_none() {
                declared = true;
                let exprs: Vec<CfgExpr> = m.attrs.iter().filter_map(cfg_expr_from_attr).collect();
                if !exprs.is_empty() {
                    gates.push(conjoin(exprs));
                }
            }
        }
    }
    if declared {
        DeclScan::Declared(gates)
    } else {
        DeclScan::NoDecl
    }
}

/// One cfg predicate, restricted to what the audit can evaluate.
#[derive(Debug, Clone, PartialEq)]
enum CfgAtom {
    Feature(String),
    /// `test` — the gate runs `cargo check --all-targets`, which compiles
    /// the test targets, so `#[cfg(test)]` code IS verified.
    Test,
    /// A host predicate the healer can settle from its own build
    /// (the gate compiles for the host it runs on).
    Host(String, Option<String>),
    /// Anything else (doc, version, compiler, unknown keys…) — undecidable.
    Other,
}

#[derive(Debug, Clone)]
enum CfgExpr {
    Atom(CfgAtom),
    Not(Box<CfgExpr>),
    All(Vec<CfgExpr>),
    Any(Vec<CfgExpr>),
}

impl CfgExpr {
    /// The raw source text (for the report's "undecidable" column).
    fn render(&self) -> String {
        match self {
            Self::Atom(CfgAtom::Feature(f)) => format!("feature = \"{f}\""),
            Self::Atom(CfgAtom::Test) => "test".to_string(),
            Self::Atom(CfgAtom::Host(k, Some(v))) => format!("{k} = \"{v}\""),
            Self::Atom(CfgAtom::Host(k, None)) => k.clone(),
            Self::Atom(CfgAtom::Other) => "<opaque>".to_string(),
            Self::Not(inner) => format!("not({})", inner.render()),
            Self::All(parts) => {
                format!(
                    "all({})",
                    parts
                        .iter()
                        .map(Self::render)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            Self::Any(parts) => {
                format!(
                    "any({})",
                    parts
                        .iter()
                        .map(Self::render)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
    }

    /// Every `feature = "…"` name mentioned (for the not-enabled column).
    fn feature_names(&self, out: &mut Vec<String>) {
        match self {
            Self::Atom(CfgAtom::Feature(f)) => {
                if !out.contains(f) {
                    out.push(f.clone());
                }
            }
            Self::Not(inner) => inner.feature_names(out),
            Self::All(parts) | Self::Any(parts) => {
                for p in parts {
                    p.feature_names(out);
                }
            }
            Self::Atom(_) => {}
        }
    }
}

/// Three-valued evaluation: `True` = provably compiled by the gate,
/// `False` = provably compiled to NOTHING, `Unknown` = undecidable from
/// the manifest + args alone.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tv {
    True,
    False,
    Unknown,
}

fn eval_cfg(expr: &CfgExpr, set: &FeatureSet) -> Tv {
    match expr {
        CfgExpr::Atom(CfgAtom::Feature(f)) => {
            if set.contains(f) {
                Tv::True
            } else {
                Tv::False
            }
        }
        CfgExpr::Atom(CfgAtom::Test) => Tv::True,
        CfgExpr::Atom(CfgAtom::Host(key, want)) => {
            // Settled from the healer's OWN build: the verify gate compiles
            // for the host it runs on, so the healer's cfg truth IS the
            // gate's cfg truth for these atoms.
            let truth: Option<bool> = match (key.as_str(), want.as_deref()) {
                ("target_os", Some(v)) => Some(std::env::consts::OS == v),
                ("target_arch", Some(v)) => Some(std::env::consts::ARCH == v),
                ("target_pointer_width", Some(v)) => {
                    Some((std::mem::size_of::<usize>() * 8).to_string() == v)
                }
                ("target_family", Some(v)) => Some(std::env::consts::FAMILY == v),
                ("unix", None) => Some(std::cfg!(unix)),
                ("windows", None) => Some(std::cfg!(windows)),
                _ => None,
            };
            match truth {
                Some(true) => Tv::True,
                Some(false) => Tv::False,
                None => Tv::Unknown,
            }
        }
        CfgExpr::Atom(CfgAtom::Other) => Tv::Unknown,
        CfgExpr::Not(inner) => match eval_cfg(inner, set) {
            Tv::True => Tv::False,
            Tv::False => Tv::True,
            Tv::Unknown => Tv::Unknown,
        },
        CfgExpr::All(parts) => {
            let mut any_unknown = false;
            for p in parts {
                match eval_cfg(p, set) {
                    Tv::False => return Tv::False,
                    Tv::Unknown => any_unknown = true,
                    Tv::True => {}
                }
            }
            if any_unknown { Tv::Unknown } else { Tv::True }
        }
        CfgExpr::Any(parts) => {
            let mut any_unknown = false;
            for p in parts {
                match eval_cfg(p, set) {
                    Tv::True => return Tv::True,
                    Tv::Unknown => any_unknown = true,
                    Tv::False => {}
                }
            }
            if any_unknown { Tv::Unknown } else { Tv::False }
        }
    }
}

/// Parse `#[cfg(<meta>)]` attribute tokens into a [`CfgExpr`]. `cfg_attr`
/// never gates compilation of the item itself and is skipped.
fn cfg_expr_from_attr(attr: &syn::Attribute) -> Option<CfgExpr> {
    let syn::Meta::List(list) = &attr.meta else {
        return None;
    };
    if !list.path.is_ident("cfg") {
        return None;
    }
    let parsed: syn::punctuated::Punctuated<syn::Meta, syn::Token![,]> = list
        .parse_args_with(syn::punctuated::Punctuated::parse_terminated)
        .ok()?;
    let mut exprs: Vec<CfgExpr> = Vec::new();
    for meta in &parsed {
        exprs.push(cfg_expr_from_meta(meta)?);
    }
    match exprs.len() {
        0 => None,
        1 => Some(exprs.pop().expect("len checked")),
        // `#[cfg(a)] #[cfg(b)]` on one item ANDs; a comma-separated list in
        // ONE cfg is not valid rustc, but ANDing is the conservative read.
        _ => Some(CfgExpr::All(exprs)),
    }
}

fn cfg_expr_from_meta(meta: &syn::Meta) -> Option<CfgExpr> {
    match meta {
        syn::Meta::Path(p) => {
            let ident = p.segments.last()?.ident.to_string();
            let atom = match ident.as_str() {
                "test" => CfgAtom::Test,
                "unix" | "windows" => CfgAtom::Host(ident, None),
                _ => CfgAtom::Other,
            };
            Some(CfgExpr::Atom(atom))
        }
        syn::Meta::List(list) => {
            let inner: syn::punctuated::Punctuated<syn::Meta, syn::Token![,]> = list
                .parse_args_with(syn::punctuated::Punctuated::parse_terminated)
                .ok()?;
            let mut parts: Vec<CfgExpr> = Vec::new();
            for m in &inner {
                parts.push(cfg_expr_from_meta(m)?);
            }
            if list.path.is_ident("all") {
                Some(CfgExpr::All(parts))
            } else if list.path.is_ident("any") {
                Some(CfgExpr::Any(parts))
            } else if list.path.is_ident("not") {
                let mut it = parts.into_iter();
                let first = it.next()?;
                Some(CfgExpr::Not(Box::new(first)))
            } else {
                Some(CfgExpr::Atom(CfgAtom::Other))
            }
        }
        syn::Meta::NameValue(nv) => {
            let key = nv.path.segments.last()?.ident.to_string();
            let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = &nv.value
            else {
                return Some(CfgExpr::Atom(CfgAtom::Other));
            };
            match key.as_str() {
                "feature" => Some(CfgExpr::Atom(CfgAtom::Feature(s.value()))),
                "target_os" | "target_arch" | "target_pointer_width" | "target_family" => {
                    Some(CfgExpr::Atom(CfgAtom::Host(key, Some(s.value()))))
                }
                _ => Some(CfgExpr::Atom(CfgAtom::Other)),
            }
        }
    }
}

/// One cfg-gated region in the fixed source: a line range + its predicate.
struct CfgRegion {
    start_line: usize,
    end_line: usize,
    expr: CfgExpr,
    /// Issue 182: set when the region is the WHOLE-FILE gate resolved from
    /// the file's `mod` declaration in a parent source — provenance for the
    /// audit mark (`None` for inline in-file regions).
    decl_parent: Option<PathBuf>,
}

/// Fold one node's cfg attrs into a single predicate (multiple attrs AND,
/// matching rustc's semantics for `#[cfg(a)] #[cfg(b)]`).
fn conjoin(mut exprs: Vec<CfgExpr>) -> CfgExpr {
    match exprs.len() {
        0 => CfgExpr::Atom(CfgAtom::Other),
        1 => exprs.pop().expect("len checked"),
        _ => CfgExpr::All(exprs),
    }
}

fn span_lines<S: syn::spanned::Spanned>(node: &S) -> Option<(usize, usize)> {
    let span = node.span();
    let start = span.start();
    let end = span.end();
    // proc_macro2 fallback spans are 1-based lines; a degenerate
    // 0-column/0-line fallback (unparseable spans) is refused.
    if start.line == 0 || end.line == 0 {
        return None;
    }
    Some((start.line, end.line))
}

/// Attributes of an `Item`/`ImplItem`/`TraitItem`/`Stmt` without matching
/// every variant by hand (syn 2 exposes attrs as FIELDS on the variants;
/// these small match shims are the honest accessors).
fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Const(i) => &i.attrs,
        syn::Item::Enum(i) => &i.attrs,
        syn::Item::ExternCrate(i) => &i.attrs,
        syn::Item::Fn(i) => &i.attrs,
        syn::Item::ForeignMod(i) => &i.attrs,
        syn::Item::Impl(i) => &i.attrs,
        syn::Item::Macro(i) => &i.attrs,
        syn::Item::Mod(i) => &i.attrs,
        syn::Item::Static(i) => &i.attrs,
        syn::Item::Struct(i) => &i.attrs,
        syn::Item::Trait(i) => &i.attrs,
        syn::Item::TraitAlias(i) => &i.attrs,
        syn::Item::Type(i) => &i.attrs,
        syn::Item::Union(i) => &i.attrs,
        syn::Item::Use(i) => &i.attrs,
        // syn's item enums are #[non_exhaustive]; Verbatim and any future
        // variant carry no attrs we can reach this way.
        _ => &[],
    }
}

fn impl_item_attrs(ii: &syn::ImplItem) -> &[syn::Attribute] {
    match ii {
        syn::ImplItem::Const(i) => &i.attrs,
        syn::ImplItem::Fn(i) => &i.attrs,
        syn::ImplItem::Macro(i) => &i.attrs,
        syn::ImplItem::Type(i) => &i.attrs,
        _ => &[],
    }
}

fn trait_item_attrs(ti: &syn::TraitItem) -> &[syn::Attribute] {
    match ti {
        syn::TraitItem::Const(i) => &i.attrs,
        syn::TraitItem::Fn(i) => &i.attrs,
        syn::TraitItem::Macro(i) => &i.attrs,
        syn::TraitItem::Type(i) => &i.attrs,
        _ => &[],
    }
}

fn stmt_attrs(stmt: &syn::Stmt) -> &[syn::Attribute] {
    match stmt {
        syn::Stmt::Local(i) => &i.attrs,
        syn::Stmt::Item(i) => item_attrs(i),
        syn::Stmt::Expr(_, _) => &[],
        syn::Stmt::Macro(i) => &i.attrs,
    }
}

fn item_cfg_regions(item: &syn::Item, out: &mut Vec<CfgRegion>) {
    let exprs: Vec<CfgExpr> = item_attrs(item)
        .iter()
        .filter_map(cfg_expr_from_attr)
        .collect();
    if let (Some((start, end)), false) = (span_lines(item), exprs.is_empty()) {
        out.push(CfgRegion {
            decl_parent: None,
            start_line: start,
            end_line: end,
            expr: conjoin(exprs),
        });
    }
    match item {
        syn::Item::Mod(syn::ItemMod {
            content: Some((_, items)),
            ..
        }) => {
            for inner in items {
                item_cfg_regions(inner, out);
            }
        }
        syn::Item::Impl(syn::ItemImpl { items, .. }) => {
            for ii in items {
                let inner_exprs: Vec<CfgExpr> = impl_item_attrs(ii)
                    .iter()
                    .filter_map(cfg_expr_from_attr)
                    .collect();
                if let (Some((s, e)), false) = (span_lines(ii), inner_exprs.is_empty()) {
                    out.push(CfgRegion {
                        decl_parent: None,
                        start_line: s,
                        end_line: e,
                        expr: conjoin(inner_exprs),
                    });
                }
                if let syn::ImplItem::Fn(f) = ii {
                    stmt_cfg_regions(&f.block.stmts, out);
                }
            }
        }
        syn::Item::Trait(syn::ItemTrait { items, .. }) => {
            for ti in items {
                let inner_exprs: Vec<CfgExpr> = trait_item_attrs(ti)
                    .iter()
                    .filter_map(cfg_expr_from_attr)
                    .collect();
                if let (Some((s, e)), false) = (span_lines(ti), inner_exprs.is_empty()) {
                    out.push(CfgRegion {
                        decl_parent: None,
                        start_line: s,
                        end_line: e,
                        expr: conjoin(inner_exprs),
                    });
                }
                if let syn::TraitItem::Fn(syn::TraitItemFn {
                    default: Some(block),
                    ..
                }) = ti
                {
                    stmt_cfg_regions(&block.stmts, out);
                }
            }
        }
        syn::Item::Fn(f) => stmt_cfg_regions(&f.block.stmts, out),
        _ => {}
    }
}

/// Statement-position cfg regions (the P13 `pvp_karma` class: a cfg'd
/// block inside a fn body re-assigning a binding the edit touched). v1
/// covers item-level gates, fn/impl/trait item bodies, statement-position
/// `#[cfg]` blocks/lets, and cfg'd match arms; attributes on inner
/// non-statement expressions and struct fields are out of scope.
fn stmt_cfg_regions(stmts: &[syn::Stmt], out: &mut Vec<CfgRegion>) {
    for stmt in stmts {
        let exprs: Vec<CfgExpr> = stmt_attrs(stmt)
            .iter()
            .filter_map(cfg_expr_from_attr)
            .collect();
        if let (Some((s, e)), false) = (span_lines(stmt), exprs.is_empty()) {
            out.push(CfgRegion {
                decl_parent: None,
                start_line: s,
                end_line: e,
                expr: conjoin(exprs),
            });
        }
        match stmt {
            syn::Stmt::Item(inner) => item_cfg_regions(inner, out),
            syn::Stmt::Expr(e, _) => {
                // A cfg'd statement-position block (`#[cfg(x)] { … }`, the
                // P13 pvp_karma shape) carries its attrs on the ExprBlock
                // itself, not on the Stmt — catch it here, then recurse.
                if let syn::Expr::Block(be) = e {
                    let block_exprs: Vec<CfgExpr> =
                        be.attrs.iter().filter_map(cfg_expr_from_attr).collect();
                    if let (Some((s, e2)), false) = (span_lines(stmt), block_exprs.is_empty()) {
                        out.push(CfgRegion {
                            decl_parent: None,
                            start_line: s,
                            end_line: e2,
                            expr: conjoin(block_exprs),
                        });
                    }
                }
                expr_cfg_regions(e, out);
            }
            _ => {}
        }
    }
}

fn expr_cfg_regions(expr: &syn::Expr, out: &mut Vec<CfgRegion>) {
    match expr {
        syn::Expr::Block(syn::ExprBlock { block, .. })
        | syn::Expr::Unsafe(syn::ExprUnsafe { block, .. })
        | syn::Expr::Const(syn::ExprConst { block, .. }) => {
            stmt_cfg_regions(&block.stmts, out);
        }
        syn::Expr::If(syn::ExprIf {
            then_branch,
            else_branch,
            ..
        }) => {
            stmt_cfg_regions(&then_branch.stmts, out);
            if let Some((_, els)) = else_branch {
                expr_cfg_regions(els, out);
            }
        }
        syn::Expr::Match(syn::ExprMatch { arms, .. }) => {
            for arm in arms {
                let exprs: Vec<CfgExpr> = arm.attrs.iter().filter_map(cfg_expr_from_attr).collect();
                if let (Some((s, e)), false) = (span_lines(arm), exprs.is_empty()) {
                    out.push(CfgRegion {
                        decl_parent: None,
                        start_line: s,
                        end_line: e,
                        expr: conjoin(exprs),
                    });
                }
                expr_cfg_regions(&arm.body, out);
            }
        }
        syn::Expr::Loop(syn::ExprLoop { body, .. }) => stmt_cfg_regions(&body.stmts, out),
        _ => {}
    }
}

/// The features missing (and gates undecidable) for ONE region under the
/// gate's feature set — `None` when the baseline provably compiled the
/// region (`Tv::True`). Shared by the span path and the binding path.
fn region_gap(r: &CfgRegion, set: &FeatureSet) -> Option<(Vec<String>, Vec<String>)> {
    if eval_cfg(&r.expr, set) == Tv::True {
        return None;
    }
    let mut features: Vec<String> = Vec::new();
    r.expr.feature_names(&mut features);
    let missing: Vec<String> = features
        .iter()
        .filter(|f| !set.contains(f.as_str()))
        .cloned()
        .collect();
    if missing.is_empty() {
        // Off for a non-additive reason (`not(feature)` with the feature
        // on, or an undecidable atom) — --features cannot fix it; report
        // the raw gate.
        Some((Vec::new(), vec![r.expr.render()]))
    } else {
        let und = if eval_cfg(&r.expr, set) == Tv::Unknown {
            vec![r.expr.render()]
        } else {
            Vec::new()
        };
        Some((missing, und))
    }
}

/// A plain single-segment path expression (`slots`), not `a::b`, not a
/// field (`self.x`) — the shape a local-binding mutation must have.
fn path_ident(expr: &syn::Expr) -> Option<String> {
    if let syn::Expr::Path(syn::ExprPath { path, .. }) = expr {
        if path.segments.len() == 1 && path.leading_colon.is_none() {
            let seg = &path.segments[0];
            if seg.arguments.is_none() {
                return Some(seg.ident.to_string());
            }
        }
    }
    None
}

/// Name-and-line scan for the binding-association path: where each
/// single-ident `let` lives, and where each mutability-requiring use of
/// an identifier occurs. Line-keyed so region membership is decided by
/// the SAME spans the span path uses.
struct BindingScan {
    /// `(ident, start_line, end_line)` of every single-ident `let`.
    lets: Vec<(String, usize, usize)>,
    /// `(ident, line)` of every assignment / compound assignment /
    /// `&mut` borrow / method-call receiver on a plain identifier.
    mutations: Vec<(String, usize)>,
}

impl BindingScan {
    fn of(file: &syn::File) -> Self {
        let mut scan = BindingScan {
            lets: Vec::new(),
            mutations: Vec::new(),
        };
        syn::visit::visit_file(&mut scan, file);
        scan
    }
}

impl<'ast> syn::visit::Visit<'ast> for BindingScan {
    fn visit_expr_assign(&mut self, i: &'ast syn::ExprAssign) {
        if let (Some(id), Some((l, _))) = (path_ident(&i.left), span_lines(i.left.as_ref())) {
            self.mutations.push((id, l));
        }
        syn::visit::visit_expr_assign(self, i);
    }

    fn visit_expr_binary(&mut self, i: &'ast syn::ExprBinary) {
        let is_assign_op = matches!(
            i.op,
            syn::BinOp::AddAssign(_)
                | syn::BinOp::SubAssign(_)
                | syn::BinOp::MulAssign(_)
                | syn::BinOp::DivAssign(_)
                | syn::BinOp::RemAssign(_)
                | syn::BinOp::BitXorAssign(_)
                | syn::BinOp::BitAndAssign(_)
                | syn::BinOp::BitOrAssign(_)
                | syn::BinOp::ShlAssign(_)
                | syn::BinOp::ShrAssign(_)
        );
        if is_assign_op {
            if let (Some(id), Some((l, _))) = (path_ident(&i.left), span_lines(i.left.as_ref())) {
                self.mutations.push((id, l));
            }
        }
        syn::visit::visit_expr_binary(self, i);
    }

    fn visit_expr_reference(&mut self, i: &'ast syn::ExprReference) {
        // `&mut x` — syn 2 models a reference as its own expr kind, not a
        // unary op; `mutability` carries the `mut` token.
        if i.mutability.is_some() {
            if let (Some(id), Some((l, _))) = (path_ident(&i.expr), span_lines(i.expr.as_ref())) {
                self.mutations.push((id, l));
            }
        }
        syn::visit::visit_expr_reference(self, i);
    }

    fn visit_expr_method_call(&mut self, i: &'ast syn::ExprMethodCall) {
        // syn cannot see &self vs &mut self — treat every plain-ident
        // receiver as mutability-requiring (over-marking, conservative).
        if let (Some(id), Some((l, _))) = (path_ident(&i.receiver), span_lines(i.receiver.as_ref()))
        {
            self.mutations.push((id, l));
        }
        syn::visit::visit_expr_method_call(self, i);
    }

    fn visit_local(&mut self, i: &'ast syn::Local) {
        if let syn::Pat::Ident(pi) = &i.pat {
            if let Some((s, e)) = span_lines(&i.pat) {
                self.lets.push((pi.ident.to_string(), s, e));
            }
        }
        syn::visit::visit_local(self, i);
    }
}

/// A kept edit the baseline provably did not compile.
#[derive(Debug, Clone, PartialEq)]
pub struct CfgUnverified {
    pub path: PathBuf,
    pub line: usize,
    pub rule_id: String,
    /// Feature atoms in the enclosing gates that are NOT enabled — the
    /// re-run suggestion names exactly these.
    pub not_enabled: Vec<String>,
    /// Raw gate text for regions that could not be settled (undecidable
    /// atoms, or a gate that is OFF for a non-additive reason such as
    /// `not(feature = …)` with the feature ON).
    pub undecidable: Vec<String>,
    /// The local binding whose mutation evidence lives behind a gate the
    /// baseline did not compile (the binding-association path; `None` for
    /// direct span marks).
    pub binding: Option<String>,
    /// Issue 182: set when the mark comes from the file's `mod` declaration
    /// in a PARENT file (the whole-file gate class) — names that parent.
    pub mod_decl: Option<PathBuf>,
}

/// Audit a batch of file edits against the feature set the verify gate
/// compiled with. Pure syn pass over the FIXED content — no cargo, no I/O
/// (the caller owns manifest reading; line numbers are the
/// [`EditAtLine::final_line`]s, consistent with `FileEditSet::fixed`).
///
/// Divergences (documented, conservative direction — an unmarked edit
/// never has mutability evidence behind a gate this baseline skipped):
/// - `#[cfg] mod foo;` gating a whole child FILE is invisible to a
///   per-file parse — THIS fn does not see parent files; pass the
///   caller-resolved parents to [`cfg_unverified_edits_with_parents`]
///   (issue 182), which folds the declaration gate in as a whole-file
///   region;
/// - same-line siblings behind different gates conjoin (over-marking);
/// - `#[cfg_attr(...)]`, struct-field gates, and cfg on inner non-statement
///   expressions are out of scope;
/// - binding association is NAME-based, single-ident `let`s only: tuple /
///   struct-pattern lets and fn PARAMS are not associated (v1),
///   method-call receivers count as mutations without &self/&mut-self
///   visibility, mutations inside macro bodies are invisible, and
///   shadowed same-name bindings may over-mark — every miss is in the
///   mark direction, never in the silent direction.
#[must_use]
pub fn cfg_unverified_edits(files: &[FileEditSet], set: &FeatureSet) -> Vec<CfgUnverified> {
    cfg_unverified_edits_with_parents(files, set, &std::collections::HashMap::new())
}

/// Issue 182: fold each edited file's module-decl gate (resolved from the
/// caller-supplied parent sources) into `regions` as a WHOLE-FILE region —
/// every line of a file gated out at this posture sits behind the parent's
/// `#[cfg]`, so the per-edit scan + [`region_gap`] classify it exactly like
/// an inline cfg region. The first candidate that actually declares the
/// module binds; twin declarations take OR semantics (any satisfied gate
/// covers the file); an ungated declaration or no declaring candidate at
/// all pushes nothing.
fn push_module_decl_regions(
    f: &FileEditSet,
    cands: &[ParentSource],
    set: &FeatureSet,
    regions: &mut Vec<CfgRegion>,
) {
    let Some(name) = module_name_of(&f.path) else {
        return;
    };
    for ps in cands {
        let DeclScan::Declared(gates) = parent_decl_gates(&ps.content, &name) else {
            continue;
        };
        if gates.is_empty() || gates.iter().any(|g| eval_cfg(g, set) == Tv::True) {
            break; // ungated, or a twin arm covers this posture
        }
        let total = f.fixed.lines().count().max(1);
        for g in gates {
            regions.push(CfgRegion {
                start_line: 1,
                end_line: total,
                expr: g,
                decl_parent: Some(ps.path.clone()),
            });
        }
        break; // the first declaring candidate binds
    }
}

/// Issue 182 twin of [`cfg_unverified_edits`]: the same audit with the
/// caller-resolved PARENT sources. An edited file whose `mod` declaration
/// in a parent file carries a `#[cfg]` gate the verify posture does not
/// satisfy compiles to NOTHING at that posture — every kept edit in it is
/// behind a gate the baseline skipped, so the whole file is audited as one
/// region. `parents` maps an edited file's path to its candidate parent
/// sources ([`parent_module_decl_candidates`], read by the caller); the
/// FIRST candidate that actually declares the module binds — twin
/// declarations inside it take OR semantics (any satisfied gate covers
/// the file), an ungated declaration is inert, and no declaring candidate
/// at all leaves the file to the inline audit alone.
#[must_use]
pub fn cfg_unverified_edits_with_parents<S: std::hash::BuildHasher>(
    files: &[FileEditSet],
    set: &FeatureSet,
    parents: &std::collections::HashMap<PathBuf, Vec<ParentSource>, S>,
) -> Vec<CfgUnverified> {
    let mut marks: Vec<CfgUnverified> = Vec::new();
    for f in files {
        let Ok(parsed) = syn::parse_file(&f.fixed) else {
            continue; // the verifier already guarantees parseability
        };
        let mut regions: Vec<CfgRegion> = Vec::new();
        // Issue 182: resolve the module-decl gate BEFORE the inline scan —
        // a whole-file gate covers every line, so it rides the same
        // region/`region_gap` machinery as an inline cfg.
        if let Some(candidates) = parents.get(&f.path) {
            push_module_decl_regions(f, candidates, set, &mut regions);
        }
        for item in &parsed.items {
            item_cfg_regions(item, &mut regions);
        }
        if regions.is_empty() {
            continue;
        }
        let scan = BindingScan::of(&parsed);
        for e in &f.edits {
            let mut not_enabled: Vec<String> = Vec::new();
            let mut undecidable: Vec<String> = Vec::new();
            let mut binding: Option<String> = None;
            let mut mod_decl: Option<PathBuf> = None;
            for r in &regions {
                if e.final_line < r.start_line || e.final_line > r.end_line {
                    continue;
                }
                if let Some((missing, und)) = region_gap(r, set) {
                    for m in missing {
                        if !not_enabled.contains(&m) {
                            not_enabled.push(m);
                        }
                    }
                    for u in und {
                        if !undecidable.contains(&u) {
                            undecidable.push(u);
                        }
                    }
                    if r.decl_parent.is_some() && mod_decl.is_none() {
                        mod_decl.clone_from(&r.decl_parent);
                    }
                }
            }
            // The P13 binding path: the edit rewrites a `let` whose
            // binding is mutated inside an uncovered region — the
            // `unused_mut` casualty shape, where the edit sits outside
            // the gate and only the load-bearing usage lives inside it.
            for (ident, ls, le) in &scan.lets {
                if e.final_line < *ls || e.final_line > *le {
                    continue;
                }
                for (m_ident, m_line) in &scan.mutations {
                    if m_ident != ident || *m_line == e.final_line {
                        continue;
                    }
                    for r in &regions {
                        if *m_line < r.start_line || *m_line > r.end_line {
                            continue;
                        }
                        if let Some((missing, und)) = region_gap(r, set) {
                            for m in missing {
                                if !not_enabled.contains(&m) {
                                    not_enabled.push(m);
                                }
                            }
                            for u in und {
                                if !undecidable.contains(&u) {
                                    undecidable.push(u);
                                }
                            }
                            if binding.is_none() {
                                binding = Some(ident.clone());
                            }
                        }
                    }
                }
            }
            if !not_enabled.is_empty() || !undecidable.is_empty() {
                not_enabled.sort();
                undecidable.sort();
                marks.push(CfgUnverified {
                    path: f.path.clone(),
                    line: e.final_line,
                    rule_id: e.rule_id.clone(),
                    not_enabled,
                    undecidable,
                    binding,
                    mod_decl,
                });
            }
        }
    }
    marks
}

/// Render the audit tail for the report (one line per mark + the re-run
/// suggestion). Testable render: the bin prints this verbatim.
#[must_use]
pub fn render_cfg_audit(marks: &[CfgUnverified], verify_args: Option<&str>) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    if marks.is_empty() {
        return out;
    }
    let _ = writeln!(
        out,
        "verify: cfg audit — {} kept edit(s) behind cfg gate(s) this baseline did NOT compile:",
        marks.len()
    );
    for m in marks {
        let mut reasons: Vec<String> = Vec::new();
        if let Some(par) = &m.mod_decl {
            reasons.push(format!(
                "the file's `mod` declaration in `{par}` is cfg-gated and this baseline did not compile the file",
                par = par.display()
            ));
        }
        if let Some(b) = &m.binding {
            reasons.push(format!(
                "binding `{b}` is assigned/mutated inside a gate this baseline did not compile"
            ));
        }
        if !m.not_enabled.is_empty() {
            reasons.push(format!(
                "#[cfg(feature = …)] not enabled: {}",
                m.not_enabled.join(", ")
            ));
        }
        for u in &m.undecidable {
            reasons.push(format!("gate not settleable: cfg({u})"));
        }
        let _ = writeln!(
            out,
            "  {}:{} [{}] — {}",
            m.path.display(),
            m.line,
            m.rule_id,
            reasons.join("; ")
        );
    }
    let missing: Vec<String> = {
        let mut all: Vec<String> = marks.iter().flat_map(|m| m.not_enabled.clone()).collect();
        all.sort();
        all.dedup();
        all
    };
    if missing.is_empty() {
        let _ = writeln!(
            out,
            "  (no --features re-run covers these — verify the listed gates manually)"
        );
    } else {
        let features = missing.join(",");
        let suggested = match verify_args {
            Some(a) if !a.trim().is_empty() => format!("{a} --features {features}"),
            _ => format!("--features {features}"),
        };
        let _ = writeln!(
            out,
            "  re-run for full coverage: cargo refine fix --write --verify --verify-args \"{suggested}\""
        );
    }
    out
}

// ── the required-features audit (P43, the bench_694 class) ────────────────
//
// `cargo check --all-targets` is NOT the whole surface: a [[test]] /
// [[bench]] / [[example]] / [[bin]] / [lib] row carrying `required-features`
// is SKIPPED SILENTLY at any invocation whose feature posture does not enable
// them — the target compiles to NOTHING, and a kept edit in such a file reads
// "verified" without ever having been compiled. The recorded casualty is
// katgpt-kv's `bench_694_mi_quant_fidelity_probe.rs` behind
// `required-features = ["mi_probe"]` (katgpt-rs recovery 2026-10-04,
// `877d477cc`): the hex→float rewrite shipped broken because the gate ran at
// the default posture. The inline-cfg audit above cannot see this class — the
// gate is MANIFEST-level, not a `#[cfg]` attribute in the file (and the P42
// incident's cfg(test) sites are the OTHER direction: `--all-targets` DOES
// compile unit-test harnesses, so `#[cfg(test)]` code is verified — the
// audit's CfgAtom::Test evaluates True deliberately).
//
// This audit resolves each edited file's COVERING cargo targets (explicit
// rows matched by `path`, then the auto-discovery conventions) and marks
// kept edits when EVERY covering row's required-features are unsatisfied at
// the invocation's feature set — or when NO target covers the file at all
// (auto-discovery off for that class, or the file outside every target
// directory): the never-compiled-at-any-posture orphan. REPORT-ONLY, the
// same disclosure discipline as the cfg audit.
//
// Divergences (documented, conservative direction — a mark never claims a
// compile that did not happen, an unmarked file was compiled by at least one
// satisfied covering row):
// - required-features naming an OPTIONAL DEP (`dep:x` / bare non-feature)
//   never satisfy → the file stays marked even under --all-features; the
//   suggestion then over-shoots (honest — the row genuinely is not compiled
//   by any feature-only posture);
// - a [lib] / [[bin]] row with an explicit `path` pointing OUTSIDE src/ is
//   matched only by that exact path; src/ module-tree files always count as
//   lib-covered (they ride --lib, which has no required-features gate in
//   practice — a lib row WITH unsatisfied required-features marks the whole
//   tree, correctly);
// - glob-free: `path` match is exact, `./` prefixes normalized on both sides.
//
// The target-row parser + covering resolver live in the shared ungated
// `crate::manifest_gate` (re-exported at the top of this module) — one
// parser, so this audit and the oracle's gap-arming census cannot disagree;
// this module keeps only the P43 audit over them.

/// One required-features/orphan mark, per kept edit.
#[derive(Debug, Clone)]
pub struct ReqFeatUnverified {
    pub path: PathBuf,
    pub line: usize,
    pub rule_id: String,
    /// Union of the unsatisfied covering rows' required-features (the
    /// suggested re-run set). Empty only for orphans.
    pub missing: Vec<String>,
    /// `true` when NO cargo target covers the file at all.
    pub orphan: bool,
}

/// Audit a batch of file edits against the manifest-level target gates the
/// verify posture compiled with. Pure manifest+path pass — no cargo, no file
/// I/O beyond what the caller already read (manifest text + package root are
/// passed in; see [`cfg_unverified_edits`] for the inline-cfg twin).
#[must_use]
pub fn required_features_unverified_edits(
    files: &[FileEditSet],
    set: &FeatureSet,
    manifest_text: &str,
    pkg_root: &Path,
) -> Vec<ReqFeatUnverified> {
    let (rows, auto) = manifest_targets(manifest_text);
    let mut marks: Vec<ReqFeatUnverified> = Vec::new();
    for f in files {
        let Ok(rel) = f.path.strip_prefix(pkg_root) else {
            continue; // not under this package: the caller grouped wrong
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let covering = covering_targets(&rel, &rows, auto);
        let orphan = covering.is_empty();
        let mut all_unsatisfied = !covering.is_empty();
        let mut missing: Vec<String> = Vec::new();
        for row in &covering {
            let row_missing: Vec<String> = row
                .required_features
                .iter()
                .filter(|feat| !set.contains(feat))
                .cloned()
                .collect();
            if row_missing.is_empty() {
                all_unsatisfied = false;
                break;
            }
            for m in row_missing {
                if !missing.contains(&m) {
                    missing.push(m);
                }
            }
        }
        if !all_unsatisfied && !orphan {
            continue;
        }
        missing.sort();
        for e in &f.edits {
            marks.push(ReqFeatUnverified {
                path: f.path.clone(),
                line: e.final_line,
                rule_id: e.rule_id.clone(),
                missing: missing.clone(),
                orphan,
            });
        }
    }
    marks
}

/// The P104 disclosure: the verify loop ended NON-clean (rounds
/// exhausted with compile errors still outstanding), so the edits
/// tallied as kept were never proven to compile — the same "verified"
/// honesty law as the cfg and required-features audits, verdict-based
/// rather than posture-based. Report-only tail in the audit shape; the
/// fix lane stamps the same edits `verified = false` and the recorder
/// never certifies them.
#[must_use]
pub fn render_unverified_kept_tail(files: &[(std::path::PathBuf, usize)]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    if files.is_empty() {
        return out;
    }
    let total: usize = files.iter().map(|(_, n)| *n).sum();
    let _ = writeln!(
        out,
        "verify: UNVERIFIED-KEPT audit — {total} kept edit(s) under a FAILED final \
         check (the revert loop exhausted with compile errors outstanding); \
         these carry verified=false:"
    );
    for (path, n) in files {
        let _ = writeln!(out, "  {} — {n} kept edit(s)", path.display());
    }
    let _ = writeln!(
        out,
        "  re-run: cargo refine fix --write --verify <the same paths> to certify \
         or revert them"
    );
    out
}

/// Render the required-features audit tail (one line per mark + the re-run
/// suggestion). Testable render: the bin prints this verbatim.
#[must_use]
pub fn render_required_features_audit(
    marks: &[ReqFeatUnverified],
    verify_args: Option<&str>,
) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    if marks.is_empty() {
        return out;
    }
    let _ = writeln!(
        out,
        "verify: required-features audit — {} kept edit(s) in target(s) this baseline did NOT compile:",
        marks.len()
    );
    for m in marks {
        let reason = if m.orphan {
            "NO cargo target compiles this file (auto-discovery off or outside every target directory)".to_string()
        } else {
            format!(
                "every covering target's required-features unsatisfied: {}",
                m.missing.join(", ")
            )
        };
        let _ = writeln!(
            out,
            "  {}:{} [{}] — {}",
            m.path.display(),
            m.line,
            m.rule_id,
            reason
        );
    }
    let missing: Vec<String> = {
        let mut all: Vec<String> = marks.iter().flat_map(|m| m.missing.clone()).collect();
        all.sort();
        all.dedup();
        all
    };
    if missing.is_empty() {
        let _ = writeln!(
            out,
            "  (no --features re-run covers these — wire the file into a [[target]] row or re-enable auto-discovery, then verify manually)"
        );
    } else {
        let features = missing.join(",");
        let suggested = match verify_args {
            Some(a) if !a.trim().is_empty() => format!("{a} --features {features}"),
            _ => format!("--features {features}"),
        };
        let _ = writeln!(
            out,
            "  re-run for full coverage: cargo refine fix --write --verify --verify-args \"{suggested}\""
        );
    }
    out
}

// ── rustc JSON parsing ────────────────────────────────────────────────────

#[derive(Deserialize)]
struct CargoMessage {
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    message: Option<Diagnostic>,
}

#[derive(Deserialize)]
struct Diagnostic {
    #[serde(default)]
    level: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    code: Option<DiagCode>,
    #[serde(default)]
    spans: Vec<DiagSpan>,
    #[serde(default)]
    children: Vec<Diagnostic>,
}

#[derive(Deserialize)]
struct DiagCode {
    code: String,
}

#[derive(Deserialize)]
struct DiagSpan {
    file_name: String,
    line_start: usize,
    line_end: usize,
    /// cargo's JSON spells the span flag `is_primary` (regression fixture:
    /// `parse_clippy_findings_reads_the_real_is_primary_spelling` — the
    /// synthetic-`primary` spelling this field silently defaulted on made
    /// every real-clippy finding empty and every kept clippy edit read
    /// Certified, found live 2026-12-06 by the Issue-268 T5 pin grader).
    #[serde(default, rename = "is_primary")]
    primary: bool,
}

/// One error location: a file plus the inclusive line ranges its error
/// spans cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorLocation {
    pub file: PathBuf,
    pub ranges: Vec<(usize, usize)>,
}

/// Parse cargo's JSON-lines stdout into per-file error line ranges.
///
/// - `reason == "compiler-message"` with `level` starting `error` → the
///   diagnostic's own spans AND its children's spans (notes often point
///   at the binding site — attribution signal, conservatively included).
/// - Warnings are ignored (they do not fail the build; verification
///   proves compilation, not warning-freedom).
/// - Non-JSON lines are skipped.
#[must_use]
pub fn parse_error_locations(json_stdout: &str) -> Vec<ErrorLocation> {
    let mut map: HashMap<PathBuf, Vec<(usize, usize)>> = HashMap::new();
    for line in json_stdout.lines() {
        let Ok(msg) = serde_json::from_str::<CargoMessage>(line.trim()) else {
            continue;
        };
        if msg.reason.as_deref() != Some("compiler-message") {
            continue;
        }
        let Some(diag) = msg.message else { continue };
        if !diag.level.starts_with("error") {
            continue;
        }
        collect_diag_spans(&diag, &mut map);
    }
    let mut out: Vec<ErrorLocation> = map
        .into_iter()
        .map(|(file, ranges)| ErrorLocation { file, ranges })
        .collect();
    out.sort_by(|a, b| a.file.cmp(&b.file));
    out
}

fn collect_diag_spans(diag: &Diagnostic, map: &mut HashMap<PathBuf, Vec<(usize, usize)>>) {
    for s in &diag.spans {
        let entry = map.entry(PathBuf::from(&s.file_name)).or_default();
        let r = (s.line_start, s.line_end.max(s.line_start));
        if !entry.contains(&r) {
            entry.push(r);
        }
    }
    for child in &diag.children {
        collect_diag_spans(child, map);
    }
}

/// Merge a check round's JSON into the running `(abs path → ranges)` map,
/// resolving rustc's workspace-relative `file_name`s against the package's
/// workspace root (rustc runs with cwd = workspace root, so relative
/// names are workspace-relative).
fn merge_error_locations(
    json: &str,
    ws_root: Option<&Path>,
    pkg: &Path,
    out: &mut HashMap<PathBuf, Vec<(usize, usize)>>,
) {
    let ws = ws_root.map_or_else(|| pkg.to_path_buf(), Path::to_path_buf);
    for loc in parse_error_locations(json) {
        let resolved = resolve_reported_path(&loc.file, &ws, pkg);
        let entry = out.entry(resolved).or_default();
        for r in loc.ranges {
            if !entry.contains(&r) {
                entry.push(r);
            }
        }
    }
}

// `resolve_reported_path` moved to `compile_oracle` (re-exported above)
// — Plan 019 T0.3. The doc on it there describes the resolution order.

// ── 037-T2: the lint-resolution oracle helpers ────────────────────────────

/// One clippy finding: the lint code (e.g. `clippy::uninlined_format_args`)
/// plus the file + inclusive line range of its PRIMARY span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClippyFinding {
    pub code: String,
    pub file: PathBuf,
    pub line_start: usize,
    pub line_end: usize,
}

/// Parse `cargo clippy --message-format=json` stdout into findings:
/// warning-level `clippy::*` diagnostics, PRIMARY spans only (notes/children
/// point at binding sites elsewhere — not resolution signal). This is the
/// 037-T2 resolution oracle's read side: a kept edit's named lint resolved
/// iff no finding of that lint covers the edit's final line.
#[must_use]
pub fn parse_clippy_findings(json_stdout: &str) -> Vec<ClippyFinding> {
    let mut out = Vec::new();
    for line in json_stdout.lines() {
        let Ok(msg) = serde_json::from_str::<CargoMessage>(line.trim()) else {
            continue;
        };
        if msg.reason.as_deref() != Some("compiler-message") {
            continue;
        }
        let Some(diag) = msg.message else { continue };
        if diag.level != "warning" {
            continue;
        }
        let Some(code) = diag.code.as_ref().map(|c| c.code.clone()) else {
            continue;
        };
        if !code.starts_with("clippy::") {
            continue;
        }
        for s in &diag.spans {
            if !s.primary {
                continue;
            }
            out.push(ClippyFinding {
                code: code.clone(),
                file: PathBuf::from(&s.file_name),
                line_start: s.line_start,
                line_end: s.line_end.max(s.line_start),
            });
        }
    }
    out.shrink_to_fit();
    out
}

/// The 037-T2 verdict matrix for a kept edit (the compile gate kept it —
/// the code compiles):
///
/// - `Some(true)` — the clippy oracle confirms the named lint resolved at
///   the edit site → `(success, verified) = (true, true)` → **Certified**
///   (the only promotion path, Issue 021).
/// - `Some(false)` — oracle ran + the lint PERSISTS at the edit site →
///   `(false, true)` → a **verified failure** (the honest persist signal;
///   three consecutive verified failures withdraw the trajectory).
/// - `None` — no oracle verdict available (oracle not built, cargo
///   unrunnable, or a non-clippy rule the oracle cannot judge) →
///   `(true, false)` → **Heuristic outcome-success** (the rustc-only
///   pass — exactly 037-T2's split).
#[must_use]
pub fn kept_edit_verdict(oracle_resolved: Option<bool>) -> (bool, bool) {
    match oracle_resolved {
        Some(true) => (true, true),
        Some(false) => (false, true),
        None => (true, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── the combo-family registry (the 2026-12-23 intake lane) ──

    fn combo_pkg_scaffold(id: &str, registry: Option<&str>) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("fv_combo_{id}_{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".verify")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\n[package]\nname = \"combo_probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        if let Some(text) = registry {
            std::fs::write(dir.join(".verify/combo_registry.json"), text).unwrap();
        }
        dir
    }

    #[test]
    fn combo_registry_missing_file_reads_empty() {
        let dir = combo_pkg_scaffold("missing", None);
        assert!(combo_compatible_features(&dir).unwrap().is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn combo_registry_row_gives_the_compatible_set() {
        let dir = combo_pkg_scaffold("row", None);
        // the registry is keyed by the package DIRECTORY name (custody: the
        // file lives in the package's own workspace and moves with it)
        let key = dir.file_name().unwrap().to_string_lossy().into_owned();
        let reg = format!(
            r#"{{"packages":{{"{key}":{{"compatible_features":["migrate_fast_window"],"reason":"plan-517 pin: x recovery_fast_window"}}}}}}"#
        );
        std::fs::write(dir.join(".verify/combo_registry.json"), reg).unwrap();
        let (set, reason) = combo_compatible_features(&dir)
            .unwrap()
            .expect("registered");
        assert_eq!(set, vec!["migrate_fast_window".to_string()]);
        assert!(reason.contains("plan-517"), "{reason}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn combo_registry_empty_set_and_malformed_refuse() {
        let dir = combo_pkg_scaffold("emptyset", None);
        {
            let key = dir.file_name().unwrap().to_string_lossy().into_owned();
            let reg = format!(
                r#"{{"packages":{{"{key}":{{"compatible_features":[],"reason":"n/a"}}}}}}"#
            );
            std::fs::write(dir.join(".verify/combo_registry.json"), reg).unwrap();
        }
        // an empty compatible set loads as a REGISTERED-BUT-UNUSABLE row —
        // the posture consumers filter it out (run_check never verifies at
        // `--features ""`); the loader's contract is presence, not usability
        let (set, _reason) = combo_compatible_features(&dir)
            .unwrap()
            .expect("row present");
        assert_eq!(set, Vec::<String>::new());
        std::fs::remove_dir_all(&dir).unwrap();
        let dir = combo_pkg_scaffold("malformed", Some("{not json"));
        let err = combo_compatible_features(&dir).unwrap_err();
        assert!(err.contains("combo_registry.json"), "{err}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn combo_pin_signature_detector() {
        // a compile_error! mutual-exclusion diagnostic — the plan-517 class
        let pinned = r#"{"reason":"compiler-message","message":{"level":"error","message":"migrate_fast_window and recovery_fast_window are mutually exclusive","spans":[],"children":[],"code":{"code":"E0080"}}}"#;
        let sig = combo_pin_signature(pinned).expect("the pin signature fires");
        assert!(sig.contains("mutually exclusive"), "{sig}");
        // an ordinary compile error carries no signature
        let ordinary = r#"{"reason":"compiler-message","message":{"level":"error","message":"expected `u8`, found `u32`","spans":[],"children":[]}}"#;
        assert!(combo_pin_signature(ordinary).is_none());
        // non-error messages never fire
        let warn = r#"{"reason":"compiler-message","message":{"level":"warning","message":"mutually exclusive words in a warning","spans":[],"children":[]}}"#;
        assert!(combo_pin_signature(warn).is_none());
    }

    fn edit(rule: &str, line: usize, replacement: &str, restore: &str) -> EditAtLine {
        EditAtLine {
            rule_id: rule.to_string(),
            final_line: line,
            replacement: replacement.to_string(),
            restore: restore.to_string(),
            rejected: Vec::new(),
        }
    }

    #[test]
    fn parse_extracts_error_spans_and_ignores_warnings() {
        let json = concat!(
            "{\"reason\":\"compiler-artifact\",\"profile\":{\"test\":false}}\n",
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"spans\":[{\"file_name\":\"src/lib.rs\",\"line_start\":9,\"line_end\":9}],\"children\":[]}}\n",
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"spans\":[{\"file_name\":\"src/lib.rs\",\"line_start\":3,\"line_end\":3}],\"children\":[{\"level\":\"note\",\"spans\":[{\"file_name\":\"src/other.rs\",\"line_start\":10,\"line_end\":12}],\"children\":[]}]}}\n",
            "{\"reason\":\"build-finished\",\"success\":false}\n",
            "not json at all\n",
        );
        let locs = parse_error_locations(json);
        assert_eq!(locs.len(), 2, "{locs:?}");
        let lib = locs
            .iter()
            .find(|l| l.file == Path::new("src/lib.rs"))
            .unwrap();
        assert_eq!(lib.ranges, vec![(3, 3)]);
        let other = locs
            .iter()
            .find(|l| l.file == Path::new("src/other.rs"))
            .unwrap();
        assert_eq!(other.ranges, vec![(10, 12)]);
    }

    #[test]
    fn manifest_dep_scan_finds_and_misses() {
        let with = "[dependencies]\nrustc-hash = \"2\"\nserde = \"1\"\n";
        assert!(manifest_has_dep(with, "rustc-hash"));
        assert!(!manifest_has_dep(with, "rustc_hash_renamed"));
        assert!(!manifest_has_dep(with, "serde_json"));
        let without = "[dependencies]\nserde = \"1\"\n";
        assert!(!manifest_has_dep(without, "rustc-hash"));
        // workspace-dependency inheritance form
        let inherited = "[dependencies]\nrustc-hash = { workspace = true }\n";
        assert!(manifest_has_dep(inherited, "rustc-hash"));
    }

    #[test]
    fn manifest_feature_count_shapes() {
        // Issue 031 H3: the warning's signal — non-default feature count.
        // katgpt-pruners shape: `default = []` + many opt-ins.
        let gated = "[features]\ndefault = []\npartial_scoring = []\nmonopoly = []\n";
        assert_eq!(manifest_nondefault_feature_count(gated), 2);
        // Default-on features don't count (they ARE the baseline).
        let defaulted = "[features]\ndefault = [\"a\"]\na = []\nb = []\n";
        assert_eq!(manifest_nondefault_feature_count(defaulted), 1);
        // No features table → 0 (silent).
        let none = "[dependencies]\nserde = \"1\"\n";
        assert_eq!(manifest_nondefault_feature_count(none), 0);
        // Multi-line default list (quoted members).
        let multiline =
            "[features]\ndefault = [\n    \"a\",\n    \"b\",\n]\na = []\nb = []\nc = []\n";
        assert_eq!(manifest_nondefault_feature_count(multiline), 1);
    }

    // `workspace_detection` / `owning_package_root_*` tests moved with the
    // functions to `compile_oracle` (Plan 019 T0.3) — the re-exports above
    // are the same functions, so the pins live beside the bodies.

    #[test]
    fn revert_single_edit_validates_and_splices() {
        let f = FileEditSet {
            path: PathBuf::from("x.rs"),
            original: "let mut v = Vec::new();\nlet x = 1;\n".to_string(),
            fixed: "let mut v = Vec::with_capacity(N);\nlet x = 1;\n".to_string(),
            edits: vec![edit(
                "vec-with-capacity",
                1,
                "Vec::with_capacity(N)",
                "Vec::new()",
            )],
        };
        let mut current = f.fixed.clone();
        let mut applied = vec![true];
        assert!(revert_single_edit(&mut current, &mut applied, &f, 0));
        assert!(!applied[0]);
        assert_eq!(current, f.original);
    }

    #[test]
    fn revert_single_edit_rejects_drifted_text() {
        let f = FileEditSet {
            path: PathBuf::from("x.rs"),
            original: "a\n".to_string(),
            fixed: "b\n".to_string(),
            edits: vec![edit("r", 1, "EXPECT_THIS", "a")],
        };
        let mut current = f.fixed.clone();
        let mut applied = vec![true];
        assert!(!revert_single_edit(&mut current, &mut applied, &f, 0));
        assert!(applied[0]);
        assert_eq!(current, f.fixed);
    }

    #[test]
    fn revert_two_edits_on_one_line_by_replacement() {
        // Two field-shorthand edits sharing line 1 — disambiguated by
        // replacement text.
        let f = FileEditSet {
            path: PathBuf::from("x.rs"),
            original: "Foo { x: x, y: y }\n".to_string(),
            fixed: "Foo { x, y }\n".to_string(),
            edits: vec![
                edit("redundant_field_names", 1, "x", "x: x"),
                edit("redundant_field_names", 1, "y", "y: y"),
            ],
        };
        let mut current = f.fixed.clone();
        let mut applied = vec![true, true];
        assert!(revert_single_edit(&mut current, &mut applied, &f, 0));
        assert_eq!(current, "Foo { x: x, y }\n");
        assert!(revert_single_edit(&mut current, &mut applied, &f, 1));
        assert_eq!(current, f.original);
    }

    #[test]
    fn find_replacement_handles_line_bounds() {
        let text = "ab\nVec::with_capacity(n)\ncd\n";
        let r = "Vec::with_capacity(n)";
        assert_eq!(find_replacement_on_line(text, 2, r), Some(3));
        assert_eq!(find_replacement_on_line(text, 1, r), None);
        assert_eq!(find_replacement_on_line(text, 9, r), None);
        assert_eq!(find_replacement_on_line(text, 0, r), None);
        // Multi-line replacement matched by its first line.
        let ml = "use a::b;\nuse c::d;";
        assert_eq!(find_replacement_on_line(ml, 1, ml), Some(0));
    }

    #[test]
    fn line_in_ranges_is_inclusive() {
        let ranges = vec![(3, 5), (10, 10)];
        assert!(line_in_ranges(3, &ranges));
        assert!(line_in_ranges(4, &ranges));
        assert!(line_in_ranges(5, &ranges));
        assert!(!line_in_ranges(6, &ranges));
        assert!(line_in_ranges(10, &ranges));
        assert!(!line_in_ranges(9, &ranges));
    }

    /// The e2e acceptance fixture (Issue 015 acceptance item 3): a real
    /// temp cargo crate where the verifier must span-revert the two
    /// intentionally-bad edits (u8 capacity path — the G5 E0308 class;
    /// fn-path coercion — the G5 E0631 class) while keeping the good
    /// edits. Runs real cargo → `#[ignore]`d (run explicitly:
    /// `cargo test --features fix_verify --lib -- --ignored fix_verify_e2e -- --nocapture`).
    #[test]
    #[ignore = "spawns cargo (seconds); run explicitly for the Issue 015 acceptance proof"]
    #[allow(clippy::too_many_lines)] // linear fixture script: setup → apply → verify → assert
    fn fix_verify_e2e_bad_edits_reverted_good_survive() {
        let tmp = std::env::temp_dir().join(format!("fv_e2e_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            tmp.join("Cargo.toml"),
            "[package]\nname = \"fv_fixture\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();

        // Original: one good vec site (usize param), one bad vec site
        // (u8 const), one bad closure site (fn-path coercion loss).
        let original = concat!(
            "const BOARD_SIZE: u8 = 8;\n",
            "\n",
            "fn is_true(b: &bool) -> bool {\n",
            "    *b\n",
            "}\n",
            "\n",
            "pub fn good_vec(n: usize) -> Vec<u32> {\n",
            "    let mut v = Vec::new();\n",
            "    for i in 0..n {\n",
            "        v.push(i as u32);\n",
            "    }\n",
            "    v\n",
            "}\n",
            "\n",
            "pub fn bad_vec() -> Vec<u8> {\n",
            "    let mut v = Vec::new();\n",
            "    for i in 0..BOARD_SIZE {\n",
            "        v.push(i);\n",
            "    }\n",
            "    v\n",
            "}\n",
            "\n",
            "pub fn ok_closure(items: &[bool]) -> usize {\n",
            "    items.iter().filter(|b| is_true(*b)).count()\n",
            "}\n",
            "\n",
            "#[cfg(test)]\n", // only --all-targets or --tests can catch this bad edit
            "pub fn bad_closure(items: &[bool]) -> usize {\n",
            "    items.iter().filter(|b| **b).count()\n",
            "}\n",
        );
        std::fs::write(src_dir.join("lib.rs"), original).unwrap();

        // Simulated fix: good vec edit (usize param — compiles), bad vec
        // edit (u8 const — E0308), bad closure edit (filter(is_true) where
        // the closure received &&bool — E0631, the fn-path coercion loss).
        let fixed = original
            .replace(
                "pub fn good_vec(n: usize) -> Vec<u32> {\n    let mut v = Vec::new();",
                "pub fn good_vec(n: usize) -> Vec<u32> {\n    let mut v = Vec::with_capacity(n);",
            )
            .replace(
                "pub fn bad_vec() -> Vec<u8> {\n    let mut v = Vec::new();",
                "pub fn bad_vec() -> Vec<u8> {\n    let mut v = Vec::with_capacity(BOARD_SIZE);",
            )
            .replace(
                "pub fn bad_closure(items: &[bool]) -> usize {\n    items.iter().filter(|b| **b).count()",
                "pub fn bad_closure(items: &[bool]) -> usize {\n    items.iter().filter(is_true).count()",
            );

        let line_of = |text: &str, needle: &str| -> usize {
            text.lines()
                .position(|l| l.contains(needle))
                .map(|i| i + 1)
                .expect(needle)
        };
        let edits = vec![
            EditAtLine {
                rule_id: "vec-with-capacity".to_string(),
                final_line: line_of(&fixed, "Vec::with_capacity(n);"),
                replacement: "Vec::with_capacity(n)".to_string(),
                restore: "Vec::new()".to_string(),
                rejected: Vec::new(),
            },
            EditAtLine {
                rule_id: "vec-with-capacity".to_string(),
                final_line: line_of(&fixed, "Vec::with_capacity(BOARD_SIZE);"),
                replacement: "Vec::with_capacity(BOARD_SIZE)".to_string(),
                restore: "Vec::new()".to_string(),
                rejected: Vec::new(),
            },
            EditAtLine {
                rule_id: "redundant_closure".to_string(),
                final_line: line_of(&fixed, "filter(is_true)"),
                replacement: "is_true".to_string(),
                restore: "|b| **b".to_string(),
                rejected: Vec::new(),
            },
        ];

        let set = FileEditSet {
            path: src_dir.join("lib.rs"),
            original: original.to_string(),
            fixed,
            edits,
        };
        let report = FixVerifier::new().verify(&[set]);
        assert!(report.ran, "verifier ran");
        assert!(
            report.baseline_clean,
            "baseline must pass: {:?}",
            report.error
        );
        assert_eq!(
            report.kept_edits, 1,
            "only the good vec edit survives: {report:?}"
        );
        assert_eq!(report.kept_files, 1);
        let reverted_rules: Vec<&str> =
            report.reverted.iter().map(|r| r.rule_id.as_str()).collect();
        assert_eq!(reverted_rules.len(), 2, "{report:?}");
        assert!(reverted_rules.contains(&"vec-with-capacity"));
        assert!(reverted_rules.contains(&"redundant_closure"));
        // Disk state: the bad edits are gone, the good edit remains.
        let on_disk = std::fs::read_to_string(src_dir.join("lib.rs")).unwrap();
        assert!(on_disk.contains("Vec::with_capacity(n)"), "good edit kept");
        assert!(
            !on_disk.contains("Vec::with_capacity(BOARD_SIZE)"),
            "bad u8 edit reverted"
        );
        assert!(on_disk.contains("|b| **b"), "bad closure edit reverted");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Issue 841 kill-path e2e: a check that exits non-zero with JSON
    /// artifact lines but NO error diagnostics must REFUSE — restore
    /// everything, keep nothing — never read as a clean pass. Before the
    /// fix, the killed re-check fell into `merge_error_locations` with an
    /// empty parse, `error_lines` stayed empty, the loop broke, and every
    /// still-applied edit was tallied as verified. Driven by a fake cargo
    /// (first invocation = the baseline: exit 0; every later one: one
    /// artifact JSON line + exit 1 — exactly the mid-check-death shape), so
    /// this runs in the normal suite: no compilation, milliseconds.
    #[test]
    #[cfg(unix)]
    fn fix_verify_kill_path_check_refuses_and_restores() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = std::env::temp_dir().join(format!("fv_kill_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            tmp.join("Cargo.toml"),
            "[package]\nname = \"fv_kill_fixture\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();

        let original = "pub fn existing() -> usize {\n    1\n}\n";
        std::fs::write(src_dir.join("lib.rs"), original).unwrap();

        // Fake cargo: the FIRST invocation (the baseline) exits 0 WITH an
        // artifact JSON line (plan 329 P2: a zero-JSON success now
        // refuses — real cargo never exits 0 with empty stdout under
        // `--message-format=json`); every later one (the post-edit
        // re-check) emits an artifact JSON line and exits 1 with no error
        // diagnostics — the killed-after-flushing-artifacts shape
        // `is_json_line` lets past the Err arm.
        let marker = tmp.join("baseline_done");
        let script = tmp.join("fake_cargo.sh");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 if [ -f \"{}\" ]; then\n\
                  echo '{{\"reason\":\"compiler-artifact\",\"package_id\":\"fv_kill\"}}'\n\
                  exit 1\n\
                 fi\n\
                 touch \"{}\"\n\
                 echo '{{\"reason\":\"compiler-artifact\",\"package_id\":\"fv_kill\"}}'\n\
                 exit 0\n",
                marker.display(),
                marker.display(),
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let fixed = original.replace("    1\n", "    2\n");
        let set = FileEditSet {
            path: src_dir.join("lib.rs"),
            original: original.to_string(),
            fixed,
            edits: vec![edit("some-rule", 2, "2", "1")],
        };
        let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[set]);

        assert!(report.ran);
        assert!(
            report.baseline_clean,
            "baseline must pass so the loop path is exercised: {report:?}"
        );
        assert!(
            report.n_checks >= 2,
            "the post-edit re-check must have run: {report:?}"
        );
        let err = report
            .error
            .as_deref()
            .expect("an incomplete check must refuse, not keep");
        assert!(
            err.contains("did not complete"),
            "the error names the incomplete check: {err}"
        );
        assert_eq!(
            report.kept_edits, 0,
            "nothing kept on an incomplete check: {report:?}"
        );
        assert_eq!(report.kept_files, 0);
        assert!(
            report.reverted.is_empty(),
            "a refusal restores whole, it does not attribute: {report:?}"
        );
        // Disk: the file is back to its original bytes — nothing unverified
        // left behind.
        let on_disk = std::fs::read_to_string(src_dir.join("lib.rs")).unwrap();
        assert_eq!(on_disk, original, "tree restored");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// P104 kill-path sibling: the loop-EXHAUSTION shape — errors persist
    /// in a TOUCHED file but never attribute to an applied edit (the
    /// ripple-misattribution class: the real culprit is another file's
    /// edit), so every round whole-file reverts the same file (a no-op
    /// after the first) and the rounds run out with the OTHER file's edit
    /// still applied. Before the fix those kept edits read "verified"
    /// although no clean check ever covered them; now `ended_clean` is
    /// false and the fix lane discloses them unverified. Fake cargo:
    /// baseline exit 0 WITH artifact JSON (plan 329 P2: a zero-JSON
    /// success now refuses); every later check one error diagnostic at
    /// lib.rs line 5 (no edit lives there) + exit 1 — a real Errors
    /// verdict, not the Incomplete shape the kill-path test drives.
    #[test]
    #[cfg(unix)]
    fn fix_verify_loop_exhaustion_keeps_unverified() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = std::env::temp_dir().join(format!("fv_exhaust_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            tmp.join("Cargo.toml"),
            "[package]\nname = \"fv_exhaust_fixture\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();

        let lib_original = "pub fn existing() -> usize {\n    1\n}\n\npub fn tail() {}\n";
        std::fs::write(src_dir.join("lib.rs"), lib_original).unwrap();
        let other_original = "pub fn other() -> usize {\n    7\n}\n";
        std::fs::write(src_dir.join("other.rs"), other_original).unwrap();

        let marker = tmp.join("baseline_done");
        let script = tmp.join("fake_cargo.sh");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 if [ -f \"{}\" ]; then\n\
                  echo '{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"error\",\"message\":\"boom\",\"spans\":[{{\"file_name\":\"src/lib.rs\",\"line_start\":5,\"line_end\":5}}]}}}}'\n\
                  exit 1\n\
                 fi\n\
                 touch \"{}\"\n\
                 echo '{{\"reason\":\"compiler-artifact\",\"package_id\":\"fv_exhaust\"}}'\n\
                 exit 0\n",
                marker.display(),
                marker.display(),
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let lib_fixed = lib_original.replace("    1\n", "    2\n");
        let other_fixed = other_original.replace("    7\n", "    8\n");
        let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[
            FileEditSet {
                path: src_dir.join("lib.rs"),
                original: lib_original.to_string(),
                fixed: lib_fixed,
                edits: vec![edit("lib-rule", 2, "2", "1")],
            },
            FileEditSet {
                path: src_dir.join("other.rs"),
                original: other_original.to_string(),
                fixed: other_fixed.clone(),
                edits: vec![edit("other-rule", 2, "8", "7")],
            },
        ]);

        assert!(report.ran);
        assert!(report.baseline_clean, "{report:?}");
        assert!(
            !report.ended_clean,
            "rounds exhausted with errors outstanding: {report:?}"
        );
        assert_eq!(
            report.kept_edits, 1,
            "other.rs's edit survives every round: {report:?}"
        );
        assert_eq!(report.kept_files, 1);
        assert!(
            report.reverted.iter().all(|r| r.whole_file),
            "lib.rs whole-file reverts, one per round: {report:?}"
        );
        // Disk: lib.rs restored, other.rs still fixed — the unverified
        // kept state the disclosure names.
        let on_disk = std::fs::read_to_string(src_dir.join("lib.rs")).unwrap();
        assert_eq!(on_disk, lib_original, "lib.rs restored");
        let on_disk = std::fs::read_to_string(src_dir.join("other.rs")).unwrap();
        assert_eq!(on_disk, other_fixed, "other.rs kept");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn unverified_kept_tail_renders_the_audit_shape() {
        let out = render_unverified_kept_tail(&[
            (PathBuf::from("src/a.rs"), 2),
            (PathBuf::from("src/b.rs"), 1),
        ]);
        assert!(
            out.contains("UNVERIFIED-KEPT audit — 3 kept edit(s)"),
            "{out}"
        );
        assert!(out.contains("src/a.rs — 2 kept edit(s)"), "{out}");
        assert!(out.contains("verified=false"), "{out}");
        assert!(out.contains("re-run:"), "{out}");
        assert_eq!(render_unverified_kept_tail(&[]), "");
    }

    /// The workspace-belief e2e (the container-tick-test incident, 09-04):
    /// a nested crate WITHOUT a [workspace] table under a parent workspace
    /// that does not list it. The baseline `cargo check` must fail-closed
    /// (nothing written, no edits applied) and the error must carry the
    /// enriched diagnosis — cargo's signature line + the root cause + the
    /// self-rooting remedy — not just the one-line stderr the incident
    /// left us with. Runs real cargo → `#[ignore]`d like the acceptance
    /// fixture above.
    #[test]
    #[ignore = "spawns cargo (seconds); run explicitly for the workspace-belief proof"]
    fn fix_verify_e2e_workspace_belief_refusal_names_the_remedy() {
        let tmp = std::env::temp_dir().join(format!("fv_e2e_wsb_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);

        // Parent workspace (empty members is legal) + a nested standalone
        // crate WITHOUT [workspace] — cargo walks up from the nested cwd,
        // adopts the parent workspace, and refuses.
        let nested = tmp.join("cloudflare").join("tick");
        std::fs::create_dir_all(nested.join("src")).unwrap();
        std::fs::write(tmp.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        std::fs::write(
            nested.join("Cargo.toml"),
            "[package]\nname = \"tick\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        let original = "pub fn f(n: usize) -> Vec<u32> {\n    let mut v = Vec::new();\n    v\n}\n";
        std::fs::write(nested.join("src").join("lib.rs"), original).unwrap();

        let fixed = original.replace("Vec::new();", "Vec::with_capacity(n);");
        let set = FileEditSet {
            path: nested.join("src").join("lib.rs"),
            original: original.to_string(),
            fixed,
            edits: vec![EditAtLine {
                rule_id: "vec-with-capacity".to_string(),
                final_line: 2,
                replacement: "Vec::with_capacity(n)".to_string(),
                restore: "Vec::new()".to_string(),
                rejected: Vec::new(),
            }],
        };
        let report = FixVerifier::new().verify(&[set]);
        assert!(report.ran, "verifier ran");
        let err = report.error.as_deref().expect("workspace refusal surfaces");
        assert!(
            err.contains("believes it's in a workspace"),
            "keeps cargo's signature: {err}"
        );
        assert!(err.contains("[workspace] table"), "names the remedy: {err}");
        assert!(!report.baseline_clean, "baseline never passed");
        // Fail-closed BEFORE any write: disk still holds the original.
        let on_disk = std::fs::read_to_string(nested.join("src").join("lib.rs")).unwrap();
        assert_eq!(on_disk, original, "nothing written on a refused baseline");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    // ── 037-T2: lint-resolution oracle parsing + verdict matrix ─────────

    #[test]
    fn parse_clippy_findings_takes_primary_warning_spans_only() {
        let json = concat!(
            "{\"reason\":\"compiler-artifact\"}\n",
            // A clippy warning: primary span kept, secondary span dropped.
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::uninlined_format_args\"},\"spans\":[{\"file_name\":\"src/lib.rs\",\"line_start\":4,\"line_end\":4,\"is_primary\":true},{\"file_name\":\"src/lib.rs\",\"line_start\":9,\"line_end\":9,\"is_primary\":false}]}}\n",
            // An error carries no resolution signal — dropped.
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"code\":{\"code\":\"clippy::something\"},\"spans\":[{\"file_name\":\"src/lib.rs\",\"line_start\":2,\"line_end\":2,\"is_primary\":true}]}}\n",
            // A rustc warning (no clippy:: prefix) — dropped.
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"unused_variables\"},\"spans\":[{\"file_name\":\"src/lib.rs\",\"line_start\":6,\"line_end\":6,\"is_primary\":true}]}}\n",
            // A warning with no code — dropped.
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"spans\":[{\"file_name\":\"src/lib.rs\",\"line_start\":8,\"line_end\":8,\"is_primary\":true}]}}\n",
        );
        let findings = parse_clippy_findings(json);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].code, "clippy::uninlined_format_args");
        assert_eq!(findings[0].file, Path::new("src/lib.rs"));
        assert_eq!((findings[0].line_start, findings[0].line_end), (4, 4));
    }

    /// REAL cargo JSON shape (captured 2026-12-06 from this box's pinned
    /// `clippy 1.99` on a `needless_range_loop` fixture): the span flag is
    /// `is_primary`. The synthetic fixtures above once pinned the wrong
    /// spelling, so this parser shipped reading every real finding as empty
    /// — the green-zero class this test exists to kill.
    #[test]
    fn parse_clippy_findings_reads_the_real_is_primary_spelling() {
        let json = concat!(
            "{\"reason\":\"compiler-artifact\",\"target\":{\"kind\":[\"lib\"],\"name\":\"fixture\"}}\n",
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::needless_range_loop\",\"explanation\":null},\"message\":\"the loop variable `i` is only used to index `x`\",\"spans\":[{\"byte_end\":75,\"byte_start\":65,\"column_end\":24,\"column_start\":14,\"expansion\":null,\"file_name\":\"src/lib.rs\",\"is_primary\":true,\"label\":null,\"line_end\":3,\"line_start\":3,\"suggested_replacement\":null,\"suggestion_applicability\":null,\"text\":[{\"highlight_end\":24,\"highlight_start\":14,\"text\":\"    for i in 0..x.len() {\"}]}],\"children\":[]},\"target\":{\"kind\":[\"lib\"],\"name\":\"fixture\"}}\n",
        );
        let findings = parse_clippy_findings(json);
        assert_eq!(
            findings.len(),
            1,
            "real-shape JSON must yield the finding: {findings:?}"
        );
        assert_eq!(findings[0].code, "clippy::needless_range_loop");
        assert_eq!((findings[0].line_start, findings[0].line_end), (3, 3));
    }

    #[test]
    fn kept_edit_verdict_matrix() {
        // Oracle-confirmed resolve → Certified.
        assert_eq!(kept_edit_verdict(Some(true)), (true, true));
        // Persist → verified failure (the honest persist signal).
        assert_eq!(kept_edit_verdict(Some(false)), (false, true));
        // No oracle verdict (not built / unrunnable / non-clippy rule) →
        // rustc-only Heuristic outcome-success.
        assert_eq!(kept_edit_verdict(None), (true, false));
    }

    // ── the post-heal cfg audit (2026-09-10 intake) ─────────────────────

    fn fset(names: &[&str]) -> FeatureSet {
        FeatureSet {
            all_on: false,
            names: names.iter().map(|n| (*n).to_string()).collect(),
        }
    }

    fn expr_of(src: &str) -> CfgExpr {
        let file = syn::parse_file(src).expect("parses");
        let item = &file.items[0];
        let attr = item_attrs(item)
            .iter()
            .find(|a| a.path().is_ident("cfg"))
            .expect("item carries a cfg attr");
        cfg_expr_from_attr(attr).expect("cfg parses")
    }

    fn batch(fixed: &str, edits: &[(&str, usize)]) -> FileEditSet {
        FileEditSet {
            path: PathBuf::from("src/probe.rs"),
            original: fixed.to_string(),
            fixed: fixed.to_string(),
            edits: edits
                .iter()
                .map(|(rule, line)| EditAtLine {
                    rule_id: (*rule).to_string(),
                    final_line: *line,
                    replacement: String::new(),
                    restore: String::new(),
                    rejected: Vec::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn cfg_eval_feature_gates() {
        let set = fset(&["a"]);
        // Feature atoms: on → True, off → False.
        assert_eq!(
            eval_cfg(&expr_of("#[cfg(feature = \"a\")] fn f() {}"), &set),
            Tv::True
        );
        assert_eq!(
            eval_cfg(&expr_of("#[cfg(feature = \"b\")] fn f() {}"), &set),
            Tv::False
        );
        // all_on short-circuits every feature atom to True.
        let all = FeatureSet {
            all_on: true,
            names: std::collections::HashSet::default(),
        };
        assert_eq!(
            eval_cfg(&expr_of("#[cfg(feature = \"b\")] fn f() {}"), &all),
            Tv::True
        );
    }

    #[test]
    fn cfg_eval_nested_not_all_any() {
        let set = fset(&["a"]);
        // not(feature) inverts: a ON → provably NOT compiled.
        assert_eq!(
            eval_cfg(&expr_of("#[cfg(not(feature = \"a\"))] fn f() {}"), &set),
            Tv::False
        );
        // any(one_off, unknown_key) → Unknown (an unknown atom could make
        // it true; a False alone cannot).
        assert_eq!(
            eval_cfg(
                &expr_of("#[cfg(any(feature = \"b\", doc))] fn f() {}"),
                &set
            ),
            Tv::Unknown
        );
        // all(feature_on, unknown) → Unknown; all(feature_off, unknown) → False.
        assert_eq!(
            eval_cfg(
                &expr_of("#[cfg(all(feature = \"a\", doc))] fn f() {}"),
                &set
            ),
            Tv::Unknown
        );
        assert_eq!(
            eval_cfg(
                &expr_of("#[cfg(all(feature = \"b\", doc))] fn f() {}"),
                &set
            ),
            Tv::False
        );
    }

    #[test]
    fn cfg_eval_test_and_host_atoms() {
        let set = fset(&[]);
        // --all-targets compiles #[cfg(test)] → verified.
        assert_eq!(eval_cfg(&expr_of("#[cfg(test)] fn f() {}"), &set), Tv::True);
        // The healer settles host atoms from its own build; the gate
        // compiles for the host it runs on.
        let host_os = std::env::consts::OS;
        let src = format!("#[cfg(target_os = \"{host_os}\")] fn f() {{}}");
        assert_eq!(eval_cfg(&expr_of(&src), &set), Tv::True);
        let wrong = if host_os == "macos" { "linux" } else { "macos" };
        let src = format!("#[cfg(target_os = \"{wrong}\")] fn f() {{}}");
        assert_eq!(eval_cfg(&expr_of(&src), &set), Tv::False);
        // Bare unix/windows: settled by cfg!.
        let unix_tv = eval_cfg(&expr_of("#[cfg(unix)] fn f() {}"), &set);
        assert_eq!(unix_tv, if std::cfg!(unix) { Tv::True } else { Tv::False });
    }

    #[test]
    fn manifest_feature_names_lists_defaults_and_keys() {
        let manifest = "\n[features]\ndefault = [\"a\",\n \"b\"]\na = []\nb = []\nc = []\n";
        let (defaults, keys) = manifest_feature_names(manifest);
        assert_eq!(defaults, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(
            keys,
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
        // The count consumer keeps its Issue-031-H3 shape.
        assert_eq!(manifest_nondefault_feature_count(manifest), 1);
    }

    #[test]
    fn feature_set_from_args_matrix() {
        let manifest = "[features]\ndefault = [\"a\"]\na = []\nb = []\nc = []\n";
        // No args → defaults only.
        let set = feature_set_from_args(manifest, None);
        assert!(set.contains("a") && !set.contains("b"));
        // --features b,c (space form + comma form) → added; foreign names
        // (dep paths, unlisted names) ignored.
        let set = feature_set_from_args(manifest, Some("--features b,c somedep/x"));
        assert!(set.contains("a") && set.contains("b") && set.contains("c"));
        assert!(!set.contains("somedep/x"));
        // --features=b form.
        let set = feature_set_from_args(manifest, Some("--features=b"));
        assert!(set.contains("b"));
        // --no-default-features drops defaults but keeps explicit requests.
        let set = feature_set_from_args(manifest, Some("--no-default-features --features b"));
        assert!(!set.contains("a") && set.contains("b"));
        // --all-features → everything on.
        let set = feature_set_from_args(manifest, Some("--all-features"));
        assert!(set.all_on && set.contains("b") && set.contains("c"));
    }

    #[test]
    fn cfg_audit_marks_gated_edits_only() {
        // The E0631 casualty shape: a fix landing inside a feature-gated
        // fn reports as "verified" while the gate never compiled it.
        let fixed = "pub fn keep(r: &String) -> bool { r.starts_with('v') }\n\n#[cfg(feature = \"score_bench\")]\npub fn pick(rules: &[String]) -> Vec<String> {\n    rules.iter().filter(|r| keep(r)).cloned().collect()\n}\n";
        let set = fset(&[]);
        let marks = cfg_unverified_edits(
            &[batch(
                fixed,
                &[("needless_return", 2), ("needless_return", 5)],
            )],
            &set,
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].line, 5);
        assert_eq!(marks[0].not_enabled, vec!["score_bench".to_string()]);
        assert_eq!(marks[0].undecidable, [] as [String; 0]);
        // The render names the edit + the exact re-run.
        let rendered = render_cfg_audit(&marks, None);
        assert!(rendered.contains("src/probe.rs:5 [needless_return]"));
        assert!(rendered.contains("#[cfg(feature = …)] not enabled: score_bench"));
        assert!(
            rendered.contains("--verify-args \"--features score_bench\""),
            "{rendered}"
        );
    }

    // ── issue 182: the module-decl gate class ────────────────────────────
    // `#[cfg(feature)] mod foo;` in a PARENT file gates the whole child
    // file; a per-file parse cannot see it, so the verify's green zero read
    // as "compile-gated" (the kat_migrate casualty, 2026-10-27). The twin
    // audit folds the caller-resolved parent source in as a whole-file
    // region.

    fn gated_child_batch() -> FileEditSet {
        let fixed = "pub fn keep(r: &String) -> bool { r.starts_with('v') }\npub fn drop_it(r: &String) -> bool { !r.is_empty() }\n";
        FileEditSet {
            path: PathBuf::from("src/kat/migrate_sweep.rs"),
            original: fixed.to_string(),
            fixed: fixed.to_string(),
            edits: vec![
                EditAtLine {
                    rule_id: "needless_return".to_string(),
                    final_line: 1,
                    replacement: String::new(),
                    restore: String::new(),
                    rejected: Vec::new(),
                },
                EditAtLine {
                    rule_id: "needless_borrow".to_string(),
                    final_line: 2,
                    replacement: String::new(),
                    restore: String::new(),
                    rejected: Vec::new(),
                },
            ],
        }
    }

    fn parent_map(
        entries: &[(&str, &str)],
    ) -> std::collections::HashMap<PathBuf, Vec<ParentSource>> {
        let mut map = std::collections::HashMap::new();
        let sources: Vec<ParentSource> = entries
            .iter()
            .map(|(path, content)| ParentSource {
                path: PathBuf::from(*path),
                content: (*content).to_string(),
            })
            .collect();
        map.insert(PathBuf::from("src/kat/migrate_sweep.rs"), sources);
        map
    }

    #[test]
    fn module_decl_gate_marks_whole_file_when_unenabled() {
        let parent = "#[cfg(feature = \"kat_migrate\")]\npub mod migrate_sweep;\n";
        let files = vec![gated_child_batch()];
        let parents = parent_map(&[("src/kat/mod.rs", parent)]);
        let set = fset(&[]);
        let marks = cfg_unverified_edits_with_parents(&files, &set, &parents);
        assert_eq!(
            marks.len(),
            2,
            "every edit sits behind the file gate: {marks:?}"
        );
        assert!(
            marks
                .iter()
                .all(|m| m.not_enabled == vec!["kat_migrate".to_string()])
        );
        assert!(marks.iter().all(|m| m.undecidable.is_empty()));
        assert!(
            marks
                .iter()
                .all(|m| m.mod_decl.as_deref() == Some(Path::new("src/kat/mod.rs"))),
            "{marks:?}"
        );
        // The render names the parent + the re-run.
        let rendered = render_cfg_audit(&marks, None);
        assert!(
            rendered.contains("`mod` declaration in `src/kat/mod.rs`"),
            "{rendered}"
        );
        assert!(
            rendered.contains("--verify-args \"--features kat_migrate\""),
            "{rendered}"
        );
    }

    #[test]
    fn module_decl_gate_partial_verify_args_names_the_missing_feature() {
        // Issue 235 R2, the riir-rethink decstat casualty (2026-11-11): the
        // fix landed under `--features serve-encoder` while the edited file
        // is gated by its parent's `#[cfg(feature = "decstat")] mod …;` —
        // the gate compiled the wrong posture and the gated code compiled
        // to nothing. The audit must mark the edit AND the rendered re-run
        // must name the missing feature even when --verify-args carried
        // ANOTHER posture (the P13 partial-args shape).
        let fixed = "pub fn keep(r: &String) -> bool { r.starts_with('v') }\n";
        let files = vec![FileEditSet {
            path: PathBuf::from("src/decstat_verify.rs"),
            original: fixed.to_string(),
            fixed: fixed.to_string(),
            edits: vec![EditAtLine {
                rule_id: "needless_return".to_string(),
                final_line: 1,
                replacement: String::new(),
                restore: String::new(),
                rejected: Vec::new(),
            }],
        }];
        let mut parents = std::collections::HashMap::new();
        parents.insert(
            PathBuf::from("src/decstat_verify.rs"),
            vec![ParentSource {
                path: PathBuf::from("src/lib.rs"),
                content: "#[cfg(feature = \"decstat\")]\npub mod decstat_verify;\n".to_string(),
            }],
        );
        let manifest = "[features]\ndefault = []\nserve-encoder = []\ndecstat = []\n";
        let set = feature_set_from_args(manifest, Some("--features serve-encoder"));
        let marks = cfg_unverified_edits_with_parents(&files, &set, &parents);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].not_enabled, vec!["decstat".to_string()]);
        // The rendered re-run AUGMENTS the given posture with the missing
        // feature — the exact command the operator should have run.
        let rendered = render_cfg_audit(&marks, Some("--features serve-encoder"));
        assert!(
            rendered.contains("--verify-args \"--features serve-encoder --features decstat\""),
            "{rendered}"
        );
    }

    #[test]
    fn module_decl_gate_enabled_child_is_clean() {
        let parent = "#[cfg(feature = \"kat_migrate\")]\npub mod migrate_sweep;\n";
        let files = vec![gated_child_batch()];
        let parents = parent_map(&[("src/kat/mod.rs", parent)]);
        let set = fset(&["kat_migrate"]);
        let marks = cfg_unverified_edits_with_parents(&files, &set, &parents);
        assert!(marks.is_empty(), "{marks:?}");
    }

    #[test]
    fn module_decl_gate_ungated_or_missing_parent_is_inert() {
        let files = vec![gated_child_batch()];
        // An UNGATED declaration binds the candidate search and marks nothing.
        let ungated = parent_map(&[("src/kat/mod.rs", "pub mod migrate_sweep;\n")]);
        let set = fset(&[]);
        assert_eq!(
            cfg_unverified_edits_with_parents(&files, &set, &ungated),
            [] as [CfgUnverified; 0]
        );
        // A candidate with NO matching declaration is skipped; with no
        // declaring candidate at all the inline audit runs alone (still nothing).
        let no_decl = parent_map(&[("src/kat/mod.rs", "pub mod other;\n")]);
        assert_eq!(
            cfg_unverified_edits_with_parents(&files, &set, &no_decl),
            [] as [CfgUnverified; 0]
        );
        // The plain audit (no parents at all) stays the old behavior.
        assert_eq!(cfg_unverified_edits(&files, &set), [] as [CfgUnverified; 0]);
    }

    #[test]
    fn module_decl_gate_undecidable_atom_marks_the_file() {
        // An opaque atom cannot be settled from the manifest + args: the
        // file MIGHT compile to nothing, so it marks as undecidable.
        let parent = "#[cfg(target_os = \"midnightos\")]\npub mod migrate_sweep;\n";
        let files = vec![gated_child_batch()];
        let parents = parent_map(&[("src/kat/mod.rs", parent)]);
        let set = fset(&[]);
        let marks = cfg_unverified_edits_with_parents(&files, &set, &parents);
        assert_eq!(marks.len(), 2, "{marks:?}");
        assert!(marks.iter().all(|m| m.not_enabled.is_empty()));
        assert_eq!(
            marks.iter().filter(|m| !m.undecidable.is_empty()).count(),
            2
        );
    }

    #[test]
    fn module_decl_gate_twin_decls_take_or_semantics() {
        // Twin cfg-swapped declarations: the file compiles when ANY gate is
        // True — unix/windows twins cover every host this test runs on.
        let parent = "#[cfg(unix)]\nmod migrate_sweep;\n\n#[cfg(windows)]\nmod migrate_sweep;\n";
        let files = vec![gated_child_batch()];
        let parents = parent_map(&[("src/kat/mod.rs", parent)]);
        let set = fset(&[]);
        let marks = cfg_unverified_edits_with_parents(&files, &set, &parents);
        assert!(
            marks.is_empty(),
            "one twin arm is always True on-host: {marks:?}"
        );
        // Feature twins with BOTH off: the file compiles to nothing.
        let parent = "#[cfg(feature = \"a\")]\nmod migrate_sweep;\n\n#[cfg(feature = \"b\")]\nmod migrate_sweep;\n";
        let parents = parent_map(&[("src/kat/mod.rs", parent)]);
        let marks = cfg_unverified_edits_with_parents(&files, &fset(&[]), &parents);
        assert_eq!(marks.len(), 2, "{marks:?}");
        let mut names: Vec<String> = marks.iter().flat_map(|m| m.not_enabled.clone()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn parent_module_decl_candidates_cover_both_layouts() {
        use std::path::Path;
        // dir/foo.rs: decl in the sibling dir-name file first, then dir/mod.rs.
        let c = parent_module_decl_candidates(Path::new("src/kat/migrate_sweep.rs"));
        assert_eq!(c[0], Path::new("src/kat.rs"));
        assert!(c.contains(&PathBuf::from("src/kat/mod.rs")));
        // dir/foo/mod.rs: decl in dir.rs (sibling of dir) or dir/mod.rs.
        let c = parent_module_decl_candidates(Path::new("src/kat/migrate_sweep/mod.rs"));
        assert_eq!(c[0], Path::new("src/kat.rs"));
        assert!(c.contains(&PathBuf::from("src/kat/mod.rs")));
        // Depth-1 file: crate-root candidates ride src/.
        let c = parent_module_decl_candidates(Path::new("src/util.rs"));
        assert!(c.contains(&PathBuf::from("src/lib.rs")));
        assert!(c.contains(&PathBuf::from("src/main.rs")));
        // Crate roots have no parent-module name.
        assert_eq!(
            parent_module_decl_candidates(Path::new("src/lib.rs")),
            [] as [std::path::PathBuf; 0]
        );
    }

    #[test]
    fn module_decl_gate_survives_an_unparseable_parent() {
        // A parent that does not parse must be inert, never a panic — the
        // audit's NoDecl path is the only honest answer.
        let files = vec![gated_child_batch()];
        let parents = parent_map(&[("src/kat/mod.rs", "not rust at all {{{")]);
        let set = fset(&[]);
        assert_eq!(
            cfg_unverified_edits_with_parents(&files, &set, &parents),
            [] as [CfgUnverified; 0]
        );
    }

    #[test]
    fn cfg_audit_test_and_enabled_gates_stay_unmarked() {
        // The host-gate term must be TRUE on every host this test runs on — a bare
        // `all(unix, ..)` compiles the region to nothing on Windows and the
        // (correct) undecidable mark fails the test there (the "a platform
        // is part of the claim" class; caught on the 4090 box, 2026-09-14,
        // all-features lib run). `any(unix, windows)` keeps the intent — a
        // host-conjunct gate with the feature enabled stays unmarked — true
        // on BOTH hosts, and exercises the evaluator any() arm for free.
        let fixed = "#[cfg(test)]\nmod tests {\n    #[cfg(feature = \"a\")]
    fn inner() -> u32 { 1 }
}\n\n#[cfg(all(any(unix, windows), feature = \"a\"))]\npub fn host_gated() -> u32 { 2 }
";
        let set = fset(&["a"]);
        // Edits at lines inside #[cfg(test)] and an enabled gate: no marks.
        let marks = cfg_unverified_edits(
            &[batch(
                fixed,
                &[("needless_return", 4), ("needless_return", 8)],
            )],
            &set,
        );
        assert!(marks.is_empty(), "{marks:?}");
    }

    #[test]
    fn cfg_audit_stmt_block_gate_pvp_karma_shape() {
        // The P13 casualty shape: a cfg'd BLOCK inside a fn body — the
        // region a plain item-level walk cannot see.
        let fixed = "pub fn boot() -> u32 {\n    let mut slots = 0;\n    #[cfg(feature = \"pvp_karma\")]\n    {\n        slots = 1;\n    }\n    slots\n}\n";
        let set = fset(&["seal_sextet"]);
        // The edit on the `let mut` line (line 2) — the P13 incident's
        // EXACT edit (an unused_mut heal dropping the load-bearing
        // `mut`): the binding's re-assignment lives inside the uncovered
        // region, so the edit marks via BINDING ASSOCIATION. v1 pinned
        // this line unmarked ("line 2 must NOT — it is above the block
        // — pinning the span boundary"); v2 moves that boundary to
        // answer the P13 intake row's literal question. Line 8 (the
        // fn's closing brace) stays unmarked — not a `let`, not a use.
        let marks = cfg_unverified_edits(
            &[batch(fixed, &[("unused_mut", 2), ("needless_return", 8)])],
            &set,
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].line, 2);
        assert_eq!(marks[0].not_enabled, vec!["pvp_karma".to_string()]);
        assert_eq!(marks[0].binding.as_deref(), Some("slots"));
        // An edit on the trailing read (line 7) — not a `let`, not
        // inside the region — stays unmarked: the binding path is
        // bounded to declaration edits.
        let marks = cfg_unverified_edits(&[batch(fixed, &[("identity_op", 7)])], &set);
        assert!(marks.is_empty(), "{marks:?}");
        // An edit INSIDE the block region (line 5) marks via span.
        let marks = cfg_unverified_edits(&[batch(fixed, &[("identity_op", 5)])], &set);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].not_enabled, vec!["pvp_karma".to_string()]);
        assert!(marks[0].binding.is_none());
    }

    #[test]
    fn cfg_audit_binding_method_call_and_mut_borrow() {
        // vec-push receiver + &mut borrow inside uncovered regions both
        // make an edit on the binding's `let` unverified — the
        // mutability evidence lives behind the gate.
        let fixed = "pub fn f(v: &mut Vec<u8>) {\n    let mut tokens = vec![0u8];\n    let mut total = 0u32;\n    #[cfg(feature = \"quest\")]\n    {\n        tokens.push(1);\n    }\n    #[cfg(feature = \"karma\")]\n    {\n        let r = &mut total;\n    }\n    let _ = (v, total);\n}\n";
        let set = fset(&[]);
        let marks = cfg_unverified_edits(
            &[batch(fixed, &[("unused_mut", 2), ("unused_mut", 3)])],
            &set,
        );
        assert_eq!(marks.len(), 2, "{marks:?}");
        assert_eq!(marks[0].line, 2);
        assert_eq!(marks[0].not_enabled, vec!["quest".to_string()]);
        assert_eq!(marks[0].binding.as_deref(), Some("tokens"));
        assert_eq!(marks[1].line, 3);
        assert_eq!(marks[1].not_enabled, vec!["karma".to_string()]);
        assert_eq!(marks[1].binding.as_deref(), Some("total"));
        let rendered = render_cfg_audit(&marks, None);
        assert!(rendered.contains("binding `tokens`"), "{rendered}");
        assert!(rendered.contains("--features karma,quest"), "{rendered}");
    }

    #[test]
    fn cfg_audit_binding_under_enabled_feature_is_clean() {
        // Mutation behind an ENABLED gate — the baseline compiled the
        // evidence; the declaration edit stays unmarked.
        let fixed = "pub fn f() -> u32 {\n    let mut x = 0;\n    #[cfg(feature = \"on\")]\n    {\n        x = 1;\n    }\n    x\n}\n";
        let set = fset(&["on"]);
        let marks = cfg_unverified_edits(&[batch(fixed, &[("unused_mut", 2)])], &set);
        assert!(marks.is_empty(), "{marks:?}");
    }

    #[test]
    fn cfg_audit_binding_mutation_outside_any_region_is_clean() {
        // Same mutation shape with NO gate at all — the baseline compiled
        // the re-assignment; removing `mut` would have failed the gate.
        let fixed = "pub fn f() -> u32 {\n    let mut x = 0;\n    x = 1;\n    x\n}\n";
        let set = fset(&[]);
        let marks = cfg_unverified_edits(&[batch(fixed, &[("unused_mut", 2)])], &set);
        assert!(marks.is_empty(), "{marks:?}");
    }

    #[test]
    fn cfg_audit_binding_shadowed_name_overmarks_documented() {
        // Name-based association (v1 divergence): the mutated `x` is a
        // DIFFERENT binding than the outer `let mut x`, but the audit
        // marks the outer declaration edit — the conservative direction
        // (a mark asks for a re-run; it never blocks).
        let fixed = "pub fn f() -> u32 {\n    let mut x = 0;\n    #[cfg(feature = \"q\")]\n    {\n        let mut x = 1;\n        x = 2;\n    }\n    x\n}\n";
        let set = fset(&[]);
        let marks = cfg_unverified_edits(&[batch(fixed, &[("unused_mut", 2)])], &set);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].binding.as_deref(), Some("x"));
    }

    #[test]
    fn cfg_audit_not_gate_with_feature_on_is_not_features_addable() {
        // cfg(not(feature = "a")) with a ENABLED: provably not compiled, but
        // NO --features re-run can cover it — the report must say so.
        let fixed = "#[cfg(not(feature = \"a\"))]\npub fn off() -> u32 { 1 }\n";
        let set = fset(&["a"]);
        let marks = cfg_unverified_edits(&[batch(fixed, &[("needless_return", 2)])], &set);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].not_enabled, [] as [String; 0]);
        assert_eq!(
            marks[0].undecidable,
            vec!["not(feature = \"a\")".to_string()]
        );
        let rendered = render_cfg_audit(&marks, None);
        assert!(rendered.contains("no --features re-run covers these"));
    }

    #[test]
    fn cfg_audit_partial_verify_args_marks_the_missing_feature() {
        // The pvp_karma scenario: --verify-args passed a partial set; the
        // coarse warning is correctly silent (args present) — the audit is
        // the only honest signal left.
        let fixed = "#[cfg(feature = \"seal_sextet\")]\npub fn a() -> u32 { 1 }\n\n#[cfg(feature = \"pvp_karma\")]\npub fn b() -> u32 { 2 }\n";
        let manifest = "[features]\ndefault = []\nseal_sextet = []\npvp_karma = []\n";
        let set = feature_set_from_args(manifest, Some("--features seal_sextet"));
        let marks = cfg_unverified_edits(
            &[batch(
                fixed,
                &[("needless_return", 2), ("needless_return", 5)],
            )],
            &set,
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].line, 5);
        // The suggested re-run APPENDS to the existing args.
        let rendered = render_cfg_audit(&marks, Some("--features seal_sextet"));
        assert!(
            rendered.contains("--verify-args \"--features seal_sextet --features pvp_karma\""),
            "{rendered}"
        );
    }

    // ── the required-features audit (P43, the bench_694 class) ──

    fn batch_in(path: &str, edits: &[(&str, usize)]) -> FileEditSet {
        FileEditSet {
            path: PathBuf::from(path),
            original: "x\n".to_string(),
            fixed: "y\n".to_string(),
            edits: edits
                .iter()
                .map(|(rule, line)| EditAtLine {
                    rule_id: (*rule).to_string(),
                    final_line: *line,
                    replacement: String::new(),
                    restore: String::new(),
                    rejected: Vec::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn manifest_targets_parses_rows_flags_and_multiline_rf() {
        let manifest = concat!(
            "[package]\n",
            "name = \"x\"\n",
            "autobins = false\n",
            "[features]\n",
            "default = []\n",
            "mi_probe = []\n",
            "[[bench]]\n",
            "name = \"b694\"\n",
            "required-features = [\n  \"mi_probe\",\n  \"kat_service\",\n]\n",
            "[[test]]\n",
            "name = \"t1\"\n",
            "path = \"tests/t1.rs\"\n",
            "required-features = [\"mi_probe\"]\n",
        );
        let (rows, auto) = manifest_targets(manifest);
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(rows[0].kind, "bench");
        // No explicit path: the kind/name default resolves.
        assert_eq!(rows[0].path.as_deref(), Some("benches/b694.rs"));
        assert_eq!(rows[0].required_features, vec!["mi_probe", "kat_service"]);
        assert_eq!(rows[1].kind, "test");
        assert_eq!(rows[1].path.as_deref(), Some("tests/t1.rs"));
        assert_eq!(rows[1].required_features, vec!["mi_probe"]);
        // The [features] section must not read as a target row, and the
        // [package] autobins flag must survive the intervening sections.
        assert!(!auto.bins);
        assert!(auto.tests && auto.benches && auto.examples);
    }

    #[test]
    fn required_features_marks_unsatisfied_bench_edit() {
        // The bench_694 shape: a bench behind required-features the default
        // posture does not enable — the gate compiled the file to NOTHING.
        // The row names the file through the DEFAULT path convention (no
        // explicit `path`), the common real-world shape.
        let manifest = concat!(
            "[features]\ndefault = []\nmi_probe = []\n",
            "[[bench]]\nname = \"694_probe\"\nrequired-features = [\"mi_probe\"]\n",
        );
        let set = feature_set_from_args(manifest, None);
        let marks = required_features_unverified_edits(
            &[batch_in(
                "/p/benches/694_probe.rs",
                &[("unnecessary_cast", 3)],
            )],
            &set,
            manifest,
            Path::new("/p"),
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(!marks[0].orphan);
        assert_eq!(marks[0].missing, vec!["mi_probe".to_string()]);
        let rendered = render_required_features_audit(&marks, None);
        assert!(
            rendered.contains("/p/benches/694_probe.rs:3 [unnecessary_cast]"),
            "{rendered}"
        );
        assert!(
            rendered.contains("required-features unsatisfied: mi_probe"),
            "{rendered}"
        );
        assert!(
            rendered.contains("--verify-args \"--features mi_probe\""),
            "{rendered}"
        );
    }

    #[test]
    fn required_features_satisfied_row_stays_unmarked() {
        // Same covering row as the casualty test, feature ENABLED — the
        // baseline compiled the file; nothing to disclose.
        let manifest = concat!(
            "[features]\ndefault = []\nmi_probe = []\n",
            "[[bench]]\nname = \"694_probe\"\nrequired-features = [\"mi_probe\"]\n",
        );
        let set = feature_set_from_args(manifest, Some("--features mi_probe"));
        let marks = required_features_unverified_edits(
            &[batch_in(
                "/p/benches/694_probe.rs",
                &[("unnecessary_cast", 3)],
            )],
            &set,
            manifest,
            Path::new("/p"),
        );
        assert!(marks.is_empty(), "{marks:?}");
    }

    #[test]
    fn required_features_partial_posture_marks_only_the_gap() {
        let manifest = concat!(
            "[features]\ndefault = []\na = []\nb = []\n",
            "[[example]]\nname = \"e\"\nrequired-features = [\"a\", \"b\"]\n",
        );
        let set = feature_set_from_args(manifest, Some("--features a"));
        let marks = required_features_unverified_edits(
            &[batch_in("/p/examples/e.rs", &[("needless_return", 7)])],
            &set,
            manifest,
            Path::new("/p"),
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].missing, vec!["b".to_string()]);
    }

    #[test]
    fn required_features_orphan_when_autodiscovery_off() {
        // autotests = false + no [[test]] row: the file compiles at NO
        // posture — the orphan mark, and no --features re-run can cover it.
        let manifest = "[package]\nautotests = false\n[features]\ndefault = []\na = []\n";
        let set = feature_set_from_args(manifest, None);
        let marks = required_features_unverified_edits(
            &[batch_in("/p/tests/orphan.rs", &[("needless_return", 2)])],
            &set,
            manifest,
            Path::new("/p"),
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(marks[0].orphan);
        assert_eq!(marks[0].missing, [] as [String; 0]);
        let rendered = render_required_features_audit(&marks, None);
        assert!(
            rendered.contains("NO cargo target compiles this file"),
            "{rendered}"
        );
        assert!(
            rendered.contains("no --features re-run covers these"),
            "{rendered}"
        );
    }

    #[test]
    fn required_features_src_tree_never_marked_and_explicit_row_wins() {
        // src/ module-tree files ride --lib (no required-features gate) —
        // never marked; an EXPLICIT row matching the path wins over the
        // implicit conventions.
        let manifest = concat!(
            "[features]\ndefault = []\nmi_probe = []\n",
            "[[bin]]\nname = \"tool\"\npath = \"src/bin/tool.rs\"\nrequired-features = [\"mi_probe\"]\n",
        );
        let set = feature_set_from_args(manifest, None);
        let marks = required_features_unverified_edits(
            &[
                batch_in("/p/src/lib.rs", &[("needless_return", 1)]),
                batch_in("/p/src/deep/mod.rs", &[("needless_return", 1)]),
                // autodiscovered sibling bin (autobins on, no row): compiled.
                batch_in("/p/src/bin/other.rs", &[("needless_return", 1)]),
                // the EXPLICIT row's path: unsatisfied → marked.
                batch_in("/p/src/bin/tool.rs", &[("needless_return", 1)]),
            ],
            &set,
            manifest,
            Path::new("/p"),
        );
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert_eq!(marks[0].path, PathBuf::from("/p/src/bin/tool.rs"));
        assert_eq!(marks[0].missing, vec!["mi_probe".to_string()]);
    }

    /// Plan 329 P2: the spawn-failure classification is pinned to the
    /// exact [`CARGO_SPAWN_FAIL_PREFIX`] — a message change that drops or
    /// renames the prefix cannot silently reclassify refusals. The
    /// end-to-end arms (real spawn failures through a fake cargo) live in
    /// `tests/fix_verify_failure_matrix.rs`.
    #[test]
    fn spawn_failure_classification_is_prefix_pinned() {
        let mut r = VerifyReport::default();
        tally_run_check_err(
            &mut r,
            "cargo spawn failed: No such file or directory (os error 2)",
        );
        assert_eq!(r.refusals.spawn_failure, 1);
        assert_eq!(r.refusals.cargo_refusal, 0);

        let mut r2 = VerifyReport::default();
        tally_run_check_err(
            &mut r2,
            "cargo check in /x produced no JSON output (exit ok)",
        );
        tally_run_check_err(
            &mut r2,
            "cargo check failed to run in /x: error: failed to parse manifest",
        );
        assert_eq!(r2.refusals.cargo_refusal, 2);
        assert_eq!(r2.refusals.spawn_failure, 0);

        // Silent-when-zero: the default tally renders as no line at all.
        assert_eq!(VerifyReport::default().refusals, RefusalTally::default());
        assert_eq!(VerifyReport::default().refusals.rollup_line(), "");
    }

    // ── i250 cfg-gate escalation ────────────────────────────────────────

    /// The arming detector: a file carrying a cfg region the default
    /// feature set does not provably compile arms its owning package;
    /// an ungated file — and a `cfg(test)`-gated one (the `--all-targets`
    /// baseline compiles it, [`eval_cfg`]'s Test=True) — does not.
    #[test]
    fn escalation_detector_arms_only_on_unsat_cfg_regions() {
        let tmp = std::env::temp_dir().join(format!("fv_esc_det_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            tmp.join("Cargo.toml"),
            "[package]\nname = \"fv_esc_det\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [features]\nesc_gate = []\n[lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();
        let gated = "pub fn keep() -> usize {\n    1\n}\n\n#[cfg(feature = \"esc_gate\")]\npub fn gated() -> usize {\n    2\n}\n";
        let ungated = "pub fn keep() -> usize {\n    1\n}\n";
        let test_gated = "pub fn keep() -> usize {\n    1\n}\n\n#[cfg(test)]\nmod t {\n    pub fn inner() -> usize {\n        2\n    }\n}\n";
        let mk = |name: &str, content: &str, line: usize| FileEditSet {
            path: tmp.join("src").join(name),
            original: content.to_string(),
            fixed: content.replace("    1\n", "    2\n"),
            edits: vec![edit("r", line, "2", "1")],
        };
        // The feature-gated file arms the package.
        let pkgs = cfg_gate_escalation_packages(&[mk("lib.rs", gated, 2)]);
        assert_eq!(pkgs.len(), 1, "{pkgs:?}");
        assert!(pkgs.contains(&tmp), "{pkgs:?}");
        // The ungated twin does not.
        let pkgs = cfg_gate_escalation_packages(&[mk("plain.rs", ungated, 2)]);
        assert!(pkgs.is_empty(), "{pkgs:?}");
        // cfg(test) counts as enabled — no arm.
        let pkgs = cfg_gate_escalation_packages(&[mk("t.rs", test_gated, 2)]);
        assert!(pkgs.is_empty(), "{pkgs:?}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// The demote literal is the EXACT `0` (the env-switch law's
    /// DEMOTE-ONLY shape); a caller-passed posture always disarms.
    /// Process-global env — only this test reads this variable.
    #[test]
    fn escalation_demote_literal_is_exact_zero() {
        std::env::set_var("RIIR_REFINE_VERIFY_ALL_FEATURES", "0");
        assert!(!cfg_gate_escalation_default());
        assert!(!cfg_gate_escalation_armed(None));
        assert!(!cfg_gate_escalation_armed(Some("--features x")));
        std::env::remove_var("RIIR_REFINE_VERIFY_ALL_FEATURES");
        assert!(cfg_gate_escalation_default());
        assert!(cfg_gate_escalation_armed(None));
        // Any other value arms — the demote literal is the exact `0`.
        std::env::set_var("RIIR_REFINE_VERIFY_ALL_FEATURES", "off");
        assert!(cfg_gate_escalation_default());
        std::env::remove_var("RIIR_REFINE_VERIFY_ALL_FEATURES");
    }

    /// The i250 escalation end-to-end on REAL cargo: an edit that breaks
    /// a feature-gated fn is REVERTED when the escalation is armed (the
    /// `--all-features` rounds compile the gate) and KEPT without it —
    /// the blind class the escalation closes, demonstrated both ways.
    /// #[ignore]d like [`Self::fix_verify_e2e_bad_edits_reverted_good_survive`]
    /// (spawns cargo; run:
    /// `cargo test --features fix_verify --lib -- --ignored escalation_e2e -- --nocapture`).
    #[test]
    #[ignore = "spawns cargo (seconds); run explicitly for the i250 escalation proof"]
    fn escalation_e2e_gated_break_reverted_only_when_armed() {
        let tmp = std::env::temp_dir().join(format!("fv_esc_e2e_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            tmp.join("Cargo.toml"),
            "[package]\nname = \"fv_esc_e2e\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [features]\nesc_gate = []\n[lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();
        let original = "pub fn keep() -> usize {\n    1\n}\n\n#[cfg(feature = \"esc_gate\")]\npub fn gated() -> usize {\n    2\n}\n";
        std::fs::write(src_dir.join("lib.rs"), original).unwrap();
        // The edit breaks the GATED fn only: `2` → `"two"` is E0308
        // inside the gate, invisible to the default-features posture.
        let fixed = original.replace("    2\n", "    \"two\"\n");
        let edit_set = FileEditSet {
            path: src_dir.join("lib.rs"),
            original: original.to_string(),
            fixed: fixed.clone(),
            edits: vec![edit("some-rule", 7, "\"two\"", "2")],
        };

        // Armed: the escalated posture compiles the gate → the break is
        // attributed (line 7) → span-reverted.
        let pkgs = cfg_gate_escalation_packages(std::slice::from_ref(&edit_set));
        assert_eq!(pkgs.len(), 1, "detector must arm: {pkgs:?}");
        let report = FixVerifier::new()
            .with_escalated_pkgs(pkgs)
            .verify(std::slice::from_ref(&edit_set));
        assert!(report.ran && report.baseline_clean, "{report:?}");
        assert_eq!(
            report.reverted.len(),
            1,
            "the gated break must revert: {report:?}"
        );
        assert_eq!(report.kept_edits, 0, "{report:?}");
        assert_eq!(report.escalated_pkgs.len(), 1, "{report:?}");
        assert!(report.escalation_fallbacks.is_empty(), "{report:?}");

        // Unarmed (the incumbent): the same edit lands — the blind class.
        let unarmed = FileEditSet {
            path: src_dir.join("lib.rs"),
            original: original.to_string(),
            fixed,
            edits: vec![edit("some-rule", 7, "\"two\"", "2")],
        };
        let report = FixVerifier::new().verify(std::slice::from_ref(&unarmed));
        assert!(report.ran && report.baseline_clean, "{report:?}");
        assert_eq!(
            report.kept_edits, 1,
            "without escalation the gated break lands: {report:?}"
        );
        assert!(report.escalated_pkgs.is_empty(), "{report:?}");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
