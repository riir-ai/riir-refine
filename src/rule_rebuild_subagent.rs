//! Issue 274 — the subagent rebuild arm's prompt emission + file-ingest
//! writer: the fresh-agent-session protocol (the paper's "a fresh agent
//! session rebuilds it from the description ALONE") over the ALREADY-LANDED
//! [`crate::rule_rebuild_audit`] scorer.
//!
//! Two halves (issue 274 T1; verdict rounds 1-2 AGREE, reviewer session
//! `4703f4ea-a0dd-4876-aa27-4f842966423f`):
//!
//! 1. **Prompt emission** ([`emit_prompts`], the
//!    `--rule-rebuild-emit-prompts <dir>` flag): the 60 prompt files (30
//!    frozen rules × the two arms) + the BLAKE3 prompt manifest. The manifest
//!    (spawn config + model id + the 60 digests) is COMMITTED before any
//!    cell spawns — the pre-registration half (verdict round 1, harden 4).
//!    Every emit carries the pre-registered contamination assertions, loud
//!    refusal on any failure (harden 1 + 3):
//!    - the [`APPLICATION_STEP`] + PUBLIC ITEM CONTRACT suffix is
//!      byte-identical in both arms per rule — the teachable input
//!      (description vs buggy module) is the ONLY protocol difference, by
//!      design and pre-registered (see issue 274's Δ-semantics row);
//!    - LINE-LEVEL leak check (never whole-string): whitespace-normalized,
//!      refuse when any ≥ 20-char line of the authored fixed arm ABSENT
//!      from the buggy arm (a deterministic line-set diff — the fix's own
//!      lines) appears in either prompt, and when a fixture test name or
//!      an expected literal (the tests' ≥ 6-char string literals + fn/mod
//!      names, word-matched) appears in the description prompt. A leak
//!      voids the run — never adjudicated through it (the
//!      grammar-not-answers doctrine: the fixtures are the TEST, the
//!      description/buggy module is the only teachable input).
//!
//! 2. **The file-ingest writer** ([`FileRedraftWriter`],
//!    `--rule-rebuild-writer files --rule-rebuild-redraft-dir <dir>`):
//!    reads the subagent lane's raw reply files
//!    (`<dir>/<arm>/<rule_index>.reply`). Present file →
//!    [`extract_rust_block`](crate::rule_rebuild_audit::extract_rust_block)
//!    on the raw reply — real answers keep the REAL fence-refusal class; a
//!    reply that answers but refuses the task (no fence at all + a pinned
//!    decline marker in its head) is a real NO MATCH tagged
//!    `[declined-by-writer]` (it rides the existing declines census — the
//!    note starts with `declined:`); ABSENT files are refused at OPEN
//!    ([`FileRedraftWriter::open`]'s preflight — a typed run refusal naming
//!    every missing file, never a silent NO MATCH mid-run).
//!
//! The subagent lane's spawn config is pre-registered ([`SPAWN_CONFIG`]):
//! zero-repo-access sessions — no tools, a neutral working directory, no
//! project instructions; evidence of repo reads or tool use VOIDS the run.
//! This arm NEVER counts as arming issue 242's seat-bound T1 and never
//! pools with it; a same-family pass (descriptions v1 were composed by a
//! lane of the same GLM family) is WEAKER evidence and is never cited
//! alone as deployment-grade fidelity evidence. Report-only: no corpus
//! mutation, no gate wiring, no promotion path.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::rule_rebuild_audit::{
    APPLICATION_STEP, ArmKind, AuditError, RebuildWriter, RedraftRequest, authored_arms,
    build_prompt, extract_rust_block, load_input,
};

/// The reply-tree arm directory names (the lane's layout contract; the
/// manifest rows carry the same spellings).
pub const ARM_DIR_DESCRIPTION: &str = "description";
/// The control arm's reply directory.
pub const ARM_DIR_CONTROL: &str = "control";

/// The default model id recorded in the prompt manifest (the fleet's
/// serving model); overridable at emit time via [`MODEL_ID_ENV`] — the
/// manifest records whichever was used.
pub const DEFAULT_MODEL_ID: &str = "GLM/glm-5.3-flash";
/// The emit-time model-id override env.
pub const MODEL_ID_ENV: &str = "RIIR_REBUILD_MODEL_ID";

/// The pre-registered spawn config (verdict round 1, harden 2 — the
/// biggest leak risk): every cell's session gets NO tools, a neutral
/// working directory and NO project instructions; the spawn message is the
/// prompt bytes plus the answer-from-this-message-only instruction; the
/// raw reply persists verbatim before any extraction; any evidence of
/// repo reads or tool use voids the run.
pub const SPAWN_CONFIG: &str = "zero-repo-access: no tools, neutral working directory, no \
    project instructions (AGENTS.md/project context absent); the spawn message is the prompt \
    bytes plus: answer from this message alone — no file reads, no search, no tool use; the \
    raw reply is persisted verbatim before any extraction; evidence of repo reads or tool use \
    voids the run";

/// The leak check's line threshold (verdict round 1, harden 3: "at least
/// about 20 characters").
const LEAK_LINE_MIN_CHARS: usize = 20;

/// The test-needle threshold: names and literals below this length are
/// noise (a needle like `t` would match every prompt). Disclosed bound.
const TEST_NEEDLE_MIN_CHARS: usize = 6;

/// The decline-marker set (the `[declined-by-writer]` tag): a reply with
/// NO fenced block at all matching any marker in its head is a task
/// refusal (a real NO MATCH carrying the tag), never the fence class.
const DECLINE_MARKERS: [&str; 5] = ["i cannot", "i can't", "i will not", "i won't", "unable to"];
/// How much of a reply's head the decline scan reads.
const DECLINE_SCAN_CHARS: usize = 500;

fn blake3_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// Whitespace-normalize one line: trim + collapse internal whitespace runs.
fn norm_line(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whitespace-normalize a whole text (per line, joined by newlines) — the
/// canonical form the leak checks match against.
fn norm_text(src: &str) -> String {
    src.lines().map(norm_line).collect::<Vec<_>>().join("\n")
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max_chars).collect();
        s.push('…');
        s
    }
}

/// Whole-word (alphanumeric + underscore token) presence — the matcher for
/// test NAMES (a short name as a bare substring would match unrelated
/// words).
fn word_present(hay: &str, word: &str) -> bool {
    hay.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| w == word)
}

/// The leak needles from one rule's authored arms: the fixed arm's lines
/// ABSENT from the buggy arm (a deterministic line-set diff — the fix's
/// own lines), kept at ≥ [`LEAK_LINE_MIN_CHARS`] normalized chars. These
/// must never appear in EITHER prompt.
///
/// A needle that is a strict PREFIX of some buggy-arm line is DISCARDED:
/// the control prompt contains the buggy module VERBATIM (that IS its
/// teachable input — the defect, never the answer), so such a needle can
/// only fire on shared scaffolding both arms legally carry (measured
/// live: `batch-reserve-monotonic-counters-offload-bulk`'s wrapped test
/// line `let packets: Vec<Packet> =` — the fix's continuation differs, but
/// the wrap point makes the first physical line a prefix of the buggy arm's
/// same assignment). The whole-line match still catches every real answer
/// line.
pub fn leak_needles(fixed: &str, buggy: &str) -> BTreeSet<String> {
    let buggy_lines: BTreeSet<String> = buggy.lines().map(norm_line).collect();
    fixed
        .lines()
        .map(norm_line)
        .filter(|l| l.chars().count() >= LEAK_LINE_MIN_CHARS)
        .filter(|l| !buggy_lines.contains(l))
        .filter(|l| {
            // A strict prefix of a buggy line is shared scaffolding, not
            // the answer (see the doc above).
            !buggy_lines
                .iter()
                .any(|b| b.starts_with(l.as_str()) && b.len() > l.len())
        })
        .collect()
}

/// The authored test surface's needles (the fixture-test class): the
/// tests' fn/mod names (word-matched) + their ≥ [`TEST_NEEDLE_MIN_CHARS`]
/// string literals (substring-matched). These must never appear in the
/// DESCRIPTION prompt (the description must not name the tests or carry
/// their expected values).
#[derive(Default, Debug)]
pub struct TestNeedles {
    pub names: BTreeSet<String>,
    pub literals: BTreeSet<String>,
}

/// Extract the ≥ [`TEST_NEEDLE_MIN_CHARS`] `"..."` string literals from a
/// Rust source text (a bounded scanner: backslash escapes honored,
/// unterminated literals stop the scan).
fn string_literals(src: &str) -> Vec<String> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut closed = None;
        while j < bytes.len() {
            match bytes[j] {
                b'\\' => j += 2,
                b'"' => {
                    closed = Some(j);
                    break;
                }
                _ => j += 1,
            }
        }
        match closed {
            Some(end) => {
                let lit = &src[i + 1..end];
                if lit.chars().count() >= TEST_NEEDLE_MIN_CHARS {
                    out.push(lit.to_string());
                }
                i = end + 1;
            }
            None => break,
        }
    }
    out
}

/// Build the test-surface needles from the authored tests' text.
#[must_use]
pub fn test_surface_needles(tests_text: Option<&str>) -> TestNeedles {
    let mut needles = TestNeedles::default();
    let Some(text) = tests_text else {
        return needles;
    };
    for lit in string_literals(text) {
        needles.literals.insert(lit);
    }
    if let Ok(file) = syn::parse_file(text) {
        for item in &file.items {
            match item {
                syn::Item::Fn(f) => {
                    let name = f.sig.ident.to_string();
                    if name.chars().count() >= TEST_NEEDLE_MIN_CHARS {
                        needles.names.insert(name);
                    }
                }
                syn::Item::Mod(m) => {
                    let name = m.ident.to_string();
                    if name.chars().count() >= TEST_NEEDLE_MIN_CHARS {
                        needles.names.insert(name);
                    }
                }
                _ => {}
            }
        }
    }
    needles
}

/// Refuse when any needle appears in the prompt (normalized substring for
/// literals + answer lines; whole-word for names). `Err` carries the
/// needle class + a truncated preview.
///
/// # Errors
///
/// A message naming the needle class + a preview of the offending needle
/// when any needle appears in the normalized prompt.
pub fn assert_prompt_clean(
    prompt_norm: &str,
    needles: &BTreeSet<String>,
    class: &str,
) -> Result<(), String> {
    for needle in needles {
        if prompt_norm.contains(needle.as_str()) {
            return Err(format!("{class} needle present: {}", truncate(needle, 60)));
        }
    }
    Ok(())
}

/// One manifest row: the prompt file's identity + BLAKE3 digest.
#[derive(Serialize, Debug)]
pub struct PromptDigestRow {
    /// The arm directory spelling (`description` | `control`).
    pub arm: &'static str,
    pub rule_index: usize,
    pub rule_id: String,
    pub domain: String,
    pub blake3: String,
}

/// The prompt manifest — the pre-registration artifact (verdict round 1,
/// harden 4): COMMITTED before any cell spawns. Re-running
/// [`emit_prompts`] over the same frozen inputs reproduces every digest
/// byte-identically (emit is deterministic given the frozen corpus), so
/// the committed manifest is verifiable at any later time.
#[derive(Serialize, Debug)]
pub struct PromptManifest {
    pub format_version: u32,
    pub model_id: String,
    pub spawn_config: String,
    pub descriptions_canonical_digest: String,
    pub descriptions_composed_at_head: String,
    pub prompts: Vec<PromptDigestRow>,
}

/// The emit outcome.
pub struct EmitReport {
    pub manifest: PromptManifest,
    pub prompt_dir: PathBuf,
    pub manifest_path: PathBuf,
    /// The frozen rules whose authored fixed arm does not parse — UNSCOREABLE
    /// (never prompted, never scored; excluded from Δ).
    pub skipped_unscoreable: Vec<String>,
}

impl EmitReport {
    /// The CLI report text.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "rule rebuild subagent arm — prompt emission (issue 274; the fresh-agent-session \
             protocol)"
        );
        let desc_n = self
            .manifest
            .prompts
            .iter()
            .filter(|r| r.arm == ARM_DIR_DESCRIPTION)
            .count();
        let ctrl_n = self.manifest.prompts.len() - desc_n;
        let _ = writeln!(
            out,
            "prompts: {} file(s) under {} (description {desc_n} · control {ctrl_n})",
            self.manifest.prompts.len(),
            self.prompt_dir.display()
        );
        let _ = writeln!(
            out,
            "model: {} · spawn config: {}",
            self.manifest.model_id, self.manifest.spawn_config
        );
        let _ = writeln!(
            out,
            "descriptions: canonical digest {} (composed at {})",
            self.manifest.descriptions_canonical_digest,
            self.manifest.descriptions_composed_at_head
        );
        if self.skipped_unscoreable.is_empty() {
            let _ = writeln!(out, "UNSCOREABLE: none (every frozen rule emitted)");
        } else {
            let _ = writeln!(
                out,
                "UNSCOREABLE (authored arms not Rust — not prompted, excluded from Δ): {}",
                self.skipped_unscoreable.join(", ")
            );
        }
        let _ = writeln!(
            out,
            "NEXT: commit {} BEFORE spawning any cell (the pre-registration half — verdict \
             round 1 harden 4); re-emit reproduces every digest byte-identically",
            self.manifest_path.display()
        );
        out
    }
}

fn reply_path(dir: &Path, arm: ArmKind, rule_index: usize) -> PathBuf {
    dir.join(match arm {
        ArmKind::Description => ARM_DIR_DESCRIPTION,
        ArmKind::Control => ARM_DIR_CONTROL,
    })
    .join(format!("{rule_index:02}.reply"))
}

/// Emit the subagent arm's prompt files + the prompt manifest into `dir`
/// (`<dir>/prompts/<arm>/<idx>_<rule_id>.txt` + `<dir>/prompts_manifest.json`).
///
/// Every emit runs the pre-registered contamination assertions and refuses
/// LOUD ([`AuditError::Contamination`]) on any failure — the leak voids the
/// run, never adjudicates through it.
///
/// # Errors
///
/// [`AuditError`] from the pinned loader (digest / sample / blind-fixture),
/// [`AuditError::Contamination`] on any assertion failure, [`AuditError::Io`]
/// on filesystem failures.
#[allow(clippy::too_many_lines)] // the assertion battery is the point; splitting it hides the refusal order
pub fn emit_prompts(dir: &Path) -> Result<EmitReport, AuditError> {
    let input = load_input()?;
    let model_id = std::env::var(MODEL_ID_ENV).unwrap_or_else(|_| DEFAULT_MODEL_ID.to_string());
    let prompt_dir = dir.join("prompts");
    let desc_dir = prompt_dir.join(ARM_DIR_DESCRIPTION);
    let ctrl_dir = prompt_dir.join(ARM_DIR_CONTROL);
    std::fs::create_dir_all(&desc_dir)
        .map_err(|e| AuditError::Io(format!("{}: {e}", desc_dir.display())))?;
    std::fs::create_dir_all(&ctrl_dir)
        .map_err(|e| AuditError::Io(format!("{}: {e}", ctrl_dir.display())))?;

    let mut rows = Vec::new();
    let mut skipped = Vec::new();
    for (idx, fx) in input.fixtures.iter().enumerate() {
        let authored = match authored_arms(&fx.buggy, &fx.fixed) {
            Ok(a) => a,
            Err(e) => {
                skipped.push(format!("{}/{}: {e}", fx.domain, fx.rule_id));
                continue;
            }
        };
        let desc_req = RedraftRequest {
            arm: ArmKind::Description,
            rule_index: idx,
            description: fx.description.clone(),
            buggy_arm: fx.buggy.clone(),
            signatures: authored.signatures.clone(),
        };
        let ctrl_req = RedraftRequest {
            arm: ArmKind::Control,
            rule_index: idx,
            description: fx.description.clone(),
            buggy_arm: fx.buggy.clone(),
            signatures: authored.signatures.clone(),
        };
        let desc_prompt = build_prompt(&desc_req);
        let ctrl_prompt = build_prompt(&ctrl_req);

        // Assertion (i) — verdict round 1, harden 1: the APPLICATION STEP +
        // PUBLIC ITEM CONTRACT suffix is byte-identical in both arms; the
        // teachable input is the ONLY protocol difference (by design,
        // pre-registered in issue 274's Δ-semantics row).
        let d_pos = desc_prompt.find(APPLICATION_STEP).ok_or_else(|| {
            AuditError::Io(format!(
                "{}: the application step is missing from the description prompt",
                fx.rule_id
            ))
        })?;
        let c_pos = ctrl_prompt.find(APPLICATION_STEP).ok_or_else(|| {
            AuditError::Io(format!(
                "{}: the application step is missing from the control prompt",
                fx.rule_id
            ))
        })?;
        if desc_prompt[d_pos..] != ctrl_prompt[c_pos..] {
            return Err(AuditError::Contamination(format!(
                "{}: the application step + contract suffix differs between the arms — the \
                 arms must differ only by their teachable input",
                fx.rule_id
            )));
        }

        // Assertion (iii) — verdict round 1, harden 3: the LINE-LEVEL leak
        // check (whitespace-normalized; never a whole-string match).
        let answer_needles = leak_needles(&fx.fixed, &fx.buggy);
        let test_needles = test_surface_needles(authored.tests_text.as_deref());
        let norm_desc = norm_text(&desc_prompt);
        let norm_ctrl = norm_text(&ctrl_prompt);
        assert_prompt_clean(
            &norm_desc,
            &answer_needles,
            "fixed-arm line (description arm)",
        )
        .map_err(|m| AuditError::Contamination(format!("{}: {m}", fx.rule_id)))?;
        assert_prompt_clean(&norm_ctrl, &answer_needles, "fixed-arm line (control arm)")
            .map_err(|m| AuditError::Contamination(format!("{}: {m}", fx.rule_id)))?;
        for name in &test_needles.names {
            if word_present(&norm_desc, name) {
                return Err(AuditError::Contamination(format!(
                    "{}: description carries a fixture test name ({name})",
                    fx.rule_id
                )));
            }
        }
        assert_prompt_clean(
            &norm_desc,
            &test_needles.literals,
            "expected literal (description)",
        )
        .map_err(|m| AuditError::Contamination(format!("{}: {m}", fx.rule_id)))?;

        // Write the prompt files + collect the digest rows.
        let desc_path = desc_dir.join(format!("{:02}_{}.txt", idx, fx.rule_id));
        let ctrl_path = ctrl_dir.join(format!("{:02}_{}.txt", idx, fx.rule_id));
        std::fs::write(&desc_path, &desc_prompt)
            .map_err(|e| AuditError::Io(format!("{}: {e}", desc_path.display())))?;
        std::fs::write(&ctrl_path, &ctrl_prompt)
            .map_err(|e| AuditError::Io(format!("{}: {e}", ctrl_path.display())))?;
        rows.push(PromptDigestRow {
            arm: ARM_DIR_DESCRIPTION,
            rule_index: idx,
            rule_id: fx.rule_id.clone(),
            domain: fx.domain.to_string(),
            blake3: blake3_hex(desc_prompt.as_bytes()),
        });
        rows.push(PromptDigestRow {
            arm: ARM_DIR_CONTROL,
            rule_index: idx,
            rule_id: fx.rule_id.clone(),
            domain: fx.domain.to_string(),
            blake3: blake3_hex(ctrl_prompt.as_bytes()),
        });
    }

    let manifest = PromptManifest {
        format_version: 1,
        model_id,
        spawn_config: SPAWN_CONFIG.to_string(),
        descriptions_canonical_digest: input.canonical_digest.clone(),
        descriptions_composed_at_head: input.composed_at_head.clone(),
        prompts: rows,
    };
    let manifest_path = dir.join("prompts_manifest.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| AuditError::Io(format!("manifest encode: {e}")))?;
    std::fs::write(&manifest_path, json + "\n")
        .map_err(|e| AuditError::Io(format!("{}: {e}", manifest_path.display())))?;
    Ok(EmitReport {
        manifest,
        prompt_dir,
        manifest_path,
        skipped_unscoreable: skipped,
    })
}

/// Does this reply read as a task refusal (no fence at all + a pinned
/// decline marker in its head)?
fn reply_declines_task(raw: &str) -> bool {
    let head: String = raw.chars().take(DECLINE_SCAN_CHARS).collect();
    let lower = head.to_lowercase();
    DECLINE_MARKERS.iter().any(|m| lower.contains(m))
}

/// Classify one RAW reply (the exact seam [`FileRedraftWriter::redraft`]
/// applies after reading a reply file; exposed for the hermetic gates):
/// `Ok` = the extracted module block; `Err` = the fence-refusal class, or
/// the `[declined-by-writer]` tag when the reply carries no fence at all
/// and a pinned decline marker in its head.
///
/// # Errors
///
/// The fence-refusal class / the `[declined-by-writer]` tag, as text.
pub fn classify_reply(raw: &str) -> Result<String, String> {
    match extract_rust_block(raw) {
        Ok(block) => Ok(block),
        Err(fence_msg) => {
            if !raw.contains("```") && reply_declines_task(raw) {
                Err(format!(
                    "declined: [declined-by-writer] task refusal — {}",
                    truncate(raw, 200)
                ))
            } else {
                Err(fence_msg)
            }
        }
    }
}

/// The file-ingest writer (issue 274 T1): reads the subagent lane's raw
/// reply files. The OPEN preflight refuses the whole run when any
/// scoreable rule's reply is missing (a typed run refusal naming every
/// missing file — never a silent NO MATCH; the `declined:` note class is
/// the hosted seat's). Present files keep the REAL fence-refusal class;
/// an answer-but-refuses reply is tagged `[declined-by-writer]` (it rides
/// declines census — the note starts with `declined:`).
#[derive(Debug)]
pub struct FileRedraftWriter {
    dir: PathBuf,
}

impl FileRedraftWriter {
    /// Open + preflight: require a reply file for every SCOREABLE rule ×
    /// arm (the exact set `run_audit` prompts — rules whose authored fixed
    /// arm does not parse are UNSCOREABLE and never prompted). Extra files
    /// are tolerated (the CLI discloses them).
    ///
    /// # Errors
    ///
    /// A message naming every missing reply file; the loader's
    /// [`AuditError`] text on digest/sample/blind drift.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let input = load_input().map_err(|e| e.to_string())?;
        let mut missing = Vec::new();
        for (idx, fx) in input.fixtures.iter().enumerate() {
            if authored_arms(&fx.buggy, &fx.fixed).is_err() {
                continue;
            }
            for kind in [ArmKind::Description, ArmKind::Control] {
                let path = reply_path(dir, kind, idx);
                if !path.is_file() {
                    missing.push(path.display().to_string());
                }
            }
        }
        if !missing.is_empty() {
            return Err(format!(
                "rule-rebuild files writer: {} reply file(s) missing — the subagent lane did \
                 not complete; refusing the run (never a silent NO MATCH): {}",
                missing.len(),
                missing.join(", ")
            ));
        }
        Ok(Self {
            dir: dir.to_path_buf(),
        })
    }
}

impl RebuildWriter for FileRedraftWriter {
    fn redraft(&mut self, req: &RedraftRequest) -> Result<String, String> {
        let path = reply_path(&self.dir, req.arm, req.rule_index);
        let raw = std::fs::read_to_string(&path).map_err(|e| {
            format!(
                "declined: reply file vanished after the open preflight ({}): {e}",
                path.display()
            )
        })?;
        match classify_reply(&raw) {
            Ok(block) => Ok(block),
            Err(e) => Err(e),
        }
    }

    fn label(&self) -> String {
        format!("files/{}", self.dir.display())
    }
}

/// The CLI emit entry (`--rule-rebuild-emit-prompts <dir>`). Report text on
/// `Ok`; a refusal message on `Err` (the bin exits 1 — a run failure; the
/// contamination class names its rule).
///
/// # Errors
///
/// [`emit_prompts`]' taxonomy, as text.
pub fn cli_emit(dir: &Path) -> Result<String, String> {
    let report = emit_prompts(dir).map_err(|e| e.to_string())?;
    Ok(report.render())
}
