//! Issue 309 T1 — the fixture-crate path-exclusion mechanism.
//!
//! A crate that exists to carry deliberate lint shapes (a capture fixture,
//! a test corpus, a docs specimen) must not be "fixed" by a workspace
//! sweep: the measured defect (riir-dapps `7d66d08` → `804b270`) was the
//! Issue 298 sweep rewriting all five lint shapes of the `sample_crate`
//! fixture, leaving a committed consumer test red for two days. The
//! remedy is a marker in the crate's OWN manifest — it travels with the
//! crate, needs no repo-root ignore file, and is visible in review.
//!
//! The marker: `[package.metadata.refine]` with `skip = true` in the
//! crate's Cargo.toml. BOTH surfaces honor it — `cargo refine` (the dry
//! run) and `cargo refine fix` share the same walk block, so one
//! partition covers both. Excluded files leave the scan sets entirely
//! (never scanned, never fixed) and the run prints a counted
//! `SKIPPED-FIXTURE` line naming the marked roots — visible in the
//! report, never silently dropped.
//!
//! Deliberately NOT gitignore-based (the walker's standing disclosure —
//! `scan_prune`): the marker is a positive opt-in on the crate itself, so
//! a sweep cannot wide-net it by accident, and the parse is a plain line
//! scan — no TOML dependency (the crate's zero-heavy-dep posture; the
//! section-scoped shape is pinned by tests).

use std::path::{Path, PathBuf};

/// True when `text` (a Cargo.toml body) carries the
/// `[package.metadata.refine]` section with `skip = true` INSIDE it.
/// Section-scoped: a `skip = true` in any other section, or in the
/// `[package.metadata.refine.skip]` sub-table, does not count.
#[must_use]
fn manifest_has_refine_skip(text: &str) -> bool {
    let mut in_refine = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_refine = line == "[package.metadata.refine]";
            continue;
        }
        if !in_refine {
            continue;
        }
        // key = value, comments and blank lines skipped
        if let Some((key, val)) = line.split_once('=') {
            let key = key.trim();
            let val = val.trim().split('#').next().unwrap_or("").trim();
            if key == "skip" && val == "true" {
                return true;
            }
        }
    }
    false
}

/// True when the manifest at `path` carries the refine-skip marker.
#[must_use]
pub fn manifest_skips(path: &Path) -> bool {
    match std::fs::read_to_string(path) {
        Ok(text) => manifest_has_refine_skip(&text),
        Err(_) => false,
    }
}

/// The crate roots whose manifests carry the skip marker, from the
/// manifests the walk already collected. Parse failures and unmarked
/// manifests are silently absent — the marker is opt-in.
#[must_use]
pub fn marked_roots(manifests: &[PathBuf]) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for m in manifests {
        if manifest_skips(m) {
            if let Some(parent) = m.parent() {
                roots.push(parent.to_path_buf());
            }
        }
    }
    roots.sort();
    roots.dedup();
    roots
}

/// Partition `files` into `(kept, skipped_count)`: a file is skipped when
/// its path sits under ANY marked root (prefix semantics — `Path::
/// starts_with` is component-wise, so `sample_crate2` never matches a
/// `sample_crate` root).
#[must_use]
pub fn partition_by_roots(files: Vec<PathBuf>, roots: &[PathBuf]) -> (Vec<PathBuf>, usize) {
    if roots.is_empty() {
        return (files, 0);
    }
    let mut kept = Vec::with_capacity(files.len());
    let mut skipped = 0usize;
    for f in files {
        if roots.iter().any(|r| f.starts_with(r)) {
            skipped += 1;
        } else {
            kept.push(f);
        }
    }
    (kept, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_inside_section_counts() {
        let toml =
            "[package]\nname = \"x\"\n\n[package.metadata.refine]\nskip = true\n\n[dependencies]\n";
        assert!(manifest_has_refine_skip(toml));
    }

    #[test]
    fn skip_outside_the_section_is_not_the_marker() {
        let toml = "[package]\nskip = true\n\n[package.metadata.refine]\nnote = \"x\"\n";
        assert!(!manifest_has_refine_skip(toml));
    }

    #[test]
    fn sub_table_and_false_and_comments_do_not_count() {
        assert!(!manifest_has_refine_skip(
            "[package.metadata.refine.skip]\ntrue = 1\n"
        ));
        assert!(!manifest_has_refine_skip(
            "[package.metadata.refine]\nskip = false\n"
        ));
        assert!(manifest_has_refine_skip(
            "[package.metadata.refine]\nskip = true # the fixture law\n"
        ));
        assert!(!manifest_has_refine_skip(
            "[package.metadata]\nskip = true\n"
        ));
    }

    #[test]
    fn partition_is_component_wise_prefix() {
        let mk = |s: &str| PathBuf::from(s);
        let roots = vec![mk("/w/scripts/sample_crate")];
        let files = vec![
            mk("/w/scripts/sample_crate/src/lib.rs"),
            mk("/w/scripts/sample_crate2/src/lib.rs"),
            mk("/w/src/main.rs"),
        ];
        let (kept, skipped) = partition_by_roots(files, &roots);
        assert_eq!(skipped, 1);
        assert_eq!(kept.len(), 2);
        assert!(kept.contains(&mk("/w/scripts/sample_crate2/src/lib.rs")));
        assert!(kept.contains(&mk("/w/src/main.rs")));
    }

    #[test]
    fn empty_roots_keep_everything() {
        let files = vec![PathBuf::from("/w/src/main.rs")];
        let (kept, skipped) = partition_by_roots(files.clone(), &[]);
        assert_eq!(skipped, 0);
        assert_eq!(kept, files);
    }

    #[test]
    fn marked_roots_take_manifest_parents_deduped() {
        let dir =
            std::env::temp_dir().join(format!("riir_refine_skip_marked_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let m = dir.join("Cargo.toml");
        std::fs::write(
            &m,
            "[package]\nname = \"fx\"\n[package.metadata.refine]\nskip = true\n",
        )
        .expect("write");
        let manifests = vec![m.clone(), m.clone(), m];
        let roots = marked_roots(&manifests);
        assert_eq!(roots, vec![dir.clone()]);
        let (kept, skipped) = partition_by_roots(
            vec![dir.join("src/lib.rs"), PathBuf::from("/w/other.rs")],
            &roots,
        );
        assert_eq!(skipped, 1);
        assert_eq!(kept, vec![PathBuf::from("/w/other.rs")]);
    }
}
