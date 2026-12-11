//! Issue 270 T-A + T-B — the REAL-driver gate over the new corpus strata.
//!
//! The playbook unit tests prove the proposal logic on captured shapes;
//! THIS gate proves the whole chain end to end: each generated case is
//! materialized into its own scaffold crate, the isolated
//! [`CompileDriver`] runs in write mode over it (real `cargo check
//! --all-targets --message-format=json`), and the gate asserts
//!
//! 1. the declared code is AMONG the pre-fix diagnostics (the mutant is
//!    real — the floor harness's declared-code integrity check, mirrored),
//! 2. the driver's loop ends CLEAN (every fix proposed by the new
//!    playbooks was kept and the crate compiles),
//! 3. the ground-truth behavior test passes post-fix (the fix preserved
//!    semantics — `cargo test` on the scaffold).
//!
//! Runs the corpus's `E0425` + `unfulfilled_lint_expectations` slices
//! only — the pre-existing families are the floor example's lane. This is
//! the fixture lane's "standalone-compiled AND executed" equivalent for
//! the compile domain: the generated sources compile with real cargo at
//! both postures (debug via the caller's profile, release via
//! `cargo test --release -p riir-refine --test rustc_errors_playbooks_i270`).

#[cfg(feature = "rustc_errors")]
mod i270 {
    use std::path::PathBuf;

    use riir_refine::domains::rustc_errors::corpus_gen::generate_corpus;
    use riir_refine::domains::rustc_errors::driver::CompileDriver;
    use riir_refine::domains::rustc_errors::playbooks::Playbooks;

    /// The two codes this gate covers.
    const NEW_CODES: [&str; 2] = ["E0425", "unfulfilled_lint_expectations"];

    fn new_slice() -> Vec<(String, String, String)> {
        generate_corpus()
            .into_iter()
            .filter(|c| NEW_CODES.contains(&c.expect_code))
            .map(|c| (c.name, c.seed, c.broken))
            .collect()
    }

    /// Materialize one case into its own scaffold crate under `root`.
    fn scaffold(root: &std::path::Path, name: &str, broken: &str) -> PathBuf {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join("src")).expect("scaffold src dir");
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = 'scaffold'\nversion = '0.1.0'\nedition = '2021'\n",
        )
        .expect("scaffold manifest");
        std::fs::write(dir.join("src").join("lib.rs"), broken).expect("scaffold lib");
        dir
    }

    #[test]
    fn i270_driver_fixes_every_new_corpus_case() {
        let slice = new_slice();
        assert!(
            slice.len() >= 40,
            "issue 270 strata went thin: {} cases",
            slice.len()
        );
        let root = std::env::temp_dir().join(format!("i270_gate_{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("gate root");
        let playbooks = Playbooks::production();
        let driver = CompileDriver::isolated().with_max_iters(4);
        let mut failures: Vec<String> = Vec::new();
        for (name, _seed, broken) in &slice {
            let dir = scaffold(&root, name, broken);
            let report = driver.run(&[dir.join("src").join("lib.rs")], &playbooks, true);
            if !report.ran {
                failures.push(format!("{name}: driver never ran: {:?}", report.error));
                continue;
            }
            if !report.clean {
                failures.push(format!(
                    "{name}: loop did not end clean (applied={:?} reverted={:?} error={:?})",
                    report.applied, report.reverted, report.error
                ));
                continue;
            }
            // Semantics: the behavior test passes on the FIXED scaffold.
            let t = std::process::Command::new("cargo")
                .arg("test")
                .arg("--quiet")
                .current_dir(&dir)
                .env("CARGO_TARGET_DIR", root.join("target"))
                .output();
            match t {
                Ok(o) if o.status.success() => {}
                Ok(o) => failures.push(format!(
                    "{name}: behavior test failed post-fix: {}",
                    String::from_utf8_lossy(&o.stdout)
                )),
                Err(e) => failures.push(format!("{name}: cargo test spawn failed: {e}")),
            }
        }
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            failures.is_empty(),
            "{} of {} cases failed:\n{}",
            failures.len(),
            slice.len(),
            failures.join("\n")
        );
    }

    /// The declared-code half: the BROKEN form of every new case provokes
    /// its declared code under the oracle's exact posture (the mutant is
    /// real — a silent no-op mutant would make the fix arm above a green
    /// zero).
    #[test]
    fn i270_declared_code_is_real() {
        let slice = new_slice();
        let root = std::env::temp_dir().join(format!("i270_code_{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("gate root");
        let runner = riir_refine::compile_oracle::CheckRunner::isolated();
        let mut failures: Vec<String> = Vec::new();
        for (name, _seed, broken) in &slice {
            let dir = scaffold(&root, name, broken);
            let outcome = runner
                .run_check_with(&dir, &[])
                .expect("isolated check on scaffold");
            let diags = riir_refine::domains::rustc_errors::diag::parse_error_diags(&outcome.json);
            let codes: std::collections::BTreeSet<&str> =
                diags.iter().map(|d| d.code.as_str()).collect();
            // The declared code by name prefix — the corpus case names
            // encode it.
            let code = if name.starts_with("gen_e0425") {
                "E0425"
            } else if name.starts_with("gen_ulfe") {
                "unfulfilled_lint_expectations"
            } else {
                failures.push(format!("{name}: not a new-strata name"));
                continue;
            };
            if !codes.contains(code) {
                failures.push(format!(
                    "{name}: declared {code} absent from pre-fix diagnostics: {codes:?}"
                ));
            }
        }
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            failures.is_empty(),
            "{} broken forms do not provoke their code:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}
