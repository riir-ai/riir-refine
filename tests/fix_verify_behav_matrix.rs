//! Plan 462 T2.6 — the behavioral leg's failure-matrix rows, in the
//! `fix_verify_failure_matrix.rs` posture (the fake-cargo refusal contract,
//! the pid-suffixed fixture, drop-removed scratch).
//!
//! This is its OWN test binary (a separate PROCESS from the compile-gate
//! matrix) on purpose: the arms own the `RIIR_REFINE_BEHAV_VERIFY` /
//! `RIIR_REFINE_BEHAV_MAX_PER_RUN` env latch, and env is process-wide — the
//! sibling matrix's parallel arms must never see the leg armed mid-run. All
//! env-owning arms live in ONE test fn (sequential body); the G3 identity
//! arm runs LAST, after the env is removed.
//!
//! The fake cargo passes every round, so the verify loop reaches the clean
//! break — the only place the behavioral leg runs. The driver behind the
//! leg spawns REAL rustc (dependency-free fixture modules only).

#![cfg(feature = "fix_verify")]

use std::path::{Path, PathBuf};

use riir_refine::fix_verify::{EditAtLine, FileEditSet, FixVerifier};

/// A fixture crate whose `src/lib.rs` holds `original`, plus the armed
/// two-fn shape for the budget arm. Removed on drop.
struct Fixture {
    dir: PathBuf,
    lib: PathBuf,
    original: String,
}

impl Fixture {
    fn new(tag: &str, original: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("behav_matrix_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let src_dir = dir.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"behav_matrix\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             [lib]\npath = \"src/lib.rs\"\n",
        )
        .unwrap();
        let lib = src_dir.join("lib.rs");
        std::fs::write(&lib, original).unwrap();
        Self {
            dir,
            lib,
            original: original.to_string(),
        }
    }

    fn edit_set(&self, edits: Vec<EditAtLine>, fixed: &str) -> FileEditSet {
        FileEditSet {
            path: self.lib.clone(),
            original: self.original.clone(),
            fixed: fixed.to_string(),
            edits,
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

fn edit(rule: &str, line: usize, replacement: &str, restore: &str) -> EditAtLine {
    EditAtLine {
        rule_id: rule.to_string(),
        final_line: line,
        replacement: replacement.to_string(),
        restore: restore.to_string(),
        rejected: Vec::new(),
    }
}

/// Fake cargo that passes the baseline AND every round (artifact JSON +
/// exit 0 — the completion sentinel's trusted shape).
fn passing_cargo(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let script = dir.join("passing_cargo.sh");
    std::fs::write(
        &script,
        "#!/bin/sh\necho '{\"reason\":\"compiler-artifact\",\"package_id\":\"behav_matrix\"}'\nexit 0\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// Every env-owning arm in ONE body: env is process-wide and the harness
/// runs test fns in parallel threads.
#[test]
#[cfg(unix)]
fn behavioral_leg_matrix() {
    // ── Arm 1: a fix that compiles but computes differently is REVERTED ──
    std::env::set_var("RIIR_REFINE_BEHAV_VERIFY", "1");
    {
        let fx = Fixture::new("divergent", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    2\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report = verifier.verify(&[fx.edit_set(vec![edit("some-rule", 2, "2", "1")], &fixed)]);
        assert!(report.ran);
        assert!(
            report.ended_clean,
            "the final (reverted) state is clean: {report:?}"
        );
        assert_eq!(
            report.kept_edits, 0,
            "a divergent fix is never kept: {report:?}"
        );
        let behav_reverts: Vec<_> = report.reverted.iter().filter(|r| r.behavioral).collect();
        assert_eq!(behav_reverts.len(), 1, "{report:?}");
        let cx = behav_reverts[0]
            .counterexample
            .as_ref()
            .expect("counterexample carried");
        assert_eq!(cx.original, "1");
        assert_eq!(cx.candidate, "2");
        assert!(
            !cx.battery_digest.is_empty(),
            "the battery digest rides the record"
        );
        assert_eq!(
            fx.lib_on_disk(),
            fx.original,
            "the divergent fix is off disk"
        );
        assert_eq!(report.behav_scored, 1);
        assert_eq!(report.behav_divergent_reverted, 1);
        assert_eq!(report.behav_kept_equivalent.len(), 0);
        assert!(report.behav_wall_ms > 0, "the driver cost is disclosed");
    }

    // ── Arm 2: an equivalent fix is KEPT and stamped equivalent ─────────
    {
        let fx = Fixture::new("equivalent", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    1 + 0\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report =
            verifier.verify(&[fx.edit_set(vec![edit("some-rule", 2, "1 + 0", "1")], &fixed)]);
        assert!(report.ended_clean, "{report:?}");
        assert_eq!(
            report.kept_edits, 1,
            "an equivalent fix stays kept: {report:?}"
        );
        assert!(report.reverted.is_empty(), "{report:?}");
        assert_eq!(report.behav_scored, 1);
        assert_eq!(report.behav_divergent_reverted, 0);
        assert_eq!(
            report.behav_kept_equivalent,
            vec![(fx.lib.clone(), 2)],
            "the stamp join carries the kept site"
        );
        assert_eq!(fx.lib_on_disk(), fixed, "the equivalent fix is on disk");
    }

    // ── Arm 3: the budget — the second scored fn is a loud disclosed skip ──
    std::env::set_var("RIIR_REFINE_BEHAV_MAX_PER_RUN", "1");
    {
        let original = "pub fn a() -> usize {\n    1\n}\n\npub fn b() -> usize {\n    2\n}\n";
        let fx = Fixture::new("budget", original);
        let fixed = original
            .replace("    1\n", "    1 + 0\n")
            .replace("    2\n", "    2 + 0\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report = verifier.verify(&[fx.edit_set(
            vec![
                edit("rule-a", 2, "1 + 0", "1"),
                edit("rule-b", 6, "2 + 0", "2"),
            ],
            &fixed,
        )]);
        assert!(report.ended_clean, "{report:?}");
        assert_eq!(
            report.behav_scored, 1,
            "the budget caps scoring: {report:?}"
        );
        assert_eq!(report.behav_budget_skipped, 1, "{report:?}");
        assert_eq!(report.behav_kept_equivalent.len(), 1);
        assert_eq!(
            report.kept_edits, 2,
            "an UNSCORED edit is never reverted: {report:?}"
        );
        assert!(report.reverted.is_empty());
    }
    std::env::remove_var("RIIR_REFINE_BEHAV_MAX_PER_RUN");

    // ── Arm 4: an unreachable target fn is UNSCORED, never a pass ────────
    {
        // The edit line sits inside a nested mod — no TOP-LEVEL fn covers
        // it, the driver cannot reach it, the leg discloses `unscored` and
        // the edit keeps its compile-gate verdict.
        let original = "mod inner {\n    pub fn deep() -> usize {\n        1\n    }\n}\n";
        let fx = Fixture::new("nested", original);
        let fixed = original.replace("        1\n", "        1 + 0\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report =
            verifier.verify(&[fx.edit_set(vec![edit("rule-nested", 3, "1 + 0", "1")], &fixed)]);
        assert!(report.ended_clean, "{report:?}");
        assert_eq!(report.behav_scored, 1);
        assert_eq!(report.behav_unscored, 1, "{report:?}");
        assert_eq!(
            report.behav_unscored_reasons.get("no-comparable-fn"),
            Some(&1),
            "{report:?}"
        );
        assert_eq!(report.kept_edits, 1, "unscored never reverts");
    }

    // ── Arm 5 (G3): the env UNSET keeps the boot byte-identical ─────────
    std::env::remove_var("RIIR_REFINE_BEHAV_VERIFY");
    {
        let fx = Fixture::new("disarmed", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    2\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report = verifier.verify(&[fx.edit_set(vec![edit("some-rule", 2, "2", "1")], &fixed)]);
        assert!(report.ended_clean, "{report:?}");
        assert_eq!(
            report.kept_edits, 1,
            "disarmed: the compile gate alone: {report:?}"
        );
        assert_eq!(
            (
                report.behav_scored,
                report.behav_unscored,
                report.behav_divergent_reverted
            ),
            (0, 0, 0),
            "disarmed: every behavioral counter reads zero"
        );
        assert!(report.behav_kept_equivalent.is_empty());
        assert!(
            report.behav_wall_ms == 0,
            "disarmed: no driver cost disclosed"
        );
        assert!(riir_refine::fix_verify::render_behav_audit(&report).is_empty());
        assert_eq!(fx.lib_on_disk(), fixed);
    }

    // ── Arm 6: the audit line renders the pinned shape when armed ────────
    std::env::set_var("RIIR_REFINE_BEHAV_VERIFY", "1");
    {
        let fx = Fixture::new("audit", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    2\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report = verifier.verify(&[fx.edit_set(vec![edit("some-rule", 2, "2", "1")], &fixed)]);
        let audit = riir_refine::fix_verify::render_behav_audit(&report);
        assert!(
            audit.starts_with("behav audit: scored 1 (equivalent-kept 0, divergent-reverted 1)"),
            "pinned audit shape: {audit}"
        );
        assert!(audit.contains("unscored 0"), "{audit}");
        assert!(audit.contains("scored-fraction 100%"), "{audit}");
        assert!(audit.contains("driver wall"), "{audit}");
    }

    // ── Arm 6b: the scored-fraction false-green hole (the Bench-NNN cell's
    // exact shape) — 1 attempt whose fn resolution failed must read 0%,
    // never 50%: unscored is a SUBSET of scored, so the old
    // scored/(scored+unscored) formula counted the same edit on both sides
    // and a fully-unresolved run printed a pass-shaped fraction ──
    std::env::set_var("RIIR_REFINE_BEHAV_VERIFY", "1");
    {
        use riir_refine::fix_verify::VerifyReport;
        let report = VerifyReport {
            behav_scored: 1,
            behav_unscored: 1,
            behav_unscored_reasons: std::iter::once(("no-comparable-fn".to_string(), 1)).collect(),
            ..VerifyReport::default()
        };
        let audit = riir_refine::fix_verify::render_behav_audit(&report);
        assert!(
            audit.contains("scored-fraction 0%"),
            "a fully-unresolved run reads 0% (the G2.5 floor MISS is visible), got: {audit}"
        );
        // and a mixed population: 4 attempts, 1 resolution failure → 75%
        let report = VerifyReport {
            behav_scored: 4,
            behav_unscored: 1,
            ..VerifyReport::default()
        };
        let audit = riir_refine::fix_verify::render_behav_audit(&report);
        assert!(audit.contains("scored-fraction 75%"), "{audit}");
    }

    // ── Arm 7 (T5.1 G5): the intake flywheel — one row per (rule, site,
    // battery), idempotent per site, two sites = two rows ────────────────
    {
        let fx = Fixture::new("intake", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    2\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report =
            verifier.verify(&[fx.edit_set(vec![edit("rule-intake", 2, "2", "1")], &fixed)]);
        let behav_reverts: Vec<_> = report.reverted.iter().filter(|r| r.behavioral).collect();
        assert_eq!(behav_reverts.len(), 1, "{report:?}");
        let cx = behav_reverts[0]
            .counterexample
            .as_ref()
            .expect("divergent revert carries its counterexample");
        // The bin helper's construction: `post` = the original with ONLY the
        // reverted edit spliced (the state the leg scored and reverted FROM).
        let off = fx.original.find("1").expect("restore text present");
        let mut post = fx.original.clone();
        post.replace_range(off..off + 1, "2");

        let root = std::env::temp_dir().join(format!("behav_intake_root_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Arm A: first emit creates; an identical re-emit is skipped — the
        // same divergence re-run queues nothing (one row, never two).
        let (row1, created) = riir_refine::behav_intake::emit_divergence_row(
            &root,
            "rule-intake",
            &fx.lib,
            &fx.original,
            &post,
            cx,
        )
        .unwrap();
        assert!(created, "first emit writes the row");
        assert!(row1.exists());
        let (_, recreated) = riir_refine::behav_intake::emit_divergence_row(
            &root,
            "rule-intake",
            &fx.lib,
            &fx.original,
            &post,
            cx,
        )
        .unwrap();
        assert!(!recreated, "idempotent per site");
        let dir = riir_refine::behav_intake::events_dir(&root);
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            1,
            "one divergence = one row"
        );

        // Arm B: the same rule + counterexample at a DIFFERENT site — the
        // site joins the key, so this is a SECOND row (the grouping digest
        // is equal, the idempotency keys are not).
        let fx2 = Fixture::new("intake-b", "pub fn existing() -> usize {\n    1\n}\n");
        let (_, created2) = riir_refine::behav_intake::emit_divergence_row(
            &root,
            "rule-intake",
            &fx2.lib,
            &fx2.original,
            &post,
            cx,
        )
        .unwrap();
        assert!(created2, "a different site starts a fresh row");
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            2,
            "two sites = two rows, never merged"
        );
        let key1 = riir_refine::behav_intake::divergence_key(
            "rule-intake",
            &fx.lib,
            &fx.original,
            &post,
            &cx.battery_digest,
        );
        let key2 = riir_refine::behav_intake::divergence_key(
            "rule-intake",
            &fx2.lib,
            &fx2.original,
            &post,
            &cx.battery_digest,
        );
        assert_ne!(key1, key2, "the site joins the idempotency key");
        assert_eq!(
            riir_refine::behav_intake::counterexample_digest(cx),
            riir_refine::behav_intake::counterexample_digest(cx),
            "the grouping digest is cx-stable across sites"
        );

        // The outcome lifecycle: `reverted` → `steer-corrected`, once — a
        // second transition is refused (terminal rows never re-move).
        let moved = riir_refine::behav_intake::record_outcome(
            &root,
            &key1[..12],
            "rule-intake",
            "steer-corrected",
        )
        .unwrap();
        assert!(moved);
        let moved_again = riir_refine::behav_intake::record_outcome(
            &root,
            &key1[..12],
            "rule-intake",
            "steer-refused",
        )
        .unwrap();
        assert!(!moved_again, "terminal rows never re-transition");
        let section = riir_refine::behav_intake::misses_section(&root, None).expect("rows queued");
        assert!(section.contains("2 queued divergence row(s)"), "{section}");
        assert!(section.contains("1 reverted"), "{section}");
        assert!(section.contains("1 steer-corrected"), "{section}");
        let _ = std::fs::remove_dir_all(&root);
    }

    // ── Arm 8 (T5.2): the replay harness — the recorded divergence
    // REPRODUCES: a fresh check() over the recorded (pre, post) states
    // returns Divergent with fields byte-equal to the record, digest
    // included; a corrupted digest reads as a mismatch (the pin is live) ─
    {
        let fx = Fixture::new("replay", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    2\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report =
            verifier.verify(&[fx.edit_set(vec![edit("rule-replay", 2, "2", "1")], &fixed)]);
        let behav_reverts: Vec<_> = report.reverted.iter().filter(|r| r.behavioral).collect();
        assert_eq!(behav_reverts.len(), 1, "{report:?}");
        let cx = behav_reverts[0]
            .counterexample
            .as_ref()
            .expect("cx carried");
        let off = fx.original.find("1").expect("restore text present");
        let mut post = fx.original.clone();
        post.replace_range(off..off + 1, "2");

        use riir_refine::behavioural_equivalence::{Verdict, check};
        let replay = check(&fx.original, &post, "existing", 64, &fx.dir);
        let Verdict::Divergent {
            input,
            original: orig_out,
            candidate: cand_out,
            battery_digest,
        } = &replay
        else {
            panic!("the recorded divergence must REPRODUCE, got {replay:?}");
        };
        assert_eq!(input, &cx.input, "input reproduces");
        assert_eq!(orig_out, &cx.original, "original output reproduces");
        assert_eq!(cand_out, &cx.candidate, "candidate output reproduces");
        assert_eq!(
            battery_digest, &cx.battery_digest,
            "the battery digest is stable across replays"
        );

        // Falsifier: corrupt the recorded digest and the equality the pin
        // asserts no longer holds — a stale/edited row cannot pass as
        // reproduced.
        let mut bad = cx.clone();
        bad.battery_digest = format!(
            "{}{}",
            &cx.battery_digest[..63],
            if cx.battery_digest.ends_with('0') {
                "1"
            } else {
                "0"
            }
        );
        assert_ne!(bad, *cx, "the corruption is real");
        let Verdict::Divergent {
            battery_digest: live,
            ..
        } = &replay
        else {
            unreachable!()
        };
        assert_ne!(*live, bad.battery_digest, "a corrupted digest mismatches");
    }

    // ── Arm 9 (T5.2 UNSEEN): an equivalent run reverts nothing — the
    // replay set is EMPTY (never read as a pass) ────────────────────────
    {
        let fx = Fixture::new("unseen", "pub fn existing() -> usize {\n    1\n}\n");
        let fixed = fx.original.replace("    1\n", "    1 + 0\n");
        let verifier = FixVerifier::with_cargo_bin(passing_cargo(&fx.dir).display().to_string());
        let report =
            verifier.verify(&[fx.edit_set(vec![edit("rule-unseen", 2, "1 + 0", "1")], &fixed)]);
        assert!(report.reverted.is_empty(), "{report:?}");
        let replay_rows: Vec<_> = report.reverted.iter().filter(|r| r.behavioral).collect();
        assert!(
            replay_rows.is_empty(),
            "UNSEEN: an equivalent run's replay set is empty"
        );
    }

    // ── Arm 10 (T5.3): the per-rule divergence readout (report-only;
    // BTreeMap order, scored = any verdict, divergent = the divergent rows,
    // unscored rows sit outside the readout) ────────────────────────────
    #[cfg(feature = "adoption_gate")]
    {
        use riir_refine::adoption_gate::{OutcomeRow, divergence_readout};
        let mk = |tag: &str, behav: Option<&str>| OutcomeRow {
            v: riir_refine::adoption_gate::OUTCOME_ROW_VERSION,
            tag: tag.to_string(),
            accepted: true,
            digest_hex: "ab".repeat(32),
            build: None,
            oracle_quiet: None,
            behav: behav.map(str::to_string),
        };
        let rows = vec![
            mk("r-a", Some("divergent")),
            mk("r-a", Some("equivalent")),
            mk("r-a", Some("divergent")),
            mk("r-b", Some("equivalent")),
            mk("r-c", None),
        ];
        assert_eq!(
            divergence_readout(&rows),
            vec![
                ("r-a".to_string(), 2usize, 3usize),
                ("r-b".to_string(), 0usize, 1usize),
            ],
            "per-tag (divergent, scored), BTreeMap order, unscored excluded"
        );
    }
    std::env::remove_var("RIIR_REFINE_BEHAV_VERIFY");
}

/// The two-sided guard the compile-gate matrix carries: a run the leg never
/// touched renders NOTHING (silent-when-zero, the G3 disclosure law) —
/// pinned on a synthetic report so this file stays runnable without cargo.
#[test]
fn behav_audit_is_silent_when_the_leg_never_scored() {
    let report = riir_refine::fix_verify::VerifyReport::default();
    assert!(riir_refine::fix_verify::render_behav_audit(&report).is_empty());
}
