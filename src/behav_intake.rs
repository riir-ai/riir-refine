//! Plan 462 T5.1 — the behavioral-divergence intake: the self-evolve
//! flywheel's evidence leg. Every behavioral divergence revert lands ONE
//! content-addressed row in the SAME `--misses` intake tree the corpus-gap
//! and steer lanes ride — `.refine/misses/behav/` — never a second intake
//! (the `corpus_gap` shape: `exists()` idempotency on a digest-named row,
//! newest-first `misses_section`, report-only).
//!
//! ## The identity laws (G5)
//!
//! The idempotency KEY carries the EDIT SITE and the battery:
//! `blake3(rule_id, path, digest(pre-edit text), digest(post-edit text),
//! battery_digest)`. The counterexample digest is a SEPARATE grouping
//! field, so two divergences of the same rule + counterexample at
//! DIFFERENT sites are TWO rows (never merged into a false "drop"), while
//! re-running the same divergence at the same site writes nothing new.
//! Falsifiers, both explicit: a divergence with no row = dropped evidence
//! (the flywheel is broken — never a pass); two rows for one divergence =
//! duplicated evidence — never a pass.
//!
//! ## The outcome field
//!
//! The row is ALWAYS written at revert time (before any steer turn) with
//! `outcome: reverted`, updated to `steer-corrected` when the T3 steer
//! loop later rescues the edit, or `steer-refused` when it does not — so
//! the G5 count and the T5.3 per-rule divergence rate count the fixes
//! later corrected.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::fix_verify::BehavCounterexample;

/// Where the behavioral-divergence intake rows land — one lane of the same
/// `--misses` tree the corpus-gap and steer lanes ride.
#[must_use]
pub fn events_dir(root: &Path) -> PathBuf {
    root.join(".refine").join("misses").join("behav")
}

/// The idempotency key: `blake3(rule_id ‖ path ‖ digest(pre) ‖ digest(post)
/// ‖ battery_digest)` — the EDIT SITE and the battery, per the G5 law.
/// `pre` is the pre-edit file text, `post` the post-edit text (the state
/// that was reverted FROM).
#[must_use]
pub fn divergence_key(
    rule_id: &str,
    path: &Path,
    pre: &str,
    post: &str,
    battery_digest: &str,
) -> String {
    let mut h = blake3::Hasher::new();
    h.update(b"p462-behav-div-v1");
    h.update(rule_id.as_bytes());
    h.update(b"\0");
    h.update(path.to_string_lossy().as_bytes());
    h.update(b"\0");
    h.update(blake3::hash(pre.as_bytes()).as_bytes());
    h.update(blake3::hash(post.as_bytes()).as_bytes());
    h.update(battery_digest.as_bytes());
    h.finalize().to_hex().to_string()
}

/// The counterexample digest — the SEPARATE grouping field: two rows with
/// the same rule + counterexample at different sites group by this, never
/// by their (different) idempotency keys.
#[must_use]
pub fn counterexample_digest(cx: &BehavCounterexample) -> String {
    let mut h = blake3::Hasher::new();
    h.update(cx.input.as_bytes());
    h.update(b"\0");
    h.update(cx.original.as_bytes());
    h.update(b"\0");
    h.update(cx.candidate.as_bytes());
    h.update(b"\0");
    h.update(cx.battery_digest.as_bytes());
    h.finalize().to_hex().to_string()
}

/// One divergence revert's row. Emits idempotently: the same key writes
/// nothing new (the same site re-run = one row); a different site's key
/// starts a fresh row (two rows for one rule + counterexample at two
/// sites — the G5 law, never merged). Returns `(path, created)`.
///
/// # Errors
///
/// [`std::io::Error`] on any filesystem failure.
pub fn emit_divergence_row(
    root: &Path,
    rule_id: &str,
    path: &Path,
    pre: &str,
    post: &str,
    cx: &BehavCounterexample,
) -> std::io::Result<(PathBuf, bool)> {
    let key = divergence_key(rule_id, path, pre, post, &cx.battery_digest);
    let dir = events_dir(root);
    std::fs::create_dir_all(&dir)?;
    let row_path = dir.join(format!("{rule_id}-{}.md", &key[..12]));
    if row_path.exists() {
        return Ok((row_path, false));
    }
    let cx_digest = counterexample_digest(cx);
    let body = format!(
        "# behavioral divergence — {rule_id}\n\n\
         - **file:** {path}\n\
         - **outcome:** reverted\n\
         - **battery:** {bd}\n\
         - **counterexample digest:** {cx_digest} (grouping field — same rule + counterexample\n\
           at another site is a DIFFERENT row under its own key)\n\
         - **key:** {key} (rule ‖ path ‖ digest(pre) ‖ digest(post) ‖ battery — idempotent per site)\n\
         - **captured:** at revert time, before any steer turn (Plan 462 T5.1)\n\n\
         The fix compiled but computed differently over the refuter's battery:\n\n\
         ```\n\
         input:      {input}\n\
         original:   {original}\n\
         candidate:  {candidate}\n\
         ```\n\n\
         Outcome lifecycle: `reverted` here; `steer-corrected` when the steer loop\n\
         rescues the edit under guidance; `steer-refused` when it does not. The\n\
         per-rule divergence readout (T5.3) joins on this field.\n",
        bd = cx.battery_digest,
        input = cx.input,
        original = cx.original,
        candidate = cx.candidate,
        cx_digest = cx_digest,
        key = key,
        path = path.display(),
    );
    // Atomic publish: tmp + rename so a crash never leaves a partial row.
    let tmp = dir.join(format!(
        ".{rule_id}-{}.tmp-{}",
        &key[..12],
        std::process::id()
    ));
    std::fs::write(&tmp, &body)?;
    std::fs::rename(&tmp, &row_path)?;
    Ok((row_path, true))
}

/// Update a row's outcome field (`reverted` → `steer-corrected` /
/// `steer-refused`) once the steer loop resolves the case. A row already in
/// the terminal state is left unchanged (a rescue re-run is not a second
/// event). Returns `true` when the field moved.
///
/// # Errors
///
/// [`std::io::Error`] on any filesystem failure.
pub fn record_outcome(
    root: &Path,
    key12: &str,
    rule_id: &str,
    outcome: &str,
) -> std::io::Result<bool> {
    let row_path = events_dir(root).join(format!("{rule_id}-{key12}.md"));
    let body = std::fs::read_to_string(&row_path)?;
    if !body.contains("- **outcome:** reverted\n") {
        return Ok(false); // already terminal — never a second event
    }
    let updated = body.replacen(
        "- **outcome:** reverted\n",
        &format!("- **outcome:** {outcome}\n"),
        1,
    );
    std::fs::write(&row_path, updated)?;
    Ok(true)
}

/// The `--misses` printer's behavioral-divergence section — same table
/// shape and newest-first order as the corpus-gap lane. `None` when nothing
/// is queued (the printer skips silently, the corpus-delta noise law).
#[must_use]
pub fn misses_section(root: &Path, limit: Option<usize>) -> Option<String> {
    let dir = events_dir(root);
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut rows: Vec<(String, String, String, Option<std::time::SystemTime>)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        // `{rule_id}-{key12}.md` — the row name IS the data.
        let name = path.file_name()?.to_string_lossy().to_string();
        let stem = name.strip_suffix(".md")?;
        let Some((rule, key)) = stem.rsplit_once('-') else {
            continue;
        };
        if key.len() != 12 {
            continue;
        }
        // The outcome field rides the row body (the lifecycle state).
        let outcome = std::fs::read_to_string(&path)
            .ok()
            .and_then(|b| {
                b.lines()
                    .find(|l| l.starts_with("- **outcome:** "))
                    .map(|l| l.trim_start_matches("- **outcome:** ").to_string())
            })
            .unwrap_or_else(|| "unknown".to_string());
        let mtime = entry.metadata().ok().and_then(|m| m.modified().ok());
        rows.push((rule.to_string(), key.to_string(), outcome, mtime));
    }
    if rows.is_empty() {
        return None;
    }
    rows.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.0.cmp(&b.0)));

    let total = rows.len();
    let reverted = rows.iter().filter(|(_, _, o, _)| o == "reverted").count();
    let corrected = rows
        .iter()
        .filter(|(_, _, o, _)| o == "steer-corrected")
        .count();
    let mut out = String::with_capacity(128 + rows.len() * 48);
    let _ = writeln!(
        out,
        "## Behavioral-divergence intake (Plan 462 T5.1)\n\
         \n\
         {total} queued divergence row(s) — {reverted} reverted, {corrected} steer-corrected — {}\n\
         One row per (rule, edit site, battery): a re-run at the same site queues nothing.\n\
         \n\
         | rank | rule | key | outcome |\n|---|---|---|---|",
        dir.display(),
    );
    for (i, (rule, key, outcome, _)) in rows.iter().enumerate() {
        if let Some(n) = limit {
            if i >= n {
                break;
            }
        }
        let _ = writeln!(out, "| {} | {rule} | {key} | {outcome} |", i + 1);
    }
    Some(out)
}
