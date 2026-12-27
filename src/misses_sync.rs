//! The misses-bundle exchange — cross-rig sync for the UNFIXED authoring
//! queues (2026-12-27).
//!
//! `cargo refine sync` carries APPLIED fixes (trajectory rows, the v4 signed
//! payload) and the corpus lease distributes the resulting rules back — the
//! fixed half of the loop is fleet-wide. The UNFIXED half never crossed a
//! rig boundary: every intake lane writes content-addressed md rows into the
//! scanned repo's `.refine/misses/` tree, which is per-repo, gitignored and
//! local. This module makes that tree a portable bundle so a rig can gather
//! another rig's unfixed authoring candidates and merge them into its own
//! queue (and vice versa).
//!
//! Shape (v1, deliberately file-plane — no service route):
//! - `export_bundle(root, out)` — walks `root/.refine/misses/` recursively,
//!   emits one JSONL document: a header line + one row per queue file
//!   (`path` relative to `.refine/`, blake3, byte length, full content).
//!   `-` writes stdout; `merge_bundle` with `-` reads stdin, so a rig can
//!   pipe a bundle straight over ssh.
//! - `merge_bundle(root, bundle)` — verifies every row's digest and byte
//!   count BEFORE writing anything (a tampered bundle is unusable, never
//!   partially applied), then writes rows the target tree does not already
//!   hold. Same relpath + same bytes = already present (idempotent);
//!   same relpath + different bytes = a counted CONFLICT, never overwritten
//!   (content-addressed names make this near-impossible; if it happens the
//!   local row is the incumbent). Illegal paths (absolute, `..`, outside
//!   `misses/`) refuse the WHOLE merge — a bundle may never write outside
//!   the authoring queue tree.

use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

/// Bundle kind token — the header's first identity check.
pub const BUNDLE_KIND: &str = "refine-misses-bundle";
/// Bundle format version. v1 = header + rows as described in the module doc.
pub const BUNDLE_VERSION: u32 = 1;
/// The only tree a bundle may carry, relative to the repo root. A merge
/// row outside this prefix refuses (fail-closed path law).
pub const ALLOWED_PREFIX: &str = "misses/";

/// Where the authoring queue tree lives under a scanned repo root.
fn misses_tree(root: &Path) -> PathBuf {
    root.join(".refine").join("misses")
}

/// One bundle row: a queue file's relpath (from `.refine/`), its blake3
/// digest, byte length and full content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRow {
    /// Path relative to `.refine/` — always under [`ALLOWED_PREFIX`].
    pub path: String,
    /// blake3 hex over the exact file bytes.
    pub blake3: String,
    /// Byte length of `content`.
    pub bytes: usize,
    /// The file's full text (JSON-escaped by the row's serialization).
    pub content: String,
}

impl BundleRow {
    fn to_line(&self) -> Result<String, String> {
        let doc = serde_json::json!({
            "path": self.path,
            "blake3": self.blake3,
            "bytes": self.bytes,
            "content": self.content,
        });
        serde_json::to_string(&doc).map_err(|e| format!("bundle row encode failed: {e}"))
    }

    fn from_line(line: &str) -> Result<Self, String> {
        let doc: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("bundle row is not valid JSON: {e}"))?;
        let obj = doc
            .as_object()
            .ok_or_else(|| "bundle row is not a JSON object".to_string())?;
        let path = obj
            .get("path")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "bundle row missing path".to_string())?
            .to_string();
        let blake3 = obj
            .get("blake3")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "bundle row missing blake3".to_string())?
            .to_string();
        let bytes = obj
            .get("bytes")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "bundle row missing bytes".to_string())?;
        let bytes = usize::try_from(bytes)
            .map_err(|_| format!("bundle row bytes out of range: {bytes}"))?;
        let content = obj
            .get("content")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "bundle row missing content".to_string())?
            .to_string();
        Ok(Self {
            path,
            blake3,
            bytes,
            content,
        })
    }
}

/// What one export produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportSummary {
    /// Queue files carried.
    pub files: usize,
    /// Total payload bytes across all files.
    pub total_bytes: usize,
}

/// What one merge did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MergeSummary {
    /// Rows written into the target tree.
    pub merged: usize,
    /// Rows already present with identical bytes (idempotent re-merge).
    pub already_present: usize,
    /// Same relpath, different bytes — counted, never overwritten.
    pub conflicts: usize,
}

/// Fail-closed path check: a bundle row must be relative, must not escape
/// via `..` or absolute components, and must live under `misses/`.
fn row_path_is_legal(path: &str) -> bool {
    if !path.starts_with(ALLOWED_PREFIX) {
        return false;
    }
    let rel = Path::new(path);
    if rel.is_absolute() {
        return false;
    }
    rel.components().all(|c| matches!(c, Component::Normal(_)))
}

fn walk_misses_tree(tree: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut stack = vec![tree.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let rd =
            std::fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        for entry in rd.flatten() {
            let p = entry.path();
            let ft = entry
                .file_type()
                .map_err(|e| format!("cannot stat {}: {e}", p.display()))?;
            if ft.is_dir() {
                stack.push(p);
            } else if ft.is_file() {
                files.push(p);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Build the bundle document for `root`'s queue tree: the full JSONL text
/// (header line + row lines) and its summary. An empty queue tree exports
/// an honest zero (`files: 0`).
/// # Errors
///
/// Returns an error when the operation fails (see `String`).
pub fn export_bundle_lines(root: &Path) -> Result<(String, ExportSummary), String> {
    let tree = misses_tree(root);
    let files = if tree.exists() {
        walk_misses_tree(&tree)?
    } else {
        Vec::new()
    };
    let refine_root = root.join(".refine");
    let mut rows: Vec<BundleRow> = Vec::with_capacity(files.len());
    let mut total_bytes = 0usize;
    for f in &files {
        let bytes = std::fs::read(f).map_err(|e| format!("cannot read {}: {e}", f.display()))?;
        let content = String::from_utf8(bytes).map_err(|_| {
            format!(
                "{} is not valid UTF-8 — bundles carry text rows only",
                f.display()
            )
        })?;
        let rel = f
            .strip_prefix(&refine_root)
            .map_err(|_| format!("{} escaped the .refine tree", f.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        let digest = blake3::hash(content.as_bytes()).to_hex().to_string();
        total_bytes += content.len();
        rows.push(BundleRow {
            path: rel,
            blake3: digest,
            bytes: content.len(),
            content,
        });
    }

    let mut row_lines: Vec<String> = Vec::with_capacity(rows.len());
    for r in &rows {
        row_lines.push(r.to_line()?);
    }
    let mut hasher = blake3::Hasher::new();
    for line in &row_lines {
        hasher.update(line.as_bytes());
        hasher.update(b"\n");
    }
    let rows_blake3 = hasher.finalize().to_hex().to_string();

    let origin_root = root.file_name().map_or_else(
        || root.to_string_lossy().to_string(),
        |n| n.to_string_lossy().to_string(),
    );
    let header = serde_json::json!({
        "kind": BUNDLE_KIND,
        "v": BUNDLE_VERSION,
        "origin_root": origin_root,
        "created_unix": std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
        "files": rows.len(),
        "rows_blake3": rows_blake3,
    });
    let header_line =
        serde_json::to_string(&header).map_err(|e| format!("bundle header encode failed: {e}"))?;

    let mut doc = String::with_capacity(1024);
    doc.push_str(&header_line);
    doc.push('\n');
    for line in &row_lines {
        doc.push_str(line);
        doc.push('\n');
    }
    Ok((
        doc,
        ExportSummary {
            files: rows.len(),
            total_bytes,
        },
    ))
}

/// Export the queue tree into the bundle file at `out` (`-` = stdout).
/// # Errors
///
/// Returns an error when the operation fails (see `String`).
pub fn export_bundle(root: &Path, out: &Path) -> Result<ExportSummary, String> {
    let (doc, summary) = export_bundle_lines(root)?;
    if out == Path::new("-") {
        let mut stdout = std::io::stdout().lock();
        stdout
            .write_all(doc.as_bytes())
            .map_err(|e| format!("stdout write failed: {e}"))?;
        stdout
            .flush()
            .map_err(|e| format!("stdout write failed: {e}"))?;
    } else {
        if let Some(parent) = out.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        std::fs::write(out, doc.as_bytes())
            .map_err(|e| format!("cannot write {}: {e}", out.display()))?;
    }
    Ok(summary)
}

/// Read a bundle from a path or `-` (stdin).
fn read_bundle_source(bundle: &Path) -> Result<String, String> {
    if bundle == Path::new("-") {
        let mut buf = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)
            .map_err(|e| format!("stdin read failed: {e}"))?;
        Ok(buf)
    } else {
        std::fs::read_to_string(bundle)
            .map_err(|e| format!("cannot read {}: {e}", bundle.display()))
    }
}

/// Parse + verify a bundle document: header identity, per-row digest AND
/// byte count, fail-closed path law. Returns the verified rows.
fn verify_bundle(text: &str) -> Result<Vec<BundleRow>, String> {
    let mut lines = text.lines();
    let header_line = lines.next().ok_or_else(|| "bundle is empty".to_string())?;
    let header: serde_json::Value = serde_json::from_str(header_line)
        .map_err(|e| format!("bundle header is not valid JSON: {e}"))?;
    let kind = header
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "bundle header missing kind".to_string())?;
    if kind != BUNDLE_KIND {
        return Err(format!(
            "not a misses bundle (kind = {kind:?}, expected {BUNDLE_KIND:?})"
        ));
    }
    let v = header
        .get("v")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "bundle header missing v".to_string())?;
    if v != u64::from(BUNDLE_VERSION) {
        return Err(format!(
            "bundle version {v} unsupported (this build reads v{BUNDLE_VERSION})"
        ));
    }

    let mut rows = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        rows.push(BundleRow::from_line(line)?);
    }

    // Verify every digest + byte count BEFORE writing anything — a tampered
    // bundle is unusable, never partially applied.
    for r in &rows {
        let actual = blake3::hash(r.content.as_bytes()).to_hex().to_string();
        if actual != r.blake3 {
            return Err(format!(
                "bundle tampered: row {} digest mismatch (declared {}, actual {actual})",
                r.path, r.blake3
            ));
        }
        if r.content.len() != r.bytes {
            return Err(format!(
                "bundle tampered: row {} byte count mismatch (declared {}, actual {})",
                r.path,
                r.bytes,
                r.content.len()
            ));
        }
        if !row_path_is_legal(&r.path) {
            return Err(format!(
                "bundle row has an illegal path (must be relative, under `{ALLOWED_PREFIX}`, \
                 no `..`): {} — refusing the whole merge",
                r.path
            ));
        }
    }
    Ok(rows)
}

/// Merge a bundle produced by [`export_bundle`] into `root`'s queue tree.
/// Digest mismatch or an illegal path on ANY row refuses the whole merge
/// (nothing written). Conflicts are counted, never overwritten.
/// # Errors
///
/// Returns an error when the operation fails (see `String`).
pub fn merge_bundle(root: &Path, bundle: &Path) -> Result<MergeSummary, String> {
    let text = read_bundle_source(bundle)?;
    let rows = verify_bundle(&text)?;

    let refine_root = root.join(".refine");
    let mut summary = MergeSummary::default();
    for r in &rows {
        let target = refine_root.join(&r.path);
        if let Ok(existing) = std::fs::read(&target) {
            if existing.as_slice() == r.content.as_bytes() {
                summary.already_present += 1;
            } else {
                summary.conflicts += 1;
            }
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        std::fs::write(&target, r.content.as_bytes())
            .map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        summary.merged += 1;
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "refine_misses_sync_{}_{}_{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    fn write_row(root: &Path, rel: &str, text: &str) {
        let p = root.join(".refine").join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }

    #[test]
    fn export_merge_round_trip_and_idempotence() {
        let a = tmp_root("a");
        let b = tmp_root("b");
        write_row(&a, "misses/corpus-gap/one__abcdef123456.md", "row one\n");
        write_row(&a, "misses/behav/two__123456abcdef.md", "row two\n");
        write_row(&a, "misses/code_E0308__strat.md", "row three\n");

        let bundle = a.join("out.bundle.jsonl");
        let sum = export_bundle(&a, &bundle).expect("export");
        assert_eq!(sum.files, 3);

        let merged = merge_bundle(&b, &bundle).expect("merge");
        assert_eq!(merged.merged, 3);
        assert_eq!(merged.already_present, 0);
        assert_eq!(merged.conflicts, 0);
        for rel in [
            "misses/corpus-gap/one__abcdef123456.md",
            "misses/behav/two__123456abcdef.md",
            "misses/code_E0308__strat.md",
        ] {
            let from = std::fs::read(a.join(".refine").join(rel)).expect("read src");
            let to = std::fs::read(b.join(".refine").join(rel)).expect("read dst");
            assert_eq!(from, to, "{rel} bytes must survive the round trip");
        }

        // Idempotent re-merge.
        let again = merge_bundle(&b, &bundle).expect("re-merge");
        assert_eq!(again.merged, 0);
        assert_eq!(again.already_present, 3);
        assert_eq!(again.conflicts, 0);
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn tampered_bundle_refuses_and_writes_nothing() {
        let a = tmp_root("tamper-src");
        let b = tmp_root("tamper-dst");
        write_row(
            &a,
            "misses/corpus-gap/x__aaaabbbbcccc.md",
            "original-marker",
        );
        let bundle = a.join("out.bundle.jsonl");
        export_bundle(&a, &bundle).expect("export");

        let text = std::fs::read_to_string(&bundle).expect("read");
        let tampered = text.replace("original-marker", "tampered-marker");
        let tampered_path = a.join("tampered.bundle.jsonl");
        std::fs::write(&tampered_path, tampered).expect("write");

        let err = merge_bundle(&b, &tampered_path).expect_err("must refuse");
        assert!(err.contains("tampered"), "refusal names tamper: {err}");
        // Nothing written.
        assert!(!b.join(".refine/misses").exists());
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn illegal_path_refuses_whole_merge() {
        let a = tmp_root("illegal-src");
        let b = tmp_root("illegal-dst");
        write_row(&a, "misses/corpus-gap/ok__aaaabbbbcccc.md", "ok\n");
        let bundle = a.join("out.bundle.jsonl");
        export_bundle(&a, &bundle).expect("export");

        // Hand-craft a bundle carrying an escaping row beside a legal one.
        let evil = serde_json::json!({
            "path": "misses/../../../evil.md",
            "blake3": blake3::hash(b"evil\n").to_hex().to_string(),
            "bytes": 5,
            "content": "evil\n",
        });
        let mut text = std::fs::read_to_string(&bundle).expect("read");
        text.push('\n');
        text.push_str(&evil.to_string());
        let evil_path = a.join("evil.bundle.jsonl");
        std::fs::write(&evil_path, text).expect("write");

        let err = merge_bundle(&b, &evil_path).expect_err("must refuse");
        assert!(err.contains("illegal path"), "refusal names the law: {err}");
        assert!(!b.join(".refine/misses").exists());
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn conflict_is_counted_never_overwritten() {
        let a = tmp_root("conflict-src");
        let b = tmp_root("conflict-dst");
        write_row(&a, "misses/corpus-gap/c__aaaabbbbcccc.md", "from A\n");
        let bundle = a.join("out.bundle.jsonl");
        export_bundle(&a, &bundle).expect("export");
        // The target already holds the SAME relpath with DIFFERENT bytes.
        write_row(
            &b,
            "misses/corpus-gap/c__aaaabbbbcccc.md",
            "local incumbent\n",
        );

        let sum = merge_bundle(&b, &bundle).expect("merge");
        assert_eq!(sum.conflicts, 1);
        assert_eq!(sum.merged, 0);
        assert_eq!(
            std::fs::read_to_string(b.join(".refine/misses/corpus-gap/c__aaaabbbbcccc.md"))
                .expect("read"),
            "local incumbent\n",
            "the local row is the incumbent — never overwritten"
        );
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn empty_tree_exports_honest_zero() {
        let a = tmp_root("empty");
        let bundle = a.join("out.bundle.jsonl");
        let sum = export_bundle(&a, &bundle).expect("export");
        assert_eq!(sum.files, 0);
        let merged = merge_bundle(&a, &bundle).expect("merge");
        assert_eq!(merged.merged, 0);
        let _ = std::fs::remove_dir_all(&a);
    }

    #[test]
    fn non_utf8_queue_file_refuses_the_export() {
        let a = tmp_root("utf8");
        let p = a.join(".refine/misses/corpus-gap/bin__aaaabbbbcccc.md");
        std::fs::create_dir_all(p.parent().unwrap()).expect("mkdir");
        std::fs::write(&p, [0xff_u8, 0xfe, 0x00]).expect("write binary");
        let bundle = a.join("out.bundle.jsonl");
        let err = export_bundle(&a, &bundle).expect_err("must refuse");
        assert!(err.contains("UTF-8"), "refusal names the law: {err}");
        let _ = std::fs::remove_dir_all(&a);
    }

    #[test]
    fn foreign_kind_and_version_refuse() {
        let a = tmp_root("foreign");
        let bundle = a.join("b.jsonl");
        std::fs::write(
            &bundle,
            "{\"kind\":\"something-else\",\"v\":1}\n{\"path\":\"misses/x.md\",\"blake3\":\"00\",\"bytes\":0,\"content\":\"\"}\n",
        )
        .expect("write");
        let err = merge_bundle(&a, &bundle).expect_err("must refuse");
        assert!(err.contains("not a misses bundle"), "{err}");

        std::fs::write(&bundle, "{\"kind\":\"refine-misses-bundle\",\"v\":99}\n").expect("write");
        let err = merge_bundle(&a, &bundle).expect_err("must refuse");
        assert!(err.contains("unsupported"), "{err}");
        let _ = std::fs::remove_dir_all(&a);
    }
}
