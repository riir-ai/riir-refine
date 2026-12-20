//! Plan 329 P2 (issue 197, the sccache `mock_command` doctrine port):
//! the failure-injection matrix for the compile oracle.
//!
//! Every arm injects ONE cargo failure class through the one seam
//! production uses — [`FixVerifier::with_cargo_bin`] /
//! [`CheckRunner::with_cargo_bin`] — and asserts the three-part refusal
//! contract: (a) a loud refusal naming the class, (b) the tree restored
//! byte-identical to its original on disk, (c) nothing kept as verified
//! (`kept_edits == 0`, unverified stats outcome) AND the new per-class
//! counter exactly 1 with every other class zero.
//!
//! # Coverage
//!
//! This matrix covers `fix_verify` + `compile_oracle` (the plan's
//! MINIMUM). The other four verifier surfaces all delegate to the SAME
//! [`CheckRunner`], so the zero-JSON tightening in `run_check` is
//! inherited at the seam by:
//!
//! - `domains/rustc_errors/driver.rs` (`--fix-compile`) — covered at the
//!   seam; its loop-level posture keeps its own driver tests
//!   (`tests/fix_compile*.rs`).
//! - `domains/rust_perf/verify.rs` — covered at the seam; posture tests
//!   stay in-module.
//! - `domains/rust_perf/bench.rs` — covered at the seam; posture tests
//!   stay in-module.
//! - `domains/clippy_lints/verify.rs` — covered at the seam; posture
//!   tests stay in-module.
//!
//! The two-sided completion-sentinel contract (MUTATION G1) is pinned by
//! [`completion_sentinel_accepts_a_complete_pass`]: exit 0 + artifact
//! JSON is a COMPLETE pass and must NOT refuse, while every ambiguous
//! shape (garbage, empty, killed, non-zero-no-JSON) refuses.

#![cfg(feature = "fix_verify")]

use std::path::{Path, PathBuf};

use riir_refine::compile_oracle::CheckRunner;
use riir_refine::fix_verify::{
    CARGO_SPAWN_FAIL_PREFIX, EditAtLine, FileEditSet, FixVerifier, RefusalTally, VerifyReport,
};

/// One compiler-artifact JSON line — the completion sentinel's trusted
/// shape (a real cargo under `--message-format=json` always emits JSON).
const ARTIFACT: &str = "echo '{\"reason\":\"compiler-artifact\",\"package_id\":\"fvfx_matrix\"}'";

/// One positioned edit (the fixture shape the in-module tests use).
fn edit(rule: &str, line: usize, replacement: &str, restore: &str) -> EditAtLine {
    EditAtLine {
        rule_id: rule.to_string(),
        final_line: line,
        replacement: replacement.to_string(),
        restore: restore.to_string(),
        rejected: Vec::new(),
    }
}

/// A minimal standalone fixture crate (Cargo.toml + src/lib.rs holding
/// `original`) in a pid-suffixed temp dir (the shared-temp-path rule:
/// no fixed temp path). Removed on drop.
struct Fixture {
    dir: PathBuf,
    lib: PathBuf,
    original: String,
}

impl Fixture {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fvfx_matrix_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let src_dir = dir.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fvfx_matrix\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();
        let original = "pub fn existing() -> usize {\n    1\n}\n";
        let lib = src_dir.join("lib.rs");
        std::fs::write(&lib, original).unwrap();
        Self {
            dir,
            lib,
            original: original.to_string(),
        }
    }

    /// The file's FIXED text (one edit flipping `1` to `2`).
    fn fixed(&self) -> String {
        self.original.replace("    1\n", "    2\n")
    }

    /// The one-edit [`FileEditSet`] for this fixture.
    fn edit_set(&self) -> FileEditSet {
        FileEditSet {
            path: self.lib.clone(),
            original: self.original.clone(),
            fixed: self.fixed(),
            edits: vec![edit("some-rule", 2, "2", "1")],
        }
    }

    /// A fixture crate declaring one non-default feature with the edit
    /// target inside its cfg gate — the i250 cfg-gate escalation arms'
    /// shape (the edit flips the GATED fn's body `2` → `3`).
    fn new_gated(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fvfx_matrix_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let src_dir = dir.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fvfx_matrix\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [features]\nfvfx_gate = []\n[lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();
        let original = "pub fn existing() -> usize {\n    1\n}\n\n#[cfg(feature = \"fvfx_gate\")]\npub fn gated() -> usize {\n    2\n}\n";
        let lib = src_dir.join("lib.rs");
        std::fs::write(&lib, original).unwrap();
        Self {
            dir,
            lib,
            original: original.to_string(),
        }
    }

    /// The gated fixture's edit: the gated fn's body `2` → `3` on line 7.
    fn edit_set_gated(&self) -> FileEditSet {
        FileEditSet {
            path: self.lib.clone(),
            original: self.original.clone(),
            fixed: self.original.replace("    2\n", "    3\n"),
            edits: vec![edit("some-rule", 7, "3", "2")],
        }
    }

    fn lib_on_disk(&self) -> String {
        std::fs::read_to_string(&self.lib).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A pid-suffixed scratch dir for the CheckRunner-level arms (no fixture
/// crate needed — spawn/refusal precede any cargo work). Removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let d = std::env::temp_dir().join(format!("fvfx_cr_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Self(d)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Write a fake-cargo shell script (0o755) into `dir` — the kill-path
/// e2e pattern, shared here so every matrix arm drives the SAME seam.
fn fake_cargo(dir: &Path, name: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let script = dir.join(format!("{name}.sh"));
    std::fs::write(&script, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// Marker-file state machine: the FIRST invocation (the baseline) runs
/// `baseline_arm`; every later one (the post-edit re-check) `check_arm`.
/// The baseline arm is responsible for `touch`ing the marker.
fn baseline_then_check(marker: &Path, baseline_arm: &str, check_arm: &str) -> String {
    let mut s = String::from("if [ -f \"");
    s.push_str(&marker.display().to_string());
    s.push_str("\" ]; then\n");
    s.push_str(check_arm);
    s.push_str("\nfi\n");
    s.push_str(baseline_arm);
    s.push('\n');
    s
}

/// The baseline arm that PASSES post-tightening: exit 0 WITH artifact
/// JSON (real cargo never exits 0 with empty stdout under
/// `--message-format=json` — the zero-JSON tightening refuses exactly
/// that shape, so the fake baselines emit it).
fn passing_baseline_arm(marker: &Path) -> String {
    format!("touch \"{}\"; {ARTIFACT}; exit 0", marker.display())
}

/// The three-part refusal contract, shared by every matrix arm: (a) loud
/// refusal naming the class, (b) tree restored byte-identical, (c)
/// nothing kept as verified + EXACTLY one refusal of `class` (every
/// other class zero — the exact roll-up line pins the fixed format).
fn assert_refused(
    report: &VerifyReport,
    fx: &Fixture,
    err_pred: impl Fn(&str) -> bool,
    class: &str,
    what: &str,
) {
    assert!(report.ran, "{what}: the loop ran: {report:?}");
    let err = report
        .error
        .as_deref()
        .unwrap_or_else(|| panic!("{what}: loud refusal expected: {report:?}"));
    assert!(err_pred(err), "{what}: error must name the class: {err}");
    assert_eq!(report.kept_edits, 0, "{what}: nothing kept as verified");
    assert_eq!(report.kept_files, 0, "{what}: nothing kept as verified");
    assert!(
        !report.ended_clean,
        "{what}: unverified outcome: {report:?}"
    );
    assert_eq!(
        fx.lib_on_disk(),
        fx.original,
        "{what}: tree restored byte-identical"
    );
    assert_eq!(
        report.refusals.rollup_line(),
        format!("verify refusals: {class} 1"),
        "{what}: exactly one {class} refusal, every other class zero: {report:?}"
    );
}

/// Arm 1 — binary-missing: the verifier's cargo path names a nonexistent
/// binary → spawn failure. Nothing was ever written (the refusal fires
/// at the baseline, before the write step).
#[test]
#[cfg(unix)]
fn arm_binary_missing_refuses_spawn_failure_and_restores() {
    let fx = Fixture::new("binmiss");
    let report = FixVerifier::with_cargo_bin(fx.dir.join("no_such_cargo").display().to_string())
        .verify(&[fx.edit_set()]);
    assert_refused(
        &report,
        &fx,
        |e| e.starts_with(CARGO_SPAWN_FAIL_PREFIX),
        "spawn_failure",
        "arm binary-missing",
    );
    assert!(
        !report.baseline_clean,
        "refused at the baseline: {report:?}"
    );
}

/// Arm 2 — garbage-stdout SUCCESS (the fail-closed tightening; before
/// plan 329 P2 this read as a clean pass KEEPING the edit): the fake
/// cargo echoes non-JSON lines and exits 0. The zero-JSON success must
/// refuse with the new message.
#[test]
#[cfg(unix)]
fn arm_garbage_stdout_success_refuses_and_restores() {
    let fx = Fixture::new("garbok");
    let marker = fx.dir.join("baseline_done");
    let body = baseline_then_check(
        &marker,
        &passing_baseline_arm(&marker),
        "echo 'not json'; exit 0",
    );
    let script = fake_cargo(&fx.dir, "fake_cargo_garbage_ok", &body);
    let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[fx.edit_set()]);
    assert_refused(
        &report,
        &fx,
        |e| e.contains("produced no JSON output") && e.contains("exit ok"),
        "cargo_refusal",
        "arm garbage-stdout-success",
    );
    assert!(report.baseline_clean, "baseline passed, loop-stage refusal");
}

/// Arm 3 — garbage-stdout NON-ZERO: the enriched cargo-refusal path
/// (stderr surfaced), NOT the zero-JSON message — the two refusal
/// classes stay distinguishable.
#[test]
#[cfg(unix)]
fn arm_garbage_stdout_nonzero_refuses_with_enriched_message() {
    let fx = Fixture::new("garberr");
    let marker = fx.dir.join("baseline_done");
    let body = baseline_then_check(
        &marker,
        &passing_baseline_arm(&marker),
        "echo 'boom: manifest parse failure' >&2; echo 'not json'; exit 1",
    );
    let script = fake_cargo(&fx.dir, "fake_cargo_garbage_err", &body);
    let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[fx.edit_set()]);
    assert_refused(
        &report,
        &fx,
        |e| e.contains("failed to run in") && e.contains("boom: manifest parse failure"),
        "cargo_refusal",
        "arm garbage-stdout-nonzero",
    );
    let err = report.error.as_deref().unwrap();
    assert!(
        !err.contains("produced no JSON output"),
        "non-zero + no JSON is the enriched cargo refusal, not the zero-JSON class: {err}"
    );
}

/// Arm 4 — signal-kill: the fake cargo emits one artifact JSON line,
/// then its own `kill -9 $$` (the mid-check-death shape: output
/// partially flushed, exit non-zero) → the Incomplete verdict path,
/// now counted (`incomplete_check == 1` — the counter the old kill-path
/// regression test could not assert).
#[test]
#[cfg(unix)]
fn arm_signal_kill_refuses_incomplete_and_restores() {
    let fx = Fixture::new("kill9");
    let marker = fx.dir.join("baseline_done");
    let body = baseline_then_check(
        &marker,
        &passing_baseline_arm(&marker),
        &format!("{ARTIFACT}; kill -9 $$"),
    );
    let script = fake_cargo(&fx.dir, "fake_cargo_kill", &body);
    let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[fx.edit_set()]);
    assert_refused(
        &report,
        &fx,
        |e| e.contains("did not complete"),
        "incomplete_check",
        "arm signal-kill",
    );
    assert!(report.baseline_clean, "{report:?}");
}

/// Arm 5 — empty-output SUCCESS: exits 0 printing nothing at all → the
/// zero-JSON tightening refuses (empty output is the same untrustworthy
/// class as garbage).
#[test]
#[cfg(unix)]
fn arm_empty_output_success_refuses_and_restores() {
    let fx = Fixture::new("emptyok");
    let marker = fx.dir.join("baseline_done");
    let body = baseline_then_check(&marker, &passing_baseline_arm(&marker), "exit 0");
    let script = fake_cargo(&fx.dir, "fake_cargo_silent_ok", &body);
    let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[fx.edit_set()]);
    assert_refused(
        &report,
        &fx,
        |e| e.contains("produced no JSON output") && e.contains("exit ok"),
        "cargo_refusal",
        "arm empty-output-success",
    );
}

/// Arm 6 — permission-denied: the fake cargo is written WITHOUT exec
/// permission → the spawn itself fails (os error 13) → spawn_failure.
#[test]
#[cfg(unix)]
fn arm_permission_denied_refuses_spawn_failure() {
    use std::os::unix::fs::PermissionsExt;

    let fx = Fixture::new("noexec");
    let script = fx.dir.join("fake_cargo_noexec.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o644)).unwrap();

    let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[fx.edit_set()]);
    assert_refused(
        &report,
        &fx,
        |e| e.starts_with(CARGO_SPAWN_FAIL_PREFIX) && e.contains("Permission denied"),
        "spawn_failure",
        "arm permission-denied",
    );
}

/// Arm 7a — CheckRunner level, garbage-stdout success: `run_check`
/// itself refuses (unit-level; no fixture crate — the fake cargo ignores
/// the package dir).
#[test]
#[cfg(unix)]
fn checkrunner_refuses_garbage_stdout_success() {
    let scratch = Scratch::new("garbok");
    let script = fake_cargo(&scratch.0, "fake_cargo", "echo 'not json'; exit 0");
    let err = CheckRunner::new()
        .with_cargo_bin(script.display().to_string())
        .run_check(&scratch.0)
        .expect_err("zero-JSON success must refuse");
    assert!(err.contains("produced no JSON output"), "{err}");
    assert!(err.contains("exit ok"), "{err}");
}

/// Arm 7b — CheckRunner level, empty-output success: exits 0 printing
/// nothing → the same zero-JSON refusal.
#[test]
#[cfg(unix)]
fn checkrunner_refuses_empty_output_success() {
    let scratch = Scratch::new("emptyok");
    let script = fake_cargo(&scratch.0, "fake_cargo", "exit 0");
    let err = CheckRunner::new()
        .with_cargo_bin(script.display().to_string())
        .run_check(&scratch.0)
        .expect_err("empty-output success must refuse");
    assert!(err.contains("produced no JSON output"), "{err}");
}

/// Arm 7c — CheckRunner level, binary-missing: the spawn error carries
/// the pinned `CARGO_SPAWN_FAIL_PREFIX` (the classification anchor).
#[test]
fn checkrunner_refuses_missing_binary_with_pinned_prefix() {
    let scratch = Scratch::new("binmiss");
    let err = CheckRunner::new()
        .with_cargo_bin(scratch.0.join("no_such_cargo").display().to_string())
        .run_check(&scratch.0)
        .expect_err("a missing binary must refuse");
    assert!(err.starts_with(CARGO_SPAWN_FAIL_PREFIX), "{err}");
}

/// MUTATION G1 — the two-sided completion-sentinel contract. This is the
/// "keep-the-edit-anyway" mutant of arms 2/4/5: whatever the injected
/// failure was, the mutant tries to read as a pass with exit 0 + one
/// compiler-artifact JSON line. The sentinel must ACCEPT that shape —
/// it is a COMPLETE pass (a real clean check) — so this arm documents
/// the exact shape that must NOT refuse, while the refusal arms prove
/// everything ambiguous refuses.
#[test]
#[cfg(unix)]
fn completion_sentinel_accepts_a_complete_pass() {
    let fx = Fixture::new("sentinel");
    let marker = fx.dir.join("baseline_done");
    let body = baseline_then_check(
        &marker,
        &passing_baseline_arm(&marker),
        &format!("{ARTIFACT}; exit 0"),
    );
    let script = fake_cargo(&fx.dir, "fake_cargo_mutant_pass", &body);
    let report = FixVerifier::with_cargo_bin(script.display().to_string()).verify(&[fx.edit_set()]);

    assert!(report.ran, "{report:?}");
    assert!(report.baseline_clean, "{report:?}");
    assert!(
        report.error.is_none(),
        "a complete pass must not refuse: {report:?}"
    );
    assert!(report.ended_clean, "{report:?}");
    assert_eq!(report.kept_edits, 1, "the edit is kept as verified");
    assert_eq!(report.kept_files, 1);
    assert_eq!(
        report.refusals,
        RefusalTally::default(),
        "no refusal class fired on a complete pass: {report:?}"
    );
    assert_eq!(fx.lib_on_disk(), fx.fixed(), "the kept edit is on disk");
}

/// The roll-up format contract: fixed field order, only nonzero classes,
/// silent-when-zero, and field-wise `add` for the run aggregate.
#[test]
fn refusal_tally_rollup_is_fixed_order_and_additive() {
    let mut t = RefusalTally::default();
    assert_eq!(t, RefusalTally::default());
    assert_eq!(t.rollup_line(), "");
    t.spawn_failure = 1;
    t.incomplete_check = 2;
    assert_eq!(
        t.rollup_line(),
        "verify refusals: spawn_failure 1 · incomplete_check 2"
    );
    let mut run = RefusalTally::default();
    run.add(&t);
    run.add(&t);
    assert_eq!(
        run.rollup_line(),
        "verify refusals: spawn_failure 2 · incomplete_check 4"
    );
    run.no_manifest = 1;
    assert_eq!(
        run.rollup_line(),
        "verify refusals: spawn_failure 2 · incomplete_check 4 · no_manifest 1"
    );
}

// ── i250 cfg-gate escalation ────────────────────────────────────────────

/// The escalated package's checks carry `--all-features` — baseline AND
/// rounds. The fake cargo logs its args; the fixture declares the feature
/// so the arming story is real even though the fake cargo decides the
/// verdicts.
#[test]
#[cfg(unix)]
fn arm_cfg_escalation_checks_carry_all_features() {
    let fx = Fixture::new_gated("esclog");
    let log = fx.dir.join("args.log");
    let marker = fx.dir.join("baseline_done");
    let body = format!(
        "echo \"$@\" >> \"{}\"\nif [ -f \"{}\" ]; then {ARTIFACT}; exit 0; fi\ntouch \"{}\"; {ARTIFACT}; exit 0\n",
        log.display(),
        marker.display(),
        marker.display()
    );
    let script = fake_cargo(&fx.dir, "fake_cargo_esc", &body);
    let pkgs = std::collections::HashSet::from([fx.dir.clone()]);
    let report = FixVerifier::with_cargo_bin(script.display().to_string())
        .with_escalated_pkgs(pkgs)
        .verify(&[fx.edit_set_gated()]);
    assert!(report.ran && report.baseline_clean, "{report:?}");
    assert_eq!(report.kept_edits, 1, "{report:?}");
    assert_eq!(report.escalated_pkgs, vec![fx.dir.clone()], "{report:?}");
    assert!(report.escalation_fallbacks.is_empty(), "{report:?}");
    let logged = std::fs::read_to_string(&log).unwrap();
    let lines: Vec<&str> = logged.lines().collect();
    assert!(
        lines.len() >= 2,
        "baseline + at least one round expected: {logged}"
    );
    assert!(
        lines.iter().all(|l| l.contains("--all-features")),
        "every escalated check carries --all-features: {logged}"
    );
}

/// A broken escalated baseline (pre-existing all-features breakage — the
/// FAKE cargo fails only when invoked WITH `--all-features` before the
/// marker exists, i.e. the baseline phase) falls back to the default
/// posture mid-verify: the package re-checks clean at default, the edit
/// lands, the fallback is disclosed, and the later rounds never carry
/// `--all-features` again.
#[test]
#[cfg(unix)]
fn arm_cfg_escalation_falls_back_when_all_features_baseline_broken() {
    let fx = Fixture::new_gated("escfb");
    let log = fx.dir.join("args.log");
    let marker = fx.dir.join("baseline_done");
    // Baseline phase + escalated args → one error diagnostic + exit 1
    // (Errors verdict — not clean, so the fallback fires); everything
    // else → artifact JSON + exit 0.
    let body = format!(
        "echo \"$@\" >> \"{}\"\ncase \"$*\" in *--all-features*) if [ ! -f \"{}\" ]; then echo '{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"error\",\"spans\":[{{\"file_name\":\"src/lib.rs\",\"line_start\":7,\"line_end\":7}}],\"children\":[]}}}}'; exit 1; fi ;; esac\nif [ -f \"{}\" ]; then {ARTIFACT}; exit 0; fi\ntouch \"{}\"; {ARTIFACT}; exit 0\n",
        log.display(),
        marker.display(),
        marker.display(),
        marker.display()
    );
    let script = fake_cargo(&fx.dir, "fake_cargo_escfb", &body);
    let pkgs = std::collections::HashSet::from([fx.dir.clone()]);
    let report = FixVerifier::with_cargo_bin(script.display().to_string())
        .with_escalated_pkgs(pkgs)
        .verify(&[fx.edit_set_gated()]);
    assert!(report.ran && report.baseline_clean, "{report:?}");
    assert_eq!(
        report.kept_edits, 1,
        "the edit verifies at the default posture: {report:?}"
    );
    assert!(
        report.escalated_pkgs.is_empty(),
        "the package fell back: {report:?}"
    );
    assert_eq!(
        report.escalation_fallbacks,
        vec![fx.dir.clone()],
        "{report:?}"
    );
    let logged = std::fs::read_to_string(&log).unwrap();
    let lines: Vec<&str> = logged.lines().collect();
    assert!(
        lines.len() >= 3,
        "escalated baseline + default baseline + round: {logged}"
    );
    assert!(
        lines[0].contains("--all-features"),
        "the FIRST (escalated) baseline carries --all-features: {logged}"
    );
    assert!(
        lines[1..].iter().all(|l| !l.contains("--all-features")),
        "after the fallback no check carries --all-features: {logged}"
    );
    // Three checks total: the escalated baseline, its default re-check,
    // and the post-edit round.
    assert_eq!(report.n_checks, 3, "{report:?}");
}

/// Checking the consumer alone builds its path dependency without cfg(test).
/// The verifier must check both owners and restore only the bad dependency edit.
#[test]
fn sibling_test_only_failure_reverts_without_losing_consumer_edit() {
    let consumer = Fixture::new("consumer299");
    let mut dependency = Fixture::new("dependency299");
    let manifest = consumer.dir.join("Cargo.toml");
    let original = std::fs::read_to_string(&manifest).unwrap();
    let sibling = dependency.dir.file_name().unwrap().to_str().unwrap();
    std::fs::write(
        manifest,
        format!(
            "{}\n[dependencies]\nfvfx_matrix = {{ path = '../{sibling}' }}\n",
            original.replace("fvfx_matrix", "fvfx_consumer")
        ),
    )
    .unwrap();
    dependency.original = concat!(
        "#[cfg(test)]\n",
        "fn encode<T>(_: &T) {}\n",
        "#[test]\n",
        "fn empty() { encode::<Vec<u8>>(&vec![]); }\n"
    )
    .to_owned();
    std::fs::write(&dependency.lib, &dependency.original).unwrap();
    let bad = FileEditSet {
        path: dependency.lib.clone(),
        original: dependency.original.clone(),
        fixed: dependency.original.replace("&vec![]", "&[]"),
        edits: vec![edit("useless_vec", 4, "&[]", "&vec![]")],
    };
    let report = FixVerifier::new().verify(&[consumer.edit_set(), bad]);
    assert!(report.baseline_clean && report.ended_clean, "{report:?}");
    assert_eq!(report.kept_edits, 1, "{report:?}");
    assert_eq!(report.reverted.len(), 1, "{report:?}");
    assert_eq!(report.reverted[0].rule_id, "useless_vec");
    assert_eq!(dependency.lib_on_disk(), dependency.original);
    assert_eq!(consumer.lib_on_disk(), consumer.fixed());
}

#[test]
fn parent_feature_gate_reverts_test_only_vec_substitution() {
    use riir_refine::fix_verify::cfg_gate_escalation_packages;

    let fixture = Fixture::new("parent299");
    let manifest = fixture.dir.join("Cargo.toml");
    let package = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(
        &manifest,
        format!("{package}\n[features]\ncoexplain_pruner = []\n"),
    )
    .unwrap();
    let child = fixture.lib.with_file_name("editable_constraint.rs");
    let original = concat!(
        "#[cfg(test)]\n",
        "fn encode<T>(_: &T) {}\n",
        "#[test]\n",
        "fn empty() { encode::<Vec<u8>>(&vec![]); }\n"
    );
    std::fs::write(&child, original).unwrap();
    let files = [FileEditSet {
        path: child.clone(),
        original: original.to_owned(),
        fixed: original.replace("&vec![]", "&[]"),
        edits: vec![edit("useless_vec", 4, "&[]", "&vec![]")],
    }];
    std::fs::write(&fixture.lib, "mod editable_constraint;\n").unwrap();
    assert!(cfg_gate_escalation_packages(&files).is_empty());
    std::fs::write(
        &fixture.lib,
        "#[cfg(feature = \"coexplain_pruner\")]\nmod editable_constraint;\n",
    )
    .unwrap();
    let packages = cfg_gate_escalation_packages(&files);
    assert_eq!(packages.len(), 1);
    let report = FixVerifier::new()
        .with_escalated_pkgs(packages)
        .verify(&files);
    assert!(report.baseline_clean && report.ended_clean, "{report:?}");
    assert_eq!(report.escalated_pkgs.len(), 1, "{report:?}");
    assert_eq!(report.reverted.len(), 1, "{report:?}");
    assert_eq!(std::fs::read_to_string(child).unwrap(), original);
}
