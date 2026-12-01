//! Landing-evidence capture (`ev:` records) — riir-train Issue 722 T1, the
//! successor mechanism the i677 gate-fail record named: freeze the
//! landing-join evidence AT STORE-WRITE TIME, before code drift accrues.
//!
//! ## What this writes
//!
//! One JSON doc per fix event under `ev:{blake3_12(row_key)}:{event_id}` in
//! the SAME [`LocalKvStore`] the `traj:`/`learn:`/`corpus:`/`scorerun:`
//! families live in ([`crate::traj_store::TrajStore`]). The `traj:` encoding
//! is untouched (no v2, no migration); existing readers scanning `traj:`
//! never see `ev:`. `event_id` is content-addressed —
//! `blake3(run_id ‖ 0x00 ‖ path ‖ 0x00 ‖ blake3(own pre-hunk) ‖ 0x00
//! ‖ blake3(post-hunk))` over the edit's OWN CORE hunk texts — the changed
//! region exactly (the applied restore/replacement pair, the applied-edit
//! record's own bytes; context lines are locator furniture, never part of
//! the id) — so a retried capture re-derives the same key and the write is
//! an idempotent upsert, and two same-region nested edits never collide on
//! one key. For overlap-group members the DOC's `pre_hunk`/`post_hunk`
//! fields carry the group's shared union hunk (N5's "one shared hunk
//! naming both `event_ids`) while the id stays per-edit.
//!
//! ## The laws (train 722, verdicts r1–r3)
//!
//! - **Write-once on the refine side.** A record is written at capture and
//!   never modified; a re-put under an existing `event_id` must be
//!   serde-equal or the capture is REFUSED loud (divergence refusal).
//!   Verdicts (landed / not-landed / unverifiable) are NOT stored here —
//!   they belong to riir-train's own append-only ledger (T2), keyed by
//!   `event_id`; refine stays the store's single writer.
//! - **Hunks from the lane's own applied-edit record** (N5), never from
//!   diffing the final file: the pre-side span is inverse-mapped through
//!   EARLIER passes' splices into the pre-run file's coordinates; the
//!   post-side span is forward-mapped through the edit's own + later
//!   passes (the same [`crate::edit_emitter::map_span_through_splices`]
//!   chain the fix lane already trusts). Each side carries its minimal
//!   changed region + [`CONTEXT_LINES`] locator lines, byte-capped at
//!   [`HUNK_BYTE_CAP`] per side (context shed first, then whole-line
//!   truncation — `truncated` + the full-text digests are always retained).
//! - **Caps are per (row, kind)** (N4): the first [`EV_KEEP_FIRST`] records
//!   of a (row, outcome-kind) family are kept outright by capture sequence;
//!   beyond that, a deterministic no-RNG reservoir keeps the
//!   [`EV_RESERVOIR`] lowest-`blake3_12(event_id)` records. Over-cap
//!   eviction deletes only `ev:` records; kept/reverted/declined families
//!   are capped SEPARATELY so declined records can never crowd kept records
//!   out of the future T3 population. `EV_KEEP_FIRST` and `EV_RESERVOIR`
//!   are two separate pinned numbers (the r3 note).
//! - **Posture.** Rides `latent_retrieval` (in the release feature set, so
//!   the fleet binary captures); the exact literal
//!   `RIIR_REFINE_TRAJ_EVIDENCE=0` demotes (anything else — including
//!   unset — is ON; the demote-only env law). Capture-off is a no-op, never
//!   an error path.
//!
//! ## Outcome kinds
//!
//! `Kept` / `Reverted` are wired at the `--fix --verify` post-last-verify
//! seam (per-edit kept/reverted already derived there from the verify
//! report). `Declined` exists for the decline path's own future seam and is
//! NOT wired in this slice (disclosed in train 722 T1). Reverted records
//! never enter any future landing denominator — they are the NOT-LANDED
//! supervision class.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::edit_emitter::SourceEdit;

/// Format version of the `ev:` JSON doc. Bump on any field-semantics
/// change; decode refuses higher versions politely (counted, never a panic).
pub const FORMAT_VERSION: u8 = 1;

/// Byte cap per hunk side (pre / post), train 722 T1's pinned default.
pub const HUNK_BYTE_CAP: usize = 4096;

/// Locator context lines on each side of the minimal changed region
/// (inside the byte cap; shed first when the cap binds).
pub const CONTEXT_LINES: usize = 3;

/// Per (row, outcome-kind): records kept outright, oldest-first by capture
/// sequence. Pinned at T1 (the r3 note: this and [`EV_RESERVOIR`] are two
/// separate numbers).
pub const EV_KEEP_FIRST: usize = 16;

/// Per (row, outcome-kind): the deterministic bottom-K-by-hash reservoir
/// over the records beyond the first [`EV_KEEP_FIRST`].
pub const EV_RESERVOIR: usize = 16;

/// The exact literal that demotes capture (the env-switch law).
const DEMOTE_LITERAL: &str = "0";

/// `true` unless `RIIR_REFINE_TRAJ_EVIDENCE` is exactly `"0"` (demote-only;
/// read once per process).
#[must_use]
pub fn evidence_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        evidence_enabled_for(std::env::var("RIIR_REFINE_TRAJ_EVIDENCE").ok().as_deref())
    })
}

/// The demote parse, separated for tests (no process-env races).
#[must_use]
pub fn evidence_enabled_for(env_value: Option<&str>) -> bool {
    env_value != Some(DEMOTE_LITERAL)
}

/// The outcome kind of one fix event (train 722's three-class split;
/// `Declined` is enum + doc support only — its seam is not wired).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeKind {
    /// The edit survived the verify loop (the landing candidate).
    Kept,
    /// The verify loop reverted the edit (whole-file or span-level) —
    /// the NOT-LANDED supervision class, never a landing denominator.
    Reverted,
    /// The drafter/seat declined the candidate — the abstention class.
    /// Present for the decline path's own seam; not wired in T1.
    Declined,
}

impl OutcomeKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            OutcomeKind::Kept => "kept",
            OutcomeKind::Reverted => "reverted",
            OutcomeKind::Declined => "declined",
        }
    }
}

/// One frozen landing-evidence record (`ev:` value; train 722's field set).
/// The bools are the verdict's pinned field list — grouping them into a
/// bitflag word would diverge the wire schema for zero capability.
#[allow(clippy::struct_excessive_bools)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EvidenceDoc {
    /// [`FORMAT_VERSION`] — decode refuses higher versions politely.
    pub v: u8,
    /// `blake3(run_id ‖ 0x00 ‖ path ‖ 0x00 ‖ blake3(own pre-hunk)
    /// ‖ 0x00 ‖ blake3(own post-hunk))` — hex; per-edit even inside an
    /// overlap group.
    pub event_id: String,
    /// `blake3_12` of the full `traj:{lint_key}:{shape_hash}` row key —
    /// the key family this record joins (the store's own identity fn).
    pub row_key12: String,
    /// The rule id / traj lint key (`"{code}:{strategy_id}"`).
    pub lint_key: String,
    /// Repo-relative forward-slash path (the `TrajRowDoc::src_path` form).
    pub path: String,
    /// Canonical repo identity: the origin remote URL, else the toplevel
    /// path when no remote resolves.
    pub repo: String,
    /// Branch at write time (`git rev-parse --abbrev-ref HEAD`).
    pub ref_name: String,
    /// HEAD commit at write time (`git rev-parse HEAD`).
    pub head_commit: String,
    /// blake3 hex of the pre-run file bytes (the lane's `original`).
    pub pre_blob_digest: String,
    /// blake3 hex of `git cat-file blob HEAD:<path>`; `""` when the read
    /// fails (untracked / no repo) — with [`EvidenceDoc::dirty`] set.
    pub head_blob_digest: String,
    /// `pre_blob_digest != head_blob_digest` (or HEAD unreadable) — the
    /// pre-state is not reproducible from HEAD; such rows are ineligible
    /// for the mutation check (T2).
    pub dirty: bool,
    pub outcome: OutcomeKind,
    /// The verify loop reverted this edit's whole FILE (cascade rule).
    pub whole_file_revert: bool,
    /// The pre-side hunk (possibly truncated to [`HUNK_BYTE_CAP`]); the
    /// group's shared union hunk for overlap members.
    pub pre_hunk: String,
    /// The post-side hunk (possibly truncated to [`HUNK_BYTE_CAP`]); the
    /// group's shared union hunk for overlap members.
    pub post_hunk: String,
    /// blake3 hex of the FULL (pre-truncation) `pre_hunk` text.
    pub pre_hunk_full_digest: String,
    /// blake3 hex of the FULL (pre-truncation) `post_hunk` text.
    pub post_hunk_full_digest: String,
    /// The full hunk exceeded the byte cap and was line-truncated.
    pub truncated: bool,
    /// 1-based first line of the pre-side region (original coords).
    pub orig_line: usize,
    /// 1-based first line of the post-side region (final coords).
    pub final_line: usize,
    /// Other `event_id`s sharing this overlap-group hunk (N5).
    pub shared_with: Vec<String>,
    /// Disclosure flag: shared overlap group or truncated hunk.
    pub disclosed: bool,
    /// The heal-run id that captured this event.
    pub run_id: String,
    /// Unix seconds at capture.
    pub captured_at: u64,
    /// Capture sequence within the (row, kind) family (first-K order).
    pub seq: u64,
}

/// One side's hunk capture: `(text, full-text blake3 hex, truncated,
/// region first line)`.
pub type HunkCapture = (String, String, bool, usize);

/// Per-edit span pair: the edit's span mapped to the PRE-RUN file's
/// coordinates and to the FINAL file's coordinates. Consumed by
/// [`build_docs_for_file`].
#[derive(Clone, Copy, Debug)]
pub struct EditSpans {
    /// `(start, end)` byte span in the ORIGINAL (pre-run) text.
    pub orig: (usize, usize),
    /// `(start, end)` byte span in the FINAL (fixed) text.
    pub fin: (usize, usize),
}

// ── span mapping ─────────────────────────────────────────────────────────

/// Inverse of one splice set: map an OUTPUT-coordinates position back to
/// the INPUT coordinates the splices were recorded against. Positions
/// inside a replacement have no unique pre-image (the old bytes are gone)
/// and clamp to the splice's input start — the honest inverse of the
/// forward mapper's authority-follows-replacement rule.
#[must_use]
pub fn unmap_through_splices(q: usize, splices: &[SourceEdit]) -> usize {
    let mut delta: isize = 0;
    for s in splices {
        let out_start = s.start.cast_signed() + delta;
        let out_end = out_start + s.replacement.len().cast_signed();
        let qi = q.cast_signed();
        if qi < out_start.max(0) {
            break;
        }
        if qi < out_end {
            return s.start;
        }
        delta += s.replacement.len().cast_signed() - (s.end - s.start).cast_signed();
    }
    (q.cast_signed() - delta).max(0).cast_unsigned()
}

/// Inverse of [`crate::edit_emitter::map_span_through_splices`] for one
/// splice set: a span in OUTPUT coordinates back to INPUT coordinates,
/// walked segment by segment — gap segments invert by their local shift;
/// segments overlapping a replacement collapse to that splice's input span
/// (the replaced bytes are the pre-image); the result is the union
/// bounding box.
#[must_use]
pub fn unmap_span_through_splices(span: (usize, usize), splices: &[SourceEdit]) -> (usize, usize) {
    let (q0, q1) = span;
    if q1 <= q0 {
        let p = unmap_through_splices(q0, splices);
        return (p, p);
    }
    let mut lo: Option<usize> = None;
    let mut hi: Option<usize> = None;
    let mut delta: isize = 0;
    let mut cursor = q0;
    for s in splices {
        let out_start = (s.start.cast_signed() + delta).max(0).cast_unsigned();
        let out_end = out_start + s.replacement.len();
        if out_end <= cursor {
            delta += s.replacement.len().cast_signed() - (s.end - s.start).cast_signed();
            continue;
        }
        if out_start >= q1 {
            break;
        }
        // Leading gap [cursor, min(out_start, q1)) — invert by local shift.
        let gap_end = out_start.min(q1);
        if gap_end > cursor {
            let g0 = (cursor.cast_signed() - delta).max(0).cast_unsigned();
            let g1 = (gap_end.cast_signed() - delta).max(0).cast_unsigned();
            lo = Some(lo.map_or(g0, |v: usize| v.min(g0)));
            hi = Some(hi.map_or(g1, |v: usize| v.max(g1)));
            cursor = gap_end;
        }
        // Splice overlap [cursor, min(out_end, q1)) — collapses onto the
        // splice's input span.
        let cov_hi = q1.min(out_end);
        if cov_hi > cursor {
            lo = Some(lo.map_or(s.start, |v: usize| v.min(s.start)));
            hi = Some(hi.map_or(s.end, |v: usize| v.max(s.end)));
            cursor = cov_hi;
            // The splice's shift applies to positions after it — the
            // trailing gap must invert through it too.
            delta += s.replacement.len().cast_signed() - (s.end - s.start).cast_signed();
        }
    }
    // Trailing gap [cursor, q1).
    if q1 > cursor {
        let g0 = (cursor.cast_signed() - delta).max(0).cast_unsigned();
        let g1 = (q1.cast_signed() - delta).max(0).cast_unsigned();
        lo = Some(lo.map_or(g0, |v: usize| v.min(g0)));
        hi = Some(hi.map_or(g1, |v: usize| v.max(g1)));
    }
    let lo = lo.unwrap_or(q0);
    let hi = hi.unwrap_or(q1);
    (lo.min(hi), hi)
}

/// Map an edit's pass-input span BACK to the original file's coordinates:
/// invert each EARLIER pass's splices, newest pass first.
#[must_use]
pub fn span_to_original(
    span: (usize, usize),
    pass_splices: &[Vec<SourceEdit>],
    pass: usize,
) -> (usize, usize) {
    let mut s = span;
    for splices in pass_splices[..pass.min(pass_splices.len())].iter().rev() {
        s = unmap_span_through_splices(s, splices);
    }
    s
}

/// Map an edit's pass-input span FORWARD to the final file's coordinates:
/// through its own pass and every later pass (the same chain the fix lane
/// uses for `final_line`).
#[must_use]
pub fn span_to_final(
    span: (usize, usize),
    pass_splices: &[Vec<SourceEdit>],
    pass: usize,
) -> (usize, usize) {
    let mut s = span;
    for splices in pass_splices.iter().skip(pass) {
        s = crate::edit_emitter::map_span_through_splices(s, splices);
    }
    s
}

// ── hunk construction ────────────────────────────────────────────────────

fn line_of_offset(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].matches('\n').count() + 1
}

/// The byte span `[start_of(start_line), end_of(end_line))` — the end is
/// exclusive at the `end_line`-th newline (or EOF).
fn line_span(text: &str, start_line: usize, end_line: usize) -> (usize, usize) {
    let start = if start_line <= 1 {
        0
    } else {
        text.match_indices('\n')
            .nth(start_line - 2)
            .map_or(text.len(), |(i, _)| i + 1)
    };
    let end = text
        .match_indices('\n')
        .nth(end_line.saturating_sub(1))
        .map_or(text.len(), |(i, _)| i);
    (start.min(text.len()), end.min(text.len()))
}

/// The hunk for one region: the minimal changed lines plus
/// [`CONTEXT_LINES`] locator lines per side, shed then whole-line
/// truncated to [`HUNK_BYTE_CAP`]. Returns the (possibly truncated) text,
/// the full-text blake3 digest, the truncation flag, and the 1-based
/// first line of the hunk's region in `text`.
#[must_use]
pub fn build_hunk(
    text: &str,
    core_start_line: usize,
    core_end_line: usize,
) -> (String, String, bool, usize) {
    let total_lines = text.matches('\n').count() + 1;
    let core_start = core_start_line.max(1);
    let core_end = core_end_line.min(total_lines).max(core_start);
    let full_start = core_start.saturating_sub(CONTEXT_LINES);
    let full_end = (core_end + CONTEXT_LINES).min(total_lines);
    let (fs, fe) = line_span(text, full_start, full_end);
    let full = &text[fs..fe];
    let digest = blake3::hash(full.as_bytes()).to_hex().to_string();
    if full.len() <= HUNK_BYTE_CAP {
        return (full.to_string(), digest, false, full_start);
    }
    // Shed context first.
    let (cs, ce) = line_span(text, core_start, core_end);
    let core = &text[cs..ce];
    if core.len() <= HUNK_BYTE_CAP {
        return (core.to_string(), digest, true, core_start);
    }
    // Whole-line truncation, keeping the region head (the locator side).
    let mut out = String::new();
    for line in core.split_inclusive('\n') {
        if out.len() + line.len() > HUNK_BYTE_CAP {
            break;
        }
        out.push_str(line);
    }
    (out, digest, true, core_start)
}

// ── event identity ───────────────────────────────────────────────────────

fn blake3_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// The content-addressed event id over the edit's OWN CORE hunk texts —
/// the changed region exactly (`original[orig_span]` / `fixed[fin_span]`,
/// i.e. the applied restore/replacement pair). Per-edit even inside an
/// overlap group; context lines never enter the id.
#[must_use]
pub fn event_id_of(run_id: &str, path: &str, own_pre_full: &str, own_post_full: &str) -> String {
    let mut h = blake3::Hasher::new();
    h.update(run_id.as_bytes());
    h.update(&[0]);
    h.update(path.as_bytes());
    h.update(&[0]);
    h.update(blake3::hash(own_pre_full.as_bytes()).as_bytes());
    h.update(&[0]);
    h.update(blake3::hash(own_post_full.as_bytes()).as_bytes());
    h.finalize().to_hex().to_string()
}

// ── overlap grouping ─────────────────────────────────────────────────────

/// Group edits whose ORIGINAL- or FINAL-coordinate regions intersect
/// (cross-pass nested edits). Returns one index per input edit, pointing
/// at its overlap group's representative (union-find root).
#[must_use]
pub fn overlap_groups(spans: &[EditSpans]) -> Vec<usize> {
    let n = spans.len();
    let mut group_of: Vec<usize> = (0..n).collect();
    let find = |mut x: usize, g: &[usize]| -> usize {
        while g[x] != x {
            x = g[x];
        }
        x
    };
    for i in 0..n {
        for j in (i + 1)..n {
            let intersects = |a: (usize, usize), b: (usize, usize)| a.0 < b.1 && b.0 < a.1;
            if intersects(spans[i].orig, spans[j].orig) || intersects(spans[i].fin, spans[j].fin) {
                let (gi, gj) = (find(i, &group_of), find(j, &group_of));
                if gi != gj {
                    let m = gi.min(gj);
                    group_of[gi] = m;
                    group_of[gj] = m;
                }
            }
        }
    }
    (0..n).map(|i| find(i, &group_of)).collect()
}

// ── git metadata ─────────────────────────────────────────────────────────

/// Git metadata for the capture: `(repo identity, branch, HEAD commit)`.
/// Empty strings when git is unavailable — the caller discloses the skip.
#[must_use]
pub fn git_meta(repo_root: &Path) -> (String, String, String) {
    let run = |args: &[&str]| -> String {
        std::process::Command::new("git")
            .args(args)
            .current_dir(repo_root)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let head_commit = run(&["rev-parse", "HEAD"]);
    if head_commit.is_empty() {
        return (String::new(), String::new(), String::new());
    }
    let branch = run(&["rev-parse", "--abbrev-ref", "HEAD"]);
    let mut repo = run(&["remote", "get-url", "origin"]);
    if repo.is_empty() {
        repo = repo_root.display().to_string();
    }
    (repo, branch, head_commit)
}

/// blake3 hex of the file's bytes at HEAD (`""` when the read fails —
/// the caller marks the row dirty).
#[must_use]
pub fn head_blob_digest(repo_root: &Path, rel_path: &str) -> String {
    std::process::Command::new("git")
        .args(["cat-file", "blob", &format!("HEAD:{rel_path}")])
        .current_dir(repo_root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| blake3_hex(&o.stdout))
        .unwrap_or_default()
}

// ── doc assembly ─────────────────────────────────────────────────────────

/// One per-edit capture input (the seam's per-edit record).
#[derive(Clone, Debug)]
pub struct EditCapture<'a> {
    pub lint_key: &'a str,
    /// The trigger text — the traj row's `shape` half.
    pub shape: &'a str,
    pub outcome: OutcomeKind,
    pub whole_file_revert: bool,
    pub spans: EditSpans,
}

fn build_hunks_for_region(
    original: &str,
    fixed: &str,
    orig_span: (usize, usize),
    fin_span: (usize, usize),
) -> (HunkCapture, HunkCapture) {
    let pre_core_start = line_of_offset(original, orig_span.0);
    let pre_core_end = line_of_offset(original, orig_span.1.saturating_sub(1).min(original.len()));
    let post_core_start = line_of_offset(fixed, fin_span.0);
    let post_core_end = line_of_offset(fixed, fin_span.1.saturating_sub(1).min(fixed.len()));
    (
        build_hunk(original, pre_core_start, pre_core_end),
        build_hunk(fixed, post_core_start, post_core_end),
    )
}

/// Assemble the `ev:` docs for ONE file. `original` is the pre-run text
/// the lane read; `fixed` is the authored post-edit text (pre-fmt — the
/// lane's own applied-edit record, per N5).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn build_docs_for_file(
    run_id: &str,
    rel_path: &str,
    original: &str,
    fixed: &str,
    repo: &str,
    branch: &str,
    head_commit: &str,
    pre_blob_digest: &str,
    head_blob: &str,
    captured_at: u64,
    edits: &[EditCapture<'_>],
) -> Vec<EvidenceDoc> {
    let spans: Vec<EditSpans> = edits.iter().map(|e| e.spans).collect();
    let groups = overlap_groups(&spans);
    // Union region per group, on both sides.
    let mut group_orig: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    let mut group_fin: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for (i, e) in edits.iter().enumerate() {
        let g = groups[i];
        let ent_o = group_orig.entry(g).or_insert(e.spans.orig);
        ent_o.0 = ent_o.0.min(e.spans.orig.0);
        ent_o.1 = ent_o.1.max(e.spans.orig.1);
        let ent_f = group_fin.entry(g).or_insert(e.spans.fin);
        ent_f.0 = ent_f.0.min(e.spans.fin.0);
        ent_f.1 = ent_f.1.max(e.spans.fin.1);
    }
    // Per-edit OWN hunks (the event-id digests) + per-group SHARED hunks
    // (the doc fields for overlap members).
    let own_hunks: Vec<(HunkCapture, HunkCapture)> = edits
        .iter()
        .map(|e| build_hunks_for_region(original, fixed, e.spans.orig, e.spans.fin))
        .collect();
    let mut group_hunks: BTreeMap<usize, (HunkCapture, HunkCapture)> = BTreeMap::new();
    for (g, o) in &group_orig {
        let f = group_fin[g];
        group_hunks.insert(*g, build_hunks_for_region(original, fixed, *o, f));
    }
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, g) in groups.iter().enumerate() {
        members.entry(*g).or_default().push(i);
    }
    let own_ids: Vec<String> = edits
        .iter()
        .map(|e| {
            let pre_core = original.get(e.spans.orig.0..e.spans.orig.1).unwrap_or("");
            let post_core = fixed.get(e.spans.fin.0..e.spans.fin.1).unwrap_or("");
            event_id_of(run_id, rel_path, pre_core, post_core)
        })
        .collect();
    let dirty = head_blob.is_empty() || pre_blob_digest != head_blob;
    let mut docs = Vec::with_capacity(edits.len());
    for (i, e) in edits.iter().enumerate() {
        let g = groups[i];
        let shared = members[&g].len() > 1;
        let (
            (pre_text, pre_digest, pre_trunc, pre_first),
            (post_text, post_digest, post_trunc, post_first),
        ) = if shared {
            group_hunks[&g].clone()
        } else {
            own_hunks[i].clone()
        };
        docs.push(EvidenceDoc {
            v: FORMAT_VERSION,
            row_key12: crate::traj_store::shape_hash(&format!(
                "traj:{}:{}",
                e.lint_key,
                crate::traj_store::shape_hash(e.shape)
            )),
            event_id: own_ids[i].clone(),
            lint_key: e.lint_key.to_string(),
            path: rel_path.to_string(),
            repo: repo.to_string(),
            ref_name: branch.to_string(),
            head_commit: head_commit.to_string(),
            pre_blob_digest: pre_blob_digest.to_string(),
            head_blob_digest: head_blob.to_string(),
            dirty,
            outcome: e.outcome,
            whole_file_revert: e.whole_file_revert,
            pre_hunk: pre_text,
            post_hunk: post_text,
            pre_hunk_full_digest: pre_digest,
            post_hunk_full_digest: post_digest,
            truncated: pre_trunc || post_trunc,
            orig_line: pre_first,
            final_line: post_first,
            shared_with: if shared {
                members[&g]
                    .iter()
                    .filter(|&&j| j != i)
                    .map(|&j| own_ids[j].clone())
                    .collect()
            } else {
                Vec::new()
            },
            disclosed: shared || pre_trunc || post_trunc,
            run_id: run_id.to_string(),
            captured_at,
            seq: 0, // assigned by the writer
        });
    }
    docs.shrink_to_fit();
    docs
}

// ── the writer ───────────────────────────────────────────────────────────

/// Write summary for one capture call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvidenceWriteSummary {
    pub written: u64,
    pub idempotent_hits: u64,
    pub evicted: u64,
    pub undecodable_skipped: u64,
    pub skipped_no_git: u64,
    pub skipped_no_path: u64,
}

impl EvidenceWriteSummary {
    /// The one-line run disclosure (silent when nothing happened).
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "evidence: {} written, {} idempotent, {} evicted, {} undecodable, {} no-git, {} no-path",
            self.written,
            self.idempotent_hits,
            self.evicted,
            self.undecodable_skipped,
            self.skipped_no_git,
            self.skipped_no_path
        )
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// `blake3_12` of the event id — the reservoir rank (deterministic, no
/// RNG; `blake3_12` = the store's own first-12-hex convention).
#[must_use]
pub fn reservoir_rank(event_id: &str) -> String {
    let mut h = blake3::Hasher::new();
    h.update(event_id.as_bytes());
    let hex = h.finalize().to_hex().to_string();
    hex[..12].to_string()
}

/// The caps decision over one (row, kind) family: the survivors among
/// `existing + new`. Write-once: an existing record under the new doc's
/// `event_id` must be serde-equal (`Ok(Some(idempotent))`) or divergent
/// (`Err`) — the capture refuses loud. Returns the docs to put (with the
/// assigned `seq`) and the event ids to delete. Deterministic in the SET:
/// first [`EV_KEEP_FIRST`] by `(seq, event_id)`, then the
/// [`EV_RESERVOIR`] lowest-`reservoir_rank` over the rest.
///
/// # Errors
///
/// The write-once divergence refusal (an existing record under the same
/// `event_id` with different content — the seq excluded, bookkeeping is
/// not evidence).
pub fn enforce_caps(
    existing: &[EvidenceDoc],
    new: &EvidenceDoc,
) -> Result<(Vec<EvidenceDoc>, Vec<String>, bool), String> {
    if let Some(prev) = existing.iter().find(|d| d.event_id == new.event_id) {
        // Write-once is over the CAPTURE CONTENT, never the writer-assigned
        // sequence — the seq is bookkeeping, not evidence.
        let mut a = prev.clone();
        let mut b = new.clone();
        a.seq = 0;
        b.seq = 0;
        if a == b {
            return Ok((Vec::new(), Vec::new(), true));
        }
        return Err(format!(
            "traj-evidence: divergence refusal \u{2014} event {} exists with different content (write-once law)",
            new.event_id
        ));
    }
    if existing.len() < EV_KEEP_FIRST + EV_RESERVOIR {
        let mut out = new.clone();
        out.seq = existing.iter().map(|d| d.seq).max().unwrap_or(0) + 1;
        return Ok((vec![out], Vec::new(), false));
    }
    let mut by_seq: Vec<&EvidenceDoc> = existing.iter().collect();
    by_seq.sort_by_key(|d| (d.seq, d.event_id.clone()));
    let mut rest: Vec<&EvidenceDoc> = by_seq.iter().skip(EV_KEEP_FIRST).copied().collect();
    let first: Vec<&EvidenceDoc> = by_seq.into_iter().take(EV_KEEP_FIRST).collect();
    rest.push(new);
    rest.sort_by_key(|d| reservoir_rank(&d.event_id));
    rest.truncate(EV_RESERVOIR);
    let mut survivors: std::collections::HashSet<&str> =
        first.iter().map(|d| d.event_id.as_str()).collect();
    for d in &rest {
        survivors.insert(d.event_id.as_str());
    }
    let mut puts = Vec::new();
    let mut dels = Vec::new();
    if survivors.contains(new.event_id.as_str()) {
        let mut out = new.clone();
        out.seq = existing.iter().map(|d| d.seq).max().unwrap_or(0) + 1;
        puts.push(out);
    }
    for d in existing {
        if !survivors.contains(d.event_id.as_str()) {
            dels.push(d.event_id.clone());
        }
    }
    Ok((puts, dels, false))
}

// ── the seam helper (--fix --verify lane) ────────────────────────────

/// Capture + record the landing evidence for one `--fix --verify` run:
/// per-file docs from the lane's own applied-edit record, then the capped
/// write. Runs AFTER the last verify round's per-batch kept/reverted
/// derivation (the `batch_state` zip) — the capture never touches the
/// review state; refine stays the store's single writer.
///
/// # Errors
///
/// The store's write-once divergence refusal and KV put/delete failures —
/// best-effort by contract: the caller logs and the fix lane continues.
// The batch_state element type is the heal bin's own local shape (the
// per-batch `(reverted_lines, whole)` zip); a BuildHasher generic would
// infect the whole call chain for zero capability.
#[allow(clippy::implicit_hasher)]
#[cfg(feature = "fix_verify")]
pub fn capture_and_record(
    store: &crate::traj_store::TrajStore,
    run_id: &str,
    batches: &[crate::fix_verify::FileEditSet],
    batch_state: &[(std::collections::HashSet<usize>, bool)],
    spans_by_file: &[Vec<EditSpans>],
) -> Result<EvidenceWriteSummary, String> {
    let mut sum = EvidenceWriteSummary::default();
    let Some(root) = store.repo_root().map(std::path::Path::to_path_buf) else {
        sum.skipped_no_git = u64::try_from(batches.len()).unwrap_or(u64::MAX);
        return Ok(sum);
    };
    let (repo, branch, head_commit) = git_meta(&root);
    if head_commit.is_empty() {
        sum.skipped_no_git = u64::try_from(batches.len()).unwrap_or(u64::MAX);
        return Ok(sum);
    }
    let captured_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    for (idx, b) in batches.iter().enumerate() {
        let Some(spans) = spans_by_file.get(idx) else {
            continue;
        };
        if b.edits.is_empty() || spans.len() != b.edits.len() {
            continue;
        }
        let rel_path = store.src_path_of(&b.path);
        if rel_path.is_empty() {
            sum.skipped_no_path += 1;
            continue;
        }
        let pre_blob = blake3_hex(b.original.as_bytes());
        let head_blob = head_blob_digest(&root, &rel_path);
        let (reverted_lines, whole) = &batch_state[idx];
        let edits: Vec<EditCapture<'_>> = b
            .edits
            .iter()
            .zip(spans.iter())
            .map(|(e, sp)| EditCapture {
                lint_key: &e.rule_id,
                shape: &e.restore,
                outcome: if *whole || reverted_lines.contains(&e.final_line) {
                    OutcomeKind::Reverted
                } else {
                    OutcomeKind::Kept
                },
                whole_file_revert: *whole,
                spans: *sp,
            })
            .collect();
        let docs = build_docs_for_file(
            run_id,
            &rel_path,
            &b.original,
            &b.fixed,
            &repo,
            &branch,
            &head_commit,
            &pre_blob,
            &head_blob,
            captured_at,
            &edits,
        );
        let s = store.record_evidence(&docs)?;
        sum.written += s.written;
        sum.idempotent_hits += s.idempotent_hits;
        sum.evicted += s.evicted;
        sum.undecodable_skipped += s.undecodable_skipped;
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sp(start: usize, end: usize, replacement: &str) -> SourceEdit {
        SourceEdit {
            start,
            end,
            replacement: replacement.to_string(),
        }
    }

    #[test]
    fn demote_parse_is_exact_literal() {
        assert!(evidence_enabled_for(None));
        assert!(evidence_enabled_for(Some("1")));
        assert!(evidence_enabled_for(Some("on")));
        assert!(evidence_enabled_for(Some("false")));
        assert!(!evidence_enabled_for(Some("0")));
    }

    #[test]
    fn unmap_pure_shift() {
        let splices = vec![sp(10, 12, "abcd")]; // +2 bytes
        assert_eq!(unmap_through_splices(22, &splices), 20);
        assert_eq!(unmap_through_splices(5, &splices), 5);
        // Deletion shifts the other way.
        let del = vec![sp(10, 20, "")]; // −10 bytes
        assert_eq!(unmap_through_splices(25, &del), 35);
    }

    #[test]
    fn unmap_inside_replacement_clamps() {
        let splices = vec![sp(10, 20, "xyz")]; // 10-byte region → 3 bytes
        // Output 10..13 is the replacement; 11 has no unique pre-image.
        assert_eq!(unmap_through_splices(11, &splices), 10);
        // After the replacement the net is −7: output 15 → input 22.
        assert_eq!(unmap_through_splices(15, &splices), 22);
    }

    #[test]
    fn round_trip_forward_inverse() {
        let splices = vec![sp(4, 8, "longreplacement")];
        for q in [20usize, 30, 41] {
            let fwd = crate::edit_emitter::map_through_splices(q, &splices);
            assert_eq!(unmap_through_splices(fwd, &splices), q, "q={q}");
        }
    }

    #[test]
    fn span_to_original_via_earlier_pass() {
        // "longreplacement" is 15 bytes → pass 0's net is +11. The span
        // (30, 32) is in PASS-1 INPUT coordinates (pass_to_original
        // inverts only EARLIER passes — its own pass's splice is not
        // applied to it); pass-0 output ≥ 19 inverts by −11 → (19, 21).
        let p0 = vec![sp(4, 8, "longreplacement")];
        let passes = vec![p0, vec![sp(30, 32, "Z")]];
        assert_eq!(span_to_original((30, 32), &passes, 1), (19, 21));
        // Forward through its OWN pass: the span IS its own splice's region
        // → the image collapses onto the replacement (authority follows
        // replacement — the edit's post-image is its replacement text).
        assert_eq!(span_to_final((30, 32), &passes, 1), (30, 31));
    }

    #[test]
    fn unmap_span_segment_walk() {
        // Output: [0,10) gap, [10,13) repl, [13,∞) gap. Span (5, 15)
        // covers gap(5..10) + repl(10..13) + gap(13..15) → union bounding
        // box (5, 22): gaps invert to (5..10) and (20..22), the splice
        // collapses onto its input span (10..20).
        let splices = vec![sp(10, 20, "xyz")];
        let (lo, hi) = unmap_span_through_splices((5, 15), &splices);
        assert_eq!((lo, hi), (5, 22));
        // Pure-gap span.
        assert_eq!(unmap_span_through_splices((2, 8), &splices), (2, 8));
    }

    use std::fmt::Write as _;

    #[test]
    fn hunk_context_and_cap() {
        let mut text = String::new();
        for i in 0..20 {
            let _ = writeln!(text, "line{i:02}");
        }
        let (h, digest, trunc, first) = build_hunk(&text, 10, 10);
        assert!(!trunc);
        assert_eq!(first, 7); // 10 − 3 context
        // Lines 7..=13; the region's final newline is excluded (exclusive
        // end at the 13th newline) → 6 embedded newlines, no trailing.
        assert_eq!(h.matches('\n').count(), 6);
        assert!(h.starts_with("line06\n"));
        assert!(h.ends_with("line12"));
        assert_eq!(digest, blake3::hash(h.as_bytes()).to_hex().to_string());
        // Oversized core → whole-line truncation at the cap; the full
        // digest still covers the WHOLE region (lines max(1,2−3)..=total —
        // the entire file here, minus its trailing newline).
        let mut big = String::new();
        let mut n = 0;
        while big.len() < HUNK_BYTE_CAP + 500 {
            big.push_str("row 0123456789abcdef0123456789abcdef0123456789abcdef\n");
            n += 1;
        }
        let (h2, digest2, trunc2, _f2) = build_hunk(&big, 2, n);
        assert!(trunc2);
        assert!(h2.len() <= HUNK_BYTE_CAP);
        // The region touches EOF: total_lines counts the phantom line
        // after the trailing newline, so the full hunk extends to the
        // text end — the trailing newline INCLUDED.
        assert_eq!(digest2, blake3::hash(big.as_bytes()).to_hex().to_string());
    }

    #[test]
    fn event_id_is_content_addressed_and_stable() {
        let a = event_id_of("run1", "src/x.rs", "pre", "post");
        let b = event_id_of("run1", "src/x.rs", "pre", "post");
        let c = event_id_of("run2", "src/x.rs", "pre", "post");
        let d = event_id_of("run1", "src/y.rs", "pre", "post");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, d);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn overlap_group_nests_cross_pass_edits() {
        let e1 = EditSpans {
            orig: (10, 20),
            fin: (10, 16),
        };
        let e2 = EditSpans {
            orig: (12, 15),
            fin: (11, 13),
        };
        let e3 = EditSpans {
            orig: (100, 110),
            fin: (95, 105),
        };
        let g = overlap_groups(&[e1, e2, e3]);
        assert_eq!(g[0], g[1]);
        assert_ne!(g[2], g[0]);
    }

    #[test]
    fn docs_carry_field_set_and_distinct_ids() {
        let original = "alpha beta gamma delta epsilon\nsecond line\nthird\n";
        let fixed = "alpha REPLACED epsilon\nsecond line\nthird\n";
        let edits = [
            EditCapture {
                lint_key: "clippy:beta",
                shape: "beta gamma delta",
                outcome: OutcomeKind::Kept,
                whole_file_revert: false,
                spans: EditSpans {
                    orig: (6, 22),
                    fin: (6, 15),
                },
            },
            EditCapture {
                lint_key: "clippy:other",
                shape: "second",
                outcome: OutcomeKind::Reverted,
                whole_file_revert: false,
                spans: EditSpans {
                    orig: (32, 38),
                    fin: (23, 29),
                },
            },
        ];
        let docs = build_docs_for_file(
            "run-1",
            "src/x.rs",
            original,
            fixed,
            "https://example/repo",
            "main",
            "abc123",
            "digest_pre",
            "digest_pre",
            1700,
            &edits,
        );
        assert_eq!(docs.len(), 2);
        assert_ne!(docs[0].event_id, docs[1].event_id);
        assert!(!docs[0].dirty);
        assert_eq!(docs[0].outcome, OutcomeKind::Kept);
        assert_eq!(docs[1].outcome, OutcomeKind::Reverted);
        assert_eq!(docs[0].row_key12.len(), 12);
        assert!(docs[0].pre_hunk.contains("alpha"));
        assert!(docs[0].post_hunk.contains("REPLACED"));
        assert!(!docs[0].disclosed);
        assert_eq!(docs[0].shared_with, [] as [std::string::String; 0]);
    }

    #[test]
    fn shared_overlap_group_names_both_ids_and_carries_union_hunk() {
        // 30 lines of 28 bytes; line 10 (0-based) spans bytes 280..308.
        let mut original = String::new();
        for i in 0..30 {
            let _ = writeln!(original, "orig{i:02} filler filler filler");
        }
        let fixed = original.replace("orig10 filler", "EDIT10-ONE EDIT10-TWO");
        // Edit 1 replaced "orig10 filler" (orig 280..293) → its 21-byte
        // replacement at fin 280..301. Edit 2 (a later pass) nested INSIDE
        // edit 1's regions: orig (283, 290) ⊂ (280, 293), fin (283, 293)
        // ⊂ (280, 301) — both sides intersect → one overlap group.
        let edits = [
            EditCapture {
                lint_key: "a",
                shape: "orig10 filler",
                outcome: OutcomeKind::Kept,
                whole_file_revert: false,
                spans: EditSpans {
                    orig: (280, 293),
                    fin: (280, 301),
                },
            },
            EditCapture {
                lint_key: "b",
                shape: "EDIT10-ONE",
                outcome: OutcomeKind::Kept,
                whole_file_revert: false,
                spans: EditSpans {
                    orig: (283, 290),
                    fin: (283, 293),
                },
            },
        ];
        let docs = build_docs_for_file(
            "run", "f.rs", &original, &fixed, "r", "main", "c", "pd", "hd", 1, &edits,
        );
        assert_eq!(docs.len(), 2);
        assert_ne!(docs[0].event_id, docs[1].event_id, "per-edit core ids");
        assert_eq!(docs[0].shared_with, vec![docs[1].event_id.clone()]);
        assert_eq!(docs[1].shared_with, vec![docs[0].event_id.clone()]);
        assert!(docs[0].disclosed && docs[1].disclosed);
        assert_eq!(docs[0].pre_hunk, docs[1].pre_hunk, "shared union hunk");
        assert_eq!(docs[0].post_hunk, docs[1].post_hunk);
        // The pre side comes from the ORIGINAL; the replacement text only
        // exists on the post side.
        assert!(docs[0].pre_hunk.contains("orig10 filler"));
        assert!(docs[0].post_hunk.contains("EDIT10-ONE EDIT10-TWO"));
    }

    #[test]
    fn caps_keep_first_k_then_reservoir_deterministically() {
        let mut existing: Vec<EvidenceDoc> = (0..EV_KEEP_FIRST + EV_RESERVOIR)
            .map(|i| test_doc(&format!("ev-{i:04}"), OutcomeKind::Kept))
            .collect();
        for (i, d) in existing.iter_mut().enumerate() {
            d.seq = i as u64 + 1;
        }
        let new = test_doc("ev-0999", OutcomeKind::Kept);
        let (puts, dels, idem) = enforce_caps(&existing, &new).expect("caps");
        assert!(!idem);
        // First-K by seq always survives.
        for i in 0..EV_KEEP_FIRST {
            assert!(
                !dels.contains(&format!("ev-{i:04}")),
                "first-K evicted at {i}"
            );
        }
        // Exactly one slot freed: 33 candidates for 32 slots — the
        // eviction lands on an existing record either way (a declined
        // new record was never written, so it cannot appear in dels).
        assert_eq!(dels.len(), 1);
        // A surviving new record carries the family-max + 1 sequence.
        if let Some(p) = puts.first() {
            assert_eq!(p.event_id, "ev-0999");
            assert_eq!(p.seq, existing.len() as u64 + 1);
        }
        // Determinism: the same family decides identically.
        let again = enforce_caps(&existing, &new).expect("caps again");
        assert_eq!(again.0, puts);
        assert_eq!(again.1, dels);
    }

    #[test]
    fn caps_are_per_kind_by_construction() {
        // The family key includes the kind, so a kept-family decision never
        // sees reverted records — enforced by the writer's grouping; here
        // we pin that the doc's kind round-trips through serde so grouping
        // by as_str() is lossless.
        assert_eq!(OutcomeKind::Kept.as_str(), "kept");
        assert_eq!(OutcomeKind::Reverted.as_str(), "reverted");
        assert_eq!(OutcomeKind::Declined.as_str(), "declined");
    }

    /// The shared doc factory (event id = the index; everything else
    /// constant).
    fn test_doc(event_id: &str, outcome: OutcomeKind) -> EvidenceDoc {
        EvidenceDoc {
            v: FORMAT_VERSION,
            event_id: event_id.to_string(),
            row_key12: "row123".into(),
            lint_key: "x".into(),
            path: "p".into(),
            repo: "r".into(),
            ref_name: "main".into(),
            head_commit: "c".into(),
            pre_blob_digest: "d".into(),
            head_blob_digest: "d".into(),
            dirty: false,
            outcome,
            whole_file_revert: false,
            pre_hunk: "a".into(),
            post_hunk: "b".into(),
            pre_hunk_full_digest: "pd".into(),
            post_hunk_full_digest: "qd".into(),
            truncated: false,
            orig_line: 1,
            final_line: 1,
            shared_with: vec![],
            disclosed: false,
            run_id: "r".into(),
            captured_at: 5,
            seq: 0,
        }
    }

    #[test]
    fn store_writer_caps_write_once_and_never_touches_traj() {
        let dir = std::env::temp_dir().join(format!(
            "i722_ev_store_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let (store, _bad) = crate::traj_store::TrajStore::open(&dir).expect("open");
        // The golden gate: evidence writes never touch the traj: family.
        assert!(store.is_empty(), "pre-existing traj rows");

        // 1. Under cap: one write, traj: count still 0.
        let s = store
            .record_evidence(&[test_doc("ev-a", OutcomeKind::Kept)])
            .expect("write 1");
        assert_eq!(s.written, 1);
        assert_eq!(store.len(), 0);

        // 2. Idempotent re-put of the same event.
        let s = store
            .record_evidence(&[test_doc("ev-a", OutcomeKind::Kept)])
            .expect("write 2");
        assert_eq!(s.idempotent_hits, 1);
        assert_eq!(s.written, 0);

        // 3. Divergence refuses the capture loud.
        let mut diverged = test_doc("ev-a", OutcomeKind::Kept);
        diverged.post_hunk = "CHANGED".into();
        assert!(store.record_evidence(&[diverged]).is_err());

        // 4. Per-kind caps: fill the kept family past the cap; the reverted
        // family stays untouched by kept-family eviction.
        let n = EV_KEEP_FIRST + EV_RESERVOIR + 8;
        let kept: Vec<EvidenceDoc> = (0..n)
            .map(|i| test_doc(&format!("k-{i:04}"), OutcomeKind::Kept))
            .collect();
        let sk = store.record_evidence(&kept).expect("write kept wave");
        // Net kept-family growth = CAP − 1 ("ev-a" already sat in the
        // same (row, kept) family).
        assert_eq!(
            sk.written - sk.evicted,
            (EV_KEEP_FIRST + EV_RESERVOIR) as u64 - 1
        );
        // One reverted record: its family is empty — it writes fresh.
        let sr = store
            .record_evidence(&[test_doc("r-0000", OutcomeKind::Reverted)])
            .expect("write reverted");
        assert_eq!(sr.written, 1);
        assert_eq!(sr.evicted, 0, "per-kind isolation");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dump_evidence_round_trips_recorded_docs() {
        // Train 722 T2's read seam: record → dump_evidence → the same
        // docs back, `traj:` never touched (the dump scans the ev: prefix).
        let dir = std::env::temp_dir().join(format!(
            "i722_ev_dump_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let (store, _bad) = crate::traj_store::TrajStore::open(&dir).expect("open");
        let docs = vec![
            test_doc("d-1", OutcomeKind::Kept),
            test_doc("d-2", OutcomeKind::Reverted),
        ];
        let s = store.record_evidence(&docs).expect("write");
        assert_eq!(s.written, 2);
        assert_eq!(store.len(), 0, "traj: family untouched");
        let (dumped, total) = store.dump_evidence();
        assert_eq!(total, 2);
        assert_eq!(dumped.len(), 2);
        let mut ids: Vec<&str> = dumped.iter().map(|d| d.event_id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, vec!["d-1", "d-2"]);
        for d in &dumped {
            let origin = docs
                .iter()
                .find(|o| o.event_id == d.event_id)
                .expect("origin doc");
            // `seq` is the writer's bookkeeping (enforce_caps assigns it on
            // write; the digest law zeroes it) — the round trip preserves
            // the record modulo seq, never the caller's seq value.
            let mut got = d.clone();
            let mut want = origin.clone();
            got.seq = 0;
            want.seq = 0;
            assert_eq!(got, want, "round trip preserves the record modulo seq");
        }
        // The read seam is deterministic: a second dump is byte-identical
        // (one frozen read for the train builder's verdict input).
        let (again, total_again) = store.dump_evidence();
        assert_eq!(total_again, total);
        assert_eq!(dumped, again, "two dumps are byte-identical");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "fix_verify")]
    #[test]
    fn seam_helper_skips_cleanly_without_git() {
        // A temp-dir store has no repo root → the skip counts, no error.
        let dir = std::env::temp_dir().join(format!(
            "i722_ev_nogit_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let (store, _bad) = crate::traj_store::TrajStore::open(&dir).expect("open");
        let batch = crate::fix_verify::FileEditSet {
            path: dir.join("x.rs"),
            original: "a\n".into(),
            fixed: "b\n".into(),
            edits: vec![crate::fix_verify::EditAtLine {
                rule_id: "r".into(),
                final_line: 1,
                replacement: "b".into(),
                restore: "a".into(),
                rejected: vec![],
            }],
        };
        let state = vec![(std::collections::HashSet::new(), false)];
        let s = capture_and_record(&store, "run", &[batch], &state, &[]).expect("skip");
        assert_eq!(s.skipped_no_git, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn idempotent_rewrite_and_divergence_refusal() {
        let base = test_doc("same", OutcomeKind::Kept);
        let (puts, dels, idem) =
            enforce_caps(std::slice::from_ref(&base), &base).expect("idempotent");
        assert!(idem && puts.is_empty() && dels.is_empty());
        let mut other = test_doc("same", OutcomeKind::Kept);
        other.post_hunk = "CHANGED".into();
        assert!(enforce_caps(&[base], &other).is_err(), "divergence refuses");
    }

    #[test]
    fn doc_json_round_trip() {
        let doc = EvidenceDoc {
            v: FORMAT_VERSION,
            event_id: "e".into(),
            row_key12: "r12".into(),
            lint_key: "l".into(),
            path: "p.rs".into(),
            repo: "https://x".into(),
            ref_name: "develop".into(),
            head_commit: "c".into(),
            pre_blob_digest: "a".into(),
            head_blob_digest: "a".into(),
            dirty: false,
            outcome: OutcomeKind::Reverted,
            whole_file_revert: true,
            pre_hunk: "p".into(),
            post_hunk: "q".into(),
            pre_hunk_full_digest: "pd".into(),
            post_hunk_full_digest: "qd".into(),
            truncated: false,
            orig_line: 3,
            final_line: 4,
            shared_with: vec!["other".into()],
            disclosed: true,
            run_id: "run".into(),
            captured_at: 9,
            seq: 1,
        };
        let s = serde_json::to_string(&doc).expect("encode");
        let back: EvidenceDoc = serde_json::from_str(&s).expect("decode");
        assert_eq!(back, doc);
        assert!(s.contains("\"reverted\""));
        assert!(s.contains("\"whole_file_revert\":true"));
    }
}
