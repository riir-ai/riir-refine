//! The sync policy's TWO legal homes, pinned (2026-12-26 — the owner's
//! "it's all over the place" root-clutter complaint): the root spelling
//! (`<dir>/.refine-sync-policy`, the incumbent) and the tidy home inside
//! the tool's own dotdir (`<dir>/.refine/.refine-sync-policy`). The walk-up
//! reads BOTH at every level, root first — one precedence order, never two
//! sources. A repo that has neither stays deny-by-default (the documented
//! default, not an error).
//!
//! ```bash
//! cargo test --test kat_redact_discover_homes
//! ```

use riir_refine::kat_redact::RedactionGate;

/// The default v3 policy shape (the shipped default, verbatim semantics —
/// own-repo + the standard source globs). The test only needs the file to
/// PARSE; the shape pins live in kat_redact_g4 / sync_export_tests.
const POLICY: &str = r#"{
  "version": 6,
  "sync_enabled": true,
  "allow_origins": ["own-repo"],
  "allow_paths": ["src/**/*.rs"],
  "max_span_bytes": 65536,
  "allow_redacted": false
}"#;

fn temp_root(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "kat_redact_discover_homes_{}_{}_{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp root");
    dir
}

/// The root spelling still discovers (the incumbent home — existing repos).
#[test]
fn root_home_discovers() {
    let root = temp_root("root");
    std::fs::write(root.join(".refine-sync-policy"), POLICY).expect("write");
    // cwd INSIDE the repo (a nested dir exercises the walk-up).
    let nested = root.join("src").join("deep");
    std::fs::create_dir_all(&nested).expect("mkdir");
    let prev = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&nested).expect("chdir");
    let loaded = RedactionGate::discover(None);
    std::env::set_current_dir(prev).expect("restore");
    assert!(
        loaded.path.is_some(),
        "the root policy must discover from a nested cwd"
    );
    assert!(loaded.warning.is_none(), "clean load, no warning");
    let _ = std::fs::remove_dir_all(&root);
}

/// The `.refine/`-resident spelling discovers (the tidy home).
#[test]
fn dotdir_home_discovers() {
    let root = temp_root("dotdir");
    std::fs::create_dir_all(root.join(".refine")).expect("mkdir .refine");
    std::fs::write(root.join(".refine").join(".refine-sync-policy"), POLICY).expect("write");
    let nested = root.join("src");
    std::fs::create_dir_all(&nested).expect("mkdir");
    let prev = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&nested).expect("chdir");
    let loaded = RedactionGate::discover(None);
    std::env::set_current_dir(prev).expect("restore");
    assert!(
        loaded.path.is_some(),
        "the .refine/-resident policy must discover"
    );
    assert!(loaded.warning.is_none(), "clean load, no warning");
    let _ = std::fs::remove_dir_all(&root);
}

/// Both present → the ROOT spelling wins (one precedence order).
#[test]
fn root_wins_over_dotdir_when_both_exist() {
    let root = temp_root("both");
    std::fs::write(root.join(".refine-sync-policy"), POLICY).expect("write root");
    std::fs::create_dir_all(root.join(".refine")).expect("mkdir");
    std::fs::write(root.join(".refine").join(".refine-sync-policy"), POLICY).expect("write dotdir");
    let prev = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&root).expect("chdir");
    let loaded = RedactionGate::discover(None);
    std::env::set_current_dir(prev).expect("restore");
    assert_eq!(
        loaded.path.as_deref(),
        Some(root.join(".refine-sync-policy").as_path()),
        "the root spelling wins when both homes exist"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Neither home → deny-all with NO path (the documented default; a test
/// process cwd is unknown territory — assert the shape, never a repo's
/// real policy).
#[test]
fn no_home_anywhere_is_deny_all_without_path() {
    let root = temp_root("none");
    let prev = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&root).expect("chdir");
    let loaded = RedactionGate::discover(None);
    std::env::set_current_dir(prev).expect("restore");
    assert!(loaded.path.is_none(), "no policy file, no path");
    assert!(!loaded.gate.policy().sync_enabled, "deny-by-default");
    let _ = std::fs::remove_dir_all(&root);
}
