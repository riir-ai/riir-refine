//! The clippy-fed oracle anchor feed (the 2026-09-13 retrieval-miss intake).
//!
//! `--suggest` ranks spans by corpus similarity alone; the intake's miss —
//! a real `collapsible_if` finding at riir-dapps `tests/art_chaos.rs:320`
//! (the rule exists, the proposer shape matches, but the chunk's top-k
//! never surfaced it while 9 heuristic candidates on unflagged spans did)
//! — is the top-N gate eating a true positive. When a KNOWN finding set
//! exists (the caller ran real clippy), those diagnostics are ground
//! truth and must be force-included AHEAD of similarity ranking, never
//! subject to it. The mirror datum — heuristic candidates where clippy is
//! silent — is the false-positive side of the same coin; spans a feed
//! covers without a diagnostic get the `heuristic` marker (see
//! [`LatentMatcher::suggest_file_anchored`]).
//!
//! The feed is clippy's own `--message-format=json` stream (JSON lines).
//! Since Issue 113 (the auto-oracle, 2026-09-16) the healer SPAWNS clippy
//! itself when a scanning run targets a cargo project and no manual feed
//! was given — default features, loud status lines, `RIIR_REFINE_AUTO_ORACLE=0`
//! restores the old never-spawn posture (see [`crate::clippy_oracle`]).
//! Toolchain and target-dir discipline stay the caller's environment; a
//! manual `--clippy-json` still wins outright. Before that the oracle was
//! manual-only, and the owner's finding was sharp: a gain path that exists
//! only behind a flag nobody discovers is not a gain path — the auto-oracle
//! must do every good for the user (the auto-login/auto-sync
//! precedent).
//! Only what anchoring needs is parsed: the primary-span file + line and
//! the `clippy::*` code — plus the NAMED rustc-builtin allowlist
//! ([`RUSTC_LINT_LANE_ALLOWLIST`], the Tier-1 residual-closure batch,
//! verdict C1). Every other non-`clippy::` code is still ignored — rustc
//! lints have no corpus rules, so feeding them would only manufacture
//! `anchored_missing` noise; a rustc builtin joins the allowlist only
//! when its own suggestion is a single-part `MachineApplicable` rewrite
//! this lane can gate by shape.
//!
//! The `--fix-compile` driver needs no feed of this kind: its candidate
//! spans ARE diagnostic locations by construction (driver-based, not
//! retrieval). This module serves the retrieval lane only.
//!
//! Parse idiom: per-line [`serde_json::Value`], mirroring
//! `clippy_oracle::parse_verdict` (the repo's established cargo-JSON
//! reader) — tolerant of format drift, strict about the fields that
//! matter.
//!
//! ## The fix lane consumes suggestions (P21, 2026-09-14)
//!
//! A diagnostic's help children can carry a `MachineApplicable` suggestion
//! — the probe-measured shape for `unnecessary_map_or` (clippy 1.98) is a
//! TWO-PART suggestion inside ONE child: `map_or` → `is_some_and` plus a
//! deletion of `false, `, with the `(` gap kept. [`parse_clippy_feed`]
//! captures those parts as [`FeedSuggestion`], and [`oracle_edits`] merges
//! them into ONE atomic edit (gap text preserved verbatim — rustc multipart
//! suggestions keep gap bytes unchanged by construction) for the `--fix`
//! lane. This closes the P15 residue — receivers `receiver_kind` cannot
//! classify parse-only (`.min()` chains, `File::open`, `.as_ref()`), where
//! our type-blind proposer refuses (E0599-unsafe) but clippy's suggestion
//! is type-aware and exact. Lints outside the fix lane's set are never
//! consumed — the healer stays a corpus-rule engine, not a generic
//! `cargo clippy --fix` re-run. The ONE lint whose suggestion clippy itself
//! gets wrong on a live shape is guarded: `useless_format` on an
//! escape-carrying literal (P23) — see the refusal list on [`oracle_edits`].

/// One real clippy finding, reduced to what anchoring needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClippyDiagnostic {
    /// Source file as clippy printed it (cargo convention:
    /// workspace-relative, `/`-separated; normalized from `\` on load).
    pub file: String,
    /// 1-based line of the diagnostic's primary span.
    pub line: usize,
    /// The lint name without the `clippy::` prefix (`collapsible_if`).
    pub lint: String,
    /// The primary span's byte range `(byte_start, byte_end)` in the file
    /// clippy ran on — the coordinates the repo-posture gate matches edits
    /// against (same lint + overlapping span). `None` when the feed's span
    /// row lacked byte offsets (never in real cargo JSON; defensive).
    pub span: Option<(usize, usize)>,
    /// The first help child's `MachineApplicable` suggestion, when the
    /// diagnostic carries one (P21). `None` when there is no suggestion,
    /// the applicability is not `MachineApplicable`, the suggestion spans
    /// multiple children (the move/insert class), or a part lands outside
    /// the primary file.
    pub suggestion: Option<FeedSuggestion>,
}

/// One consumed machine-applicable suggestion: the replacement spans of a
/// SINGLE help child, as byte-offset parts into the file clippy ran on.
/// Parts are sorted by start and non-overlapping; the merge into one
/// atomic edit (gap text preserved verbatim) happens in [`oracle_edits`],
/// where the current source is available to fill the gaps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedSuggestion {
    /// Replacement parts `(byte_start, byte_end, replacement)`, sorted by
    /// `byte_start`, non-overlapping. An EMPTY replacement string is a real
    /// part (a deletion) — only a JSON `null` is "no part".
    pub parts: Vec<(usize, usize, String)>,
}

/// The rustc-builtin allowlist of the P21 lane (the Tier-1
/// residual-closure batch, verdict C1). The parser historically admitted
/// ONLY `clippy::`-prefixed codes — every rustc lint was dropped. The
/// widening is NAMED, never blanket: a rustc builtin joins this list
/// only when its own suggestion is a single-part `MachineApplicable`
/// rewrite this lane can gate by shape. `unused_mut` is the first
/// member (rustc's own "remove this `mut`" suggestion, gated by
/// [`unused_mut_casualty_refusal`]); `unused_variables` and every
/// unlisted code stays rejected (test-pinned both directions).
/// `unfulfilled_lint_expectations` was probed (the T0 capture,
/// 2026-12-09: no `MachineApplicable` child — prose-only help spans) and
/// routes to the playbook fallback lane, NOT here (issue 270).
pub const RUSTC_LINT_LANE_ALLOWLIST: &[&str] = &["unused_mut"];

/// Is this lint a rustc builtin admitted through the lane allowlist (as
/// opposed to a `clippy::` lint)? The seam the downstream consumers key
/// on: the `clippy_verify` oracle must NOT emit `-W clippy::<rustc lint>`
/// (E0602 — rustc lints live outside the `clippy::` namespace; they are
/// warn-by-default already) and must match its findings by the BARE code
/// (`unused_mut`, not `clippy::unused_mut` — the Tier-1 cross-check
/// verdict's finding).
#[must_use]
pub fn is_rustc_lane_lint(lint: &str) -> bool {
    RUSTC_LINT_LANE_ALLOWLIST.contains(&lint)
}

/// The diagnostic `code` string the `clippy_verify` oracle matches a named
/// lint's findings against: `clippy::X` for clippy lints, the BARE `X`
/// for the allowlisted rustc builtins (cargo JSON spells rustc lint
/// codes without the prefix).
#[must_use]
pub fn oracle_finding_target(lint: &str) -> String {
    if is_rustc_lane_lint(lint) {
        lint.to_string()
    } else {
        format!("clippy::{lint}")
    }
}

/// Parse a `cargo clippy --message-format=json` stream into diagnostics.
///
/// One JSON object per line; non-JSON lines and non-`compiler-message`
/// rows are skipped (cargo interleaves build-finished/artifact rows).
/// Warnings and errors both count — `-D` runs report lints as errors.
/// Deduplicated per (file, line, lint): clippy can repeat a diagnostic
/// across compilation stages of the same package.
#[must_use]
pub fn parse_clippy_feed(json_output: &str) -> Vec<ClippyDiagnostic> {
    let mut out: Vec<ClippyDiagnostic> = Vec::new();
    for raw in json_output.lines() {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
            continue;
        };
        if v.get("reason").and_then(serde_json::Value::as_str) != Some("compiler-message") {
            continue;
        }
        let Some(message) = v.get("message") else {
            continue;
        };
        let level = message.get("level").and_then(serde_json::Value::as_str);
        if !matches!(level, Some("warning" | "error")) {
            continue;
        }
        let Some(code) = message
            .get("code")
            .and_then(|c| c.get("code"))
            .and_then(serde_json::Value::as_str)
        else {
            continue;
        };
        // The lane admits clippy lints plus the NAMED rustc allowlist —
        // never every non-clippy code (verdict C1).
        let lint = match code.strip_prefix("clippy::") {
            Some(lint) => lint.to_string(),
            None => {
                if RUSTC_LINT_LANE_ALLOWLIST.contains(&code) {
                    code.to_string()
                } else {
                    continue;
                }
            }
        };
        let Some(loc) = primary_span_location(message) else {
            continue;
        };
        let suggestion = suggestion_from_message(message, loc.file);
        let diag = ClippyDiagnostic {
            file: loc.file.replace('\\', "/"),
            line: loc.line,
            lint,
            span: loc.bytes,
            suggestion,
        };
        // Dedup on (file, line, lint) — clippy can repeat a diagnostic
        // across compilation stages of the same package. A repeat
        // UPGRADES an earlier occurrence that carried no suggestion
        // (defensive: stages emit content-identical children, but a
        // dropped-children stage must not strand a suggestion-less row).
        if let Some(existing) = out
            .iter_mut()
            .find(|d| d.file == diag.file && d.line == diag.line && d.lint == diag.lint)
        {
            if existing.suggestion.is_none() {
                existing.suggestion = diag.suggestion;
            }
        } else {
            out.push(diag);
        }
    }
    out.shrink_to_fit();
    out
}

/// Extract the suggestion a diagnostic's help children carry, when it is
/// consumable: the replacement spans of the FIRST child that has any,
/// every part `MachineApplicable`, every part in the primary file, byte
/// offsets present and ordered. Anything else refuses the WHOLE
/// suggestion (`None`) — a partially-consumed suggestion is a corrupted
/// edit, so the refusals are all-or-nothing per diagnostic.
fn suggestion_from_message(
    message: &serde_json::Value,
    primary_file: &str,
) -> Option<FeedSuggestion> {
    let children = message.get("children")?.as_array()?;
    let mut chosen: Option<Vec<(usize, usize, String)>> = None;
    for child in children {
        let mut parts: Vec<(usize, usize, String)> = Vec::new();
        if let Some(spans) = child.get("spans").and_then(serde_json::Value::as_array) {
            for sp in spans {
                // JSON `null` = a labeling span, not an edit part. `""` is
                // a REAL part (a deletion) and must survive.
                let repl = sp.get("suggested_replacement")?;
                if repl.is_null() {
                    continue;
                }
                let repl = repl.as_str()?;
                if sp
                    .get("suggestion_applicability")
                    .and_then(serde_json::Value::as_str)
                    != Some("MachineApplicable")
                {
                    // The suggestion grades itself unsure — refuse the
                    // whole diagnostic's suggestion, never half of it.
                    return None;
                }
                let file = sp.get("file_name").and_then(serde_json::Value::as_str)?;
                if file != primary_file {
                    return None; // cross-file part: offsets unusable here
                }
                let start = sp.get("byte_start").and_then(serde_json::Value::as_u64)?;
                let end = sp.get("byte_end").and_then(serde_json::Value::as_u64)?;
                let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
                    return None;
                };
                if start > end {
                    return None;
                }
                parts.push((start, end, repl.to_string()));
            }
        }
        if parts.is_empty() {
            continue;
        }
        if chosen.is_some() {
            // Multiple suggestion-bearing children (the remove-here +
            // insert-there move class) — out of the residue this lane
            // exists for; refuse rather than apply half a move.
            return None;
        }
        chosen = Some(parts);
    }
    let mut parts = chosen?;
    parts.sort_by_key(|(start, _, _)| *start);
    if parts.windows(2).any(|w| w[0].1 > w[1].0) {
        return None; // overlapping parts — not a well-formed suggestion
    }
    Some(FeedSuggestion { parts })
}

/// What [`primary_span_location`] extracts: the primary span's file, its
/// 1-based start line, and its byte range when the row carries one
/// (`None` when `byte_start`/`byte_end` are absent — never in real cargo
/// JSON; defensive, and a span-less diagnostic cannot posture-match).
struct PrimarySpan<'a> {
    file: &'a str,
    line: usize,
    bytes: Option<(usize, usize)>,
}

/// The primary span's location — the first `is_primary: true` span, else
/// the first span (the [`clippy_oracle`] `primary_span_file` rule —
/// diagnostics without an explicit primary still anchor at their only
/// span).
fn primary_span_location(message: &serde_json::Value) -> Option<PrimarySpan<'_>> {
    let spans = message.get("spans")?.as_array()?;
    let primary = spans
        .iter()
        .find(|s| s.get("is_primary").and_then(serde_json::Value::as_bool) == Some(true));
    let span = primary.or_else(|| spans.first())?;
    let file = span.get("file_name").and_then(serde_json::Value::as_str)?;
    let line = span
        .get("line_start")
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())?;
    let start = span
        .get("byte_start")
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| usize::try_from(n).ok());
    let end = span
        .get("byte_end")
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| usize::try_from(n).ok());
    let bytes = match (start, end) {
        (Some(s), Some(e)) if s <= e => Some((s, e)),
        _ => None,
    };
    Some(PrimarySpan { file, line, bytes })
}

/// Do a feed file name and a scanned display path refer to the same file?
///
/// clippy prints workspace-relative paths; the scan paths are whatever the
/// caller typed. Neither is canonical, so match on the path TAIL with a
/// component boundary: `src/lib.rs` matches `crate/src/lib.rs` and
/// `crate\src\lib.rs`, but `a/mod.rs` does NOT match `b/mod.rs` (a bare
/// `ends_with` would happily equate same-named tails from different
/// directories). Both directions are tried — the feed path can be the
/// deeper or the shallower of the two.
#[must_use]
pub fn paths_ref_match(feed_file: &str, display_path: &str) -> bool {
    let feed = feed_file.replace('\\', "/");
    let disp = display_path.replace('\\', "/");
    if feed == disp {
        return true;
    }
    feed.ends_with(&format!("/{disp}")) || disp.ends_with(&format!("/{feed}"))
}

/// Do two edits' byte ranges overlap? Zero-width edits (insertions) overlap
/// only strictly inside the other's range — an insertion AT a boundary is
/// compatible.
#[must_use]
pub fn spans_overlap(
    a: &crate::edit_emitter::SourceEdit,
    b: &crate::edit_emitter::SourceEdit,
) -> bool {
    a.start < b.end && b.start < a.end
}

// ── The repo-posture gate (Plan 165, the 2026-09-21 riir-ai intake) ──────
//
// `--fix` on a foreign repo restyled docs the target's own gate never
// complained about (the 26:1 doc_markdown churn: our corpus is BROADER
// than clippy's `[a-z][A-Z]` regex on that lint). The posture gate
// intersects the clippy-lane fix edits with the target repo's OWN clippy
// diagnostics — the same feed the anchor lane consumes — so an edit
// applies only where the target's clippy actually flagged.

/// Build the per-lint posture index for ONE scanned file: the primary-span
/// byte ranges (original on-disk coordinates) of every feed diagnostic
/// that names this file ([`paths_ref_match`]) and carries byte offsets.
/// Later fixpoint passes remap these through the applied splices
/// ([`crate::edit_emitter::map_span_through_splices`]).
#[must_use]
pub fn posture_spans(
    feed: &[ClippyDiagnostic],
    display_path: &str,
) -> std::collections::BTreeMap<String, Vec<(usize, usize)>> {
    let mut map: std::collections::BTreeMap<String, Vec<(usize, usize)>> =
        std::collections::BTreeMap::new();
    for d in feed {
        if !paths_ref_match(&d.file, display_path) {
            continue;
        }
        let Some(span) = d.span else { continue };
        map.entry(d.lint.clone()).or_default().push(span);
    }
    map
}

/// Does the posture index confirm ONE edit? True iff a same-lint span
/// overlaps the edit's byte range in the SAME coordinate frame — the
/// [`spans_overlap`] predicate over raw ranges (zero-width edits pass only
/// strictly inside a flagged region, an insertion at a boundary is
/// compatible). A lint absent from the index confirms nothing.
#[must_use]
pub fn posture_allows(
    index: &std::collections::BTreeMap<String, Vec<(usize, usize)>>,
    lint: &str,
    start: usize,
    end: usize,
) -> bool {
    let Some(spans) = index.get(lint) else {
        return false;
    };
    spans.iter().any(|&(s, e)| s < end && start < e)
}

/// The `--fix`-lane result of feeding one file's anchors through the
/// suggestion consumer (P21).
#[derive(Debug, Default)]
pub struct OracleLane {
    /// Merged, validated, non-overlapping oracle edits (rule id = the lint
    /// name — the corpus rule is in the lane's set by construction).
    pub edits: Vec<crate::edit_emitter::RuleEdit>,
    /// Candidates that matched this file but were dropped (stale offsets,
    /// misaligned boundaries, or the whole-file parse gate). Non-zero with
    /// an empty/short `edits` usually means the feed predates the current
    /// file state — the caller should surface that loudly.
    pub dropped: usize,
    /// `needless_range_loop` candidates declined by the P34 length proof
    /// (range end is not a syntactic zero-arg `.len()` call). Reported
    /// separately from `dropped`: a decline is a DELIBERATE refusal of a
    /// well-formed suggestion, never staleness — the caller names the
    /// manual path (bounded slice) instead of questioning the feed.
    pub range_declined: usize,
    /// `doc_markdown` suggestions declined on a shell-command doc line
    /// (Issue 135 T4 — backticking one argv token breaks copy-paste; the
    /// repair is to fence/indent the command, by hand).
    pub doc_command_declined: usize,
    /// P104 (the P98 dogfood's E0433 class): suggestions declined because
    /// the replacement spells a CRATE-ROOT-relative path (`module::Type` —
    /// clippy renders element types from its own resolution session) that
    /// does not resolve at the destination file's scope. The corpus
    /// proposer's file-local spelling is the fallback; else the manual
    /// path.
    pub path_scope_declined: usize,
    /// P122: `identity_op` suggestions whose clippy text is fully
    /// paren-wrapped (`(2 * 3)`) at an index-bracket position, stripped to
    /// the bare form (`2 * 3`) — the parens are provably meaningless
    /// around a whole index expression and were observed tripping
    /// `unnecessary_parens` on the very next `-D warnings` run (the
    /// self-churn loop). A TRANSFORM count, not a decline: the edit still
    /// applies, minus the armor the position proves dead.
    pub paren_stripped: usize,
}

/// i262: does this replacement text carry a `let` in a CONDITION position
/// (`if let … = … && …`, `while let … = … && …`) — the edition-2024
/// let-chain shape? A `let` inside a normal expression position (a let
/// _else_ body, a block) never matches; the detector is deliberately
/// shallow: it triggers only on the `if let`/`while let` scrutinee-then-`
/// &&` shape the measured incident carried.
#[must_use]
fn contains_let_chain_outside_let_else(repl: &str) -> bool {
    for head in ["if let ", "while let "] {
        let mut from = 0usize;
        while let Some(at) = repl[from..].find(head) {
            let abs = from + at + head.len();
            // The scrutinee runs to the first `{` (a block opening) or the
            // end; a `&&` inside it is a chain head.
            let rest = &repl[abs..];
            let scrutinee_end = rest.find('{').unwrap_or(rest.len());
            if rest[..scrutinee_end].contains("&&") {
                return true;
            }
            from = abs;
        }
    }
    false
}

/// Compute the oracle-anchored edits for ONE scanned file (P21).
///
/// For each feed diagnostic that matches this file ([`paths_ref_match`]),
/// whose lint is in the lane's set, and that carries a suggestion: merge
/// the parts into ONE atomic [`SourceEdit`] — parts joined left-to-right
/// with the ORIGINAL gap text preserved verbatim (rustc multipart
/// suggestions keep gap bytes unchanged by construction, so the merge is
/// semantics-preserving for every well-formed suggestion) — then pass a
/// whole-file syntax gate: the oracle edits alone, spliced into a copy,
/// must still parse. A gate failure drops ALL of the file's oracle edits
/// (all-or-nothing — a half-applied suggestion set is a corrupted file).
///
/// Refusals (each drops an edit, never produces a wrong one):
/// - lint outside `lane_lints` — the corpus-gap class stays the suggest
///   lane's `[no corpus rule]` signal; the healer never becomes a generic
///   `cargo clippy --fix` re-run;
/// - the P23 `useless_format` escape guard — a brace anywhere in the
///   covered call text means the literal carries `{{`/`}}` escapes (a lone
///   brace would not compile), and clippy's own `.to_string()` suggestion
///   reuses the ESCAPED literal verbatim, freezing the doubled form
///   (`format!("{{x}}")` produces `{x}`; `"{{x}}".to_string()` produces
///   `{{x}}`) — the exact class the intake recorded after it corrupted a
///   JSON fixture. Mirrors the proposer's v1 brace-abort; the manual fix
///   unescapes, never consumes verbatim;
/// - the P34 `needless_range_loop` length guard ([`range_loop_len_proof`]) —
///   a range-dropping rewrite is mechanical only when the range end is the
///   iterated collection's length, and clippy's cross-binding proof of that
///   is not auditable here. The end must be a syntactic zero-arg `.len()`
///   call (literal-0 start, half-open limits); everything else declines
///   (riir-ai Issue 981 — the tail-slice `0..sph` corruption). The manual
///   path keeps the range visible: `&mut buf[base..][..n]` or `.take(n)`;
/// - merged range out of bounds / off a char boundary (a stale feed);
/// - oracle-vs-oracle overlap (leftmost wins);
/// - the i262 let-chain guard — a merged replacement introducing
///   edition-2024 let-chain syntax at an edition-blind posture declines
///   (the measured incident: an edition-2021 crate healed into
///   `if let … && …`, which rustc refuses E0658-class at any edition
///   ≤ 2021; syn parses the chain edition-blind so the parse gate cannot
///   see it — this guard runs FIRST). clippy 1.99 itself only emits the
///   collapse on a 2024 crate, so the arm is the hand-fed/future-clippy
///   armor; the manual path keeps the nested if visible;
/// - the P104 scope guard ([`FileScopeIndex`]) — clippy's suggestion may
///   spell a type as a CRATE-ROOT-relative path from its own resolution
///   session (`draft::corpus_index::ScoredRule`); at the destination file
///   that path resolves only where the root module name happens to be in
///   scope (the P98 dogfood measured 11 E0433s). The guard reads the
///   file's use-tree + top-level items and refuses the verbatim apply
///   when the replacement introduces a multi-segment path whose root is
///   unexplained — a lowercase root declines even under a glob import
///   (`use super::*` covers bare type names, not crate-root module
///   paths). Doc-markdown suggestions are exempt (they rewrite comments,
///   where no path must resolve). The corpus proposer's file-local
///   spelling is the fallback;
/// - the parse-gate refusal (drops the file's whole oracle set).
#[must_use]
pub fn oracle_edits(
    feed: &[ClippyDiagnostic],
    display_path: &str,
    src: &str,
    lane_lints: &[&str],
    allow_let_chains: bool,
) -> OracleLane {
    let mut candidates: Vec<(usize, usize, String, String)> = Vec::new();
    let mut dropped = 0usize;
    // P104: the scope index is built lazily — only when a candidate
    // replacement actually carries a `::` path (the common suggestions —
    // method-call rewrites, doc backticks — never pay for the parse).
    let mut scope: Option<FileScopeIndex> = None;
    // the skip arm is cfg'd out under thin feature sets; the counter stays
    // for the OracleLane shape
    #[cfg_attr(not(feature = "clippy_lints"), allow(unused_mut))]
    let mut counters = GuardCounters::default();
    for d in feed {
        if !lane_lints.contains(&d.lint.as_str()) {
            continue;
        }
        if !paths_ref_match(&d.file, display_path) {
            continue;
        }
        let Some(sug) = &d.suggestion else {
            continue;
        };
        match merged_suggestion_edit(sug, src) {
            Some(mut edit) => {
                // The unused_mut feature-casualty gate (the Tier-1 batch,
                // verdict C2): rustc's "remove this `mut`" deletion breaks
                // the build where the binding is mutated only inside a
                // cfg-gated region this posture never compiled. The
                // refusal is the load-bearing half (the P20 cfg audit is
                // only the backstop); `dropped` is the honest bucket.
                if d.lint == "unused_mut" && unused_mut_casualty_refusal(src, edit.start) {
                    dropped += 1;
                    continue;
                }
                // The oracle-door drop guards (P23 / P34 / 135-T4 / P104):
                // each is a DELIBERATE refusal of a well-formed suggestion,
                // never staleness. Details live on the helper.
                if oracle_drop_guard(&d.lint, src, &edit, &mut scope, &mut dropped, &mut counters) {
                    continue;
                }
                // P122 (the influence-ring lane's field evidence): an
                // `identity_op` suggestion on an index-bracket operand is
                // PAREN-WRAPPED by clippy itself (`m[2 * 3 + 0]` → suggest
                // `(2 * 3)` — precedence armor for arbitrary contexts), and
                // the parens are provably meaningless at an index position:
                // the next `-D warnings` run fires `unnecessary_parens` on
                // them (the observed self-churn loop). When the merged
                // replacement is FULLY wrapped in one paren pair AND the
                // replaced span sits directly inside `[` `]`, strip the
                // pair — semantically null by construction (parens around
                // the whole index expression), and the churn dies at the
                // source instead of waiting for the next sweep. Index
                // brackets ONLY: other positions keep clippy's text verbatim
                // (the P21 trust anchor — the armor may be load-bearing
                // somewhere this lane cannot prove).
                if d.lint == "identity_op" {
                    if let Some(bare) = index_wrapped_replacement(src, &edit) {
                        edit.replacement = bare;
                        counters.paren_stripped += 1;
                    }
                }
                candidates.push((edit.start, edit.end, edit.replacement, d.lint.clone()));
            }
            None => dropped += 1, // stale offsets / misaligned boundaries
        }
    }
    // Oracle-vs-oracle overlap: leftmost wins.
    let mut kept = leftmost_wins(candidates, &mut dropped);
    if kept.is_empty() {
        return OracleLane {
            edits: Vec::new(),
            dropped,
            range_declined: counters.range_declined,
            doc_command_declined: counters.doc_command_declined,
            path_scope_declined: counters.path_scope_declined,
            paren_stripped: counters.paren_stripped,
        };
    }
    // The whole-file syntax gate: the oracle edits ALONE must leave the
    // file parseable. All-or-nothing on failure.
    let edits: Vec<crate::edit_emitter::SourceEdit> = kept
        .iter()
        .map(|(start, end, repl, _)| crate::edit_emitter::SourceEdit {
            start: *start,
            end: *end,
            replacement: repl.clone(),
        })
        .collect();
    // i262 (the let-chain class): a merged replacement that introduces
    // edition-2024 let-chain syntax at an edition-blind posture declines —
    // the same law the collapsible_if proposer enforces (the measured
    // incident: an edition-2021 crate healed into `if let … && …`, which
    // rustc refuses E0658-class at any edition ≤ 2021). syn parses the
    // chain form edition-blind, so the parse gate below CANNOT see it —
    // this guard must run FIRST. `dropped` is the honest bucket: a
    // deliberate refusal of a well-formed suggestion, never a staleness.
    if !allow_let_chains {
        kept.retain(|(_, _, repl, _)| {
            if contains_let_chain_outside_let_else(repl) {
                dropped += 1;
                return false;
            }
            true
        });
        if kept.is_empty() {
            return OracleLane {
                edits: Vec::new(),
                dropped,
                range_declined: counters.range_declined,
                doc_command_declined: counters.doc_command_declined,
                path_scope_declined: counters.path_scope_declined,
                paren_stripped: counters.paren_stripped,
            };
        }
    }
    let patched = splice_sorted(src, &edits);
    if syn::parse_file(&patched).is_err() {
        return OracleLane {
            edits: Vec::new(),
            dropped: dropped + kept.len(),
            range_declined: counters.range_declined,
            doc_command_declined: counters.doc_command_declined,
            path_scope_declined: counters.path_scope_declined,
            paren_stripped: counters.paren_stripped,
        };
    }
    let edits = edits
        .into_iter()
        .zip(kept)
        .map(|(edit, (_, _, _, lint))| crate::edit_emitter::RuleEdit {
            rule_id: lint,
            edit,
        })
        .collect();
    OracleLane {
        edits,
        dropped,
        range_declined: counters.range_declined,
        doc_command_declined: counters.doc_command_declined,
        path_scope_declined: counters.path_scope_declined,
        paren_stripped: counters.paren_stripped,
    }
}

// ── the unused_mut feature-casualty gate (Tier-1 batch, verdict C2) ──

/// Refuse the `unused_mut` "remove this `mut`" suggestion when the
/// deletion is a feature casualty: the binding may be mutated ONLY inside
/// a cfg-gated region the measuring posture does not compile — delete the
/// keyword and the feature-on build breaks while the default-posture
/// compile gate stays green (the `fix_verify` P13 casualty class, moved
/// to ADMISSION time: refuse, never apply-then-audit; the cfg audit stays
/// the backstop, never the refusal).
///
/// Parse-light and conservative: ANY `#[cfg`/`cfg!(` occurrence anywhere
/// in the enclosing fn body plus ANY textual mutating occurrence of the
/// binding (assignment, compound assignment, `&mut` borrow, method call)
/// refuses. When the lint fired, a real mutating occurrence can only live
/// in a cfg-stripped region (else the lint would be silent), so the pair
/// IS the casualty signal; the false-positive residue (mutations in
/// strings/comments, cfgs that DO compile in this posture) errs toward
/// refusal — the declined cases stay manual, where the codebase's own
/// `#[cfg_attr(…, allow(unused_mut))]` spellings live anyway. Also
/// refuses when an attribute directly above the `let` or the enclosing
/// fn names `unused_mut` (a deliberate feature-posture spelling), and
/// whenever the shape cannot be established (no enclosing fn, the span
/// not a `mut` keyword, a non-ident or multi-binding pattern after it).
///
/// `edit_start` is the byte offset of the deleted `mut` keyword (the
/// suggestion's span start). `true` = refuse.
fn unused_mut_casualty_refusal(src: &str, edit_start: usize) -> bool {
    // rustc's real span covers `mut ` (4 bytes, the keyword + its
    // trailing space — captured 2026-12-09, clippy 1.99.0); accept both
    // widths defensively.
    if !src[edit_start..].starts_with("mut") {
        return true;
    }
    // The keyword before the span must be `let` — `for mut x in` and the
    // `let Some(mut x)`-class patterns are outside the lane's name-based
    // scan and refuse here.
    let before = src[..edit_start].trim_end();
    if !before.ends_with("let") {
        return true;
    }
    // The pattern after the span must be a single ident followed by the
    // decl's own punctuation. A tuple/slice/struct pattern binds more
    // than the scan can name → refuse.
    let after_mut = &src[edit_start + 3..];
    let ws = after_mut.len() - after_mut.trim_start().len();
    let rest = &after_mut[ws..];
    let ident_end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    let ident = &rest[..ident_end];
    if ident.is_empty()
        || ident == "_"
        || !rest[ident_end..].trim_start().starts_with(['=', ':', ';'])
    {
        return true;
    }
    let decl_let = before.len() - 3;
    let Some((fn_kw, body_start, body_end)) = enclosing_fn_body(src, decl_let) else {
        return true;
    };
    // An attribute directly above the decl or the enclosing fn naming the
    // lint: the mut is load-bearing somewhere this posture cannot see.
    if attrs_above_names_unused_mut(src, decl_let) || attrs_above_names_unused_mut(src, fn_kw) {
        return true;
    }
    let body = &src[body_start..body_end];
    // The conservative core: any cfg in the fn body + any occurrence of
    // the binding that is not provably a read.
    if !(body.contains("#[cfg") || body.contains("cfg!(")) {
        return false;
    }
    binding_has_unsafe_occurrence(body, ident, edit_start + 3 + ws - body_start)
}

/// The nearest `fn` keyword above `pos` whose brace body contains it:
/// returns `(fn_keyword_offset, body_start, body_end)` with the body the
/// brace interior. Unbalanced braces inside string literals can mis-place
/// the body bounds — the failure modes are a refusal (`None`) or a WIDER
/// region (over-refusal), never a silent pass.
fn enclosing_fn_body(src: &str, pos: usize) -> Option<(usize, usize, usize)> {
    let mut upper = pos;
    while upper > 0 {
        let rel = src[..upper].rfind("fn ")?;
        let boundary_ok = rel == 0
            || src[..rel]
                .chars()
                .next_back()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        upper = rel;
        if !boundary_ok {
            continue;
        }
        let Some(open_rel) = src[rel..].find('{') else {
            continue;
        };
        let open = rel + open_rel;
        if open >= pos {
            continue; // a fn declared after the decl — not the enclosing one
        }
        let bytes = src.as_bytes();
        let mut depth = 0usize;
        let mut i = open;
        while i < bytes.len() {
            match bytes[i] {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        if pos < i {
                            return Some((rel, open + 1, i));
                        }
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
    None
}

/// Walk the contiguous attribute (and doc-comment) lines directly above a
/// keyword position; `true` when any names `unused_mut`.
fn attrs_above_names_unused_mut(src: &str, kw_pos: usize) -> bool {
    let prefix = &src[..kw_pos];
    // kw_pos mid-line → the prefix's last `lines()` element is the
    // partial current line, skip it; kw_pos at a line start → the last
    // element IS the line above (the fn-attr spelling) — keep it.
    let on_line_start = prefix.is_empty() || prefix.ends_with('\n');
    for line in prefix.lines().rev().skip(usize::from(!on_line_start)) {
        let t = line.trim_start();
        if t.starts_with("#[") {
            if t.contains("unused_mut") {
                return true;
            }
        } else if !(t.starts_with("///") || t.starts_with("//!") || t.is_empty()) {
            break;
        }
    }
    false
}

/// `true` when the binding has a textual occurrence that is NOT provably
/// a read — the REFUSE signal. The check is INVERTED (the Tier-1
/// cross-check verdict round 2): an occurrence is SAFE only in a known
/// read-only context — followed by an expression terminator (`)`, `,`,
/// `;`, `]`, `}`, `?`), a binary operator, `as`, a range (`..`), or a
/// block opener (`match x {`) — and never as the FIRST argument of a
/// macro invocation (`write!(x, …)` mutates through its expansion;
/// `format!("{}", x)` reads — only the first-arg seat refuses). The
/// known-MUTATING list is open-ended — `x[i] = v`, `*x = v`, the `FnMut`
/// call `x()`, macro first-args all missed the original allow-list, each
/// a silent pass on the exact casualty class this gate exists to close —
/// so the safe-list pole is the load-bearing direction; the
/// false-positive residue (`x.len()`-class method reads, read-side
/// `x[i]` indexing, bare match-arm patterns) declines to the manual
/// path, where the codebase's own `#[cfg_attr(…, allow(unused_mut))]`
/// spellings live anyway. `&mut x` / `&mut *x` in the before-context
/// refuse directly.
fn binding_has_unsafe_occurrence(body: &str, ident: &str, decl_ident_rel: usize) -> bool {
    const SAFE_AFTER: &[&str] = &[
        ")", ",", ";", "]", "}", "?", "==", "!=", "<=", ">=", "<<", ">>", "&&", "||", "..", "+",
        "-", "*", "/", "%", "&", "|", "^", "<", ">", "as ", "{",
    ];
    let mut from = 0usize;
    while let Some(rel) = body[from..].find(ident) {
        let pos = from + rel;
        from = pos + ident.len();
        let before_b = body[..pos].trim_end();
        if let Some(c) = before_b.chars().next_back() {
            if c.is_alphanumeric() || c == '_' {
                continue; // a longer ident sharing the prefix
            }
        }
        let after_b = &body[pos + ident.len()..];
        if let Some(c) = after_b.chars().next() {
            if c.is_alphanumeric() || c == '_' {
                continue;
            }
        }
        if pos == decl_ident_rel {
            continue; // the declaration's own binding
        }
        // A shadow declaration (`let x: T = …`) is not a use.
        if before_b.ends_with("let") {
            continue;
        }
        // `&mut x` and `&mut *x` — mutable borrows/reborrows of the
        // binding.
        if before_b.ends_with("&mut")
            || (before_b.ends_with('*')
                && before_b[..before_b.len() - 1].trim_end().ends_with("&mut"))
        {
            return true;
        }
        // A macro invocation's FIRST argument is unknown territory —
        // `write!(x, …)` mutates through its expansion; `format!("{}", x)`
        // reads. Only the first-arg seat refuses (a `,` between the `!(`
        // and the occurrence proves a later argument).
        if let Some(macro_open) = nearest_macro_open_before(body, pos) {
            if !body[macro_open + 2..pos].contains(',') {
                return true;
            }
        }
        let after_trim = after_b.trim_start();
        // Compound assignment FIRST — the SAFE_AFTER single-character
        // operator tokens (`+`, `-`, `<<`, ...) would otherwise prefix-match
        // `+=`/`<<=` and read the most common casualty shape as safe (the
        // cross-check verdict round 2's regression finding).
        if is_compound_assign(after_trim) {
            return true;
        }
        // The fn's tail expression (`x` as the last thing in the body
        // slice — the closing brace is excluded) has an EMPTY after
        // context: that is a read.
        if after_trim.is_empty() || SAFE_AFTER.iter().any(|tok| after_trim.starts_with(tok)) {
            continue; // provably read
        }
        return true; // unknown or known-mutating context → refuse
    }
    false
}

/// `true` when the text after an occurrence opens a COMPOUND assignment
/// (`+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, `>>=`). The
/// single-character binary operators in [`SAFE_AFTER`] would
/// prefix-match these (`+= 1` starts with `+`), so this check MUST run
/// before the safe-context check.
fn is_compound_assign(after_trim: &str) -> bool {
    let mut chars = after_trim.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if matches!(first, '+' | '-' | '*' | '/' | '%' | '&' | '|' | '^') {
        return chars.next() == Some('=');
    }
    (after_trim.starts_with("<<") || after_trim.starts_with(">>"))
        && after_trim[2..].starts_with('=')
}

/// The byte offset of the nearest `!(` before `pos` with no `)` between
/// it and `pos` — the unclosed macro invocation the occurrence sits
/// inside (paren-depth scan, bounded 512-byte window). `None` when the
/// innermost unmatched paren is an ordinary call/grouping, not a macro.
fn nearest_macro_open_before(body: &str, pos: usize) -> Option<usize> {
    let start = pos.saturating_sub(512);
    let window = &body[start..pos];
    let bytes = window.as_bytes();
    let mut depth = 0i32;
    let mut i = bytes.len();
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b')' => depth += 1,
            b'(' => {
                depth -= 1;
                if depth < 0 {
                    if i >= 1 && bytes[i - 1] == b'!' {
                        return Some(start + i - 1); // the `!` of `!(`
                    }
                    return None;
                }
            }
            _ => {}
        }
    }
    None
}

// ── the too_many_arguments draft advisory (Tier-1 batch, verdict T2) ──

/// The `too_many_arguments` draft advisories for one file: the lint's
/// honest fix-space is a parameter-struct refactor (unbounded —
/// deliberately out of corpus) or a per-function `#[allow]` with a
/// WRITTEN reason (the repo convention). The lane therefore NEVER
/// proposes or auto-applies one; this renders the draft attribute with
/// the reason left for the drafter to fill. Report-only — the suggest
/// tier's disclosure shape (the P34 "declined is not dropped" family),
/// never an edit.
#[must_use]
pub fn too_many_arguments_advisories(
    feed: &[ClippyDiagnostic],
    display_path: &str,
) -> Vec<(usize, String)> {
    feed.iter()
        .filter(|d| d.lint == "too_many_arguments" && paths_ref_match(&d.file, display_path))
        .map(|d| {
            (
                d.line,
                "#[allow(clippy::too_many_arguments, reason = \"<fill in: why these \
                 parameters are distinct roles for this function>\")"
                    .to_string(),
            )
        })
        .collect()
}

/// P122 arm body: is this `identity_op` suggestion's replacement a FULLY
/// paren-wrapped `(X)` landing directly inside an index bracket `[` `]`?
/// Returns `Some(X)` — the bare replacement to splice instead — only when
/// every condition is provable from the file's own bytes:
///
/// - the replacement is at least one paren pair long (`(x)`-shaped),
/// - the pair is balanced WITHIN the replacement (the first `(` closes at
///   the last char — a multipart or nested-text replacement like
///   `(a) + (b)` or `f((x))` keeps its text),
/// - the byte before the replaced span is `[` and the byte after is `]`
///   (whitespace skipped — the emitted source sits between them).
fn index_wrapped_replacement(src: &str, edit: &crate::edit_emitter::SourceEdit) -> Option<String> {
    let repl = edit.replacement.as_str();
    let inner = repl.strip_prefix('(')?.strip_suffix(')')?;
    if inner.is_empty() {
        return None;
    }
    // The outer pair must CLOSE at the replacement's last byte: scan from
    // the second char counting depth; if depth returns to 0 before the
    // end, the first paren pair is not the whole form (`(a) + (b)`).
    let bytes = repl.as_bytes();
    let mut depth: usize = 1;
    for &b in &bytes[1..bytes.len() - 1] {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return None;
                }
            }
            _ => {}
        }
    }
    // The scan proved depth never hit 0 before the final byte, so the
    // last byte closes the outer pair.
    debug_assert_eq!(bytes[bytes.len() - 1], b')');
    // Position proof: `[` before, `]` after, whitespace between allowed.
    let before = src.get(..edit.start)?.trim_end();
    let after = src.get(edit.end..)?.trim_start();
    if !before.ends_with('[') || !after.starts_with(']') {
        return None;
    }
    Some(inner.to_string())
}

/// The oracle-door DROP guards — one call per candidate suggestion, in
/// landing order. Returns true when the suggestion must be dropped (the
/// matching counter is bumped); false = proceed. Each guard is a
/// DELIBERATE refusal of a well-formed suggestion, never staleness:
///
/// - **P23 `useless_format`**: refuse on escape-carrying literals. Any
///   brace in a compiling no-args format! literal is an escape
///   (`{{`/`}}` — a lone brace would not compile), and clippy's
///   suggestion reuses the escaped literal verbatim, so consuming it
///   freezes the doubled form — a behavior change on exactly the class
///   the intake recorded (a JSON fixture corrupted 1 row -> 0). The
///   proposer's own v1 guard refuses the same shape at generation time;
///   this is the oracle-door mirror. Drops the edit, never produces a
///   wrong one.
/// - **P34 `needless_range_loop`** (riir-ai Issue 981, live evidence):
///   the suggestion DROPS the loop's range — the rewrite is mechanical
///   only when the range end equals the iterated collection's length,
///   and clippy proves that with cross-binding analysis this lane cannot
///   see. Require a LOCAL SYNTACTIC proof (zero-arg `.len()` end,
///   literal-0 start, exclusive limits); every other bound shape is
///   declined — the 981 corruption was exactly this rewrite over
///   `let gs = &mut buf[h * sph..]` (a tail slice whose len > sph).
/// - **Issue 135 T4 `doc_markdown`**: the proposer's command-line skip,
///   mirrored at the oracle door (clippy suggests the same argv-token
///   backtick the proposer refuses — backticking one argv token breaks
///   copy-paste; the repair is to fence/indent the command, by hand).
///   The skip mirrors a `clippy_lints` proposer rule, so the arm exists
///   only under the domain's own feature (the latent_retrieval-only lane
///   compiles this module with the domain configured out).
/// - **P104**: the replacement spells a crate-root path this file cannot
///   resolve (the P98 E0433 class) — decline; details on
///   [`scope_guard_declines`]. Doc-markdown exempt (comments).
fn oracle_drop_guard(
    lint: &str,
    src: &str,
    edit: &crate::edit_emitter::SourceEdit,
    scope: &mut Option<FileScopeIndex>,
    dropped: &mut usize,
    counters: &mut GuardCounters,
) -> bool {
    if lint == "useless_format"
        && src
            .get(edit.start..edit.end)
            .is_some_and(|cov| cov.contains(['{', '}']))
    {
        *dropped += 1;
        return true;
    }
    if lint == "needless_range_loop" && !range_loop_len_proof(src, edit.start) {
        counters.range_declined += 1;
        return true;
    }
    #[cfg(feature = "clippy_lints")]
    if lint == "doc_markdown"
        && crate::domains::clippy_lints::proposers::doc_markdown::doc_source_line_is_command(
            src, edit.start,
        )
    {
        counters.doc_command_declined += 1;
        return true;
    }
    if lint != "doc_markdown" && scope_guard_declines(scope, src, &edit.replacement) {
        counters.path_scope_declined += 1;
        return true;
    }
    false
}

/// The decline/transform counters of the oracle door: each field names the
/// guard that bumps it (the shape mirrors [`OracleLane`]'s report fields
/// minus `dropped`, which stays a bare local of the loop).
#[derive(Default)]
struct GuardCounters {
    /// P34: `needless_range_loop` candidates declined by the length proof.
    range_declined: usize,
    /// Issue 135 T4: `doc_markdown` suggestions declined on a shell-command
    /// doc line.
    doc_command_declined: usize,
    /// P104: suggestions declined by the crate-root path scope guard.
    path_scope_declined: usize,
    /// P122: `identity_op` suggestions whose paren armor was stripped at
    /// an index position.
    paren_stripped: usize,
}

/// P104 arm body: does the SCOPE GUARD decline this replacement — i.e.
/// does it spell a crate-root-relative path the destination file cannot
/// resolve? Lazily builds the file's [`FileScopeIndex`] on the first
/// `::`-carrying replacement (the common suggestions never pay for the
/// parse).
fn scope_guard_declines(scope: &mut Option<FileScopeIndex>, src: &str, replacement: &str) -> bool {
    if !replacement.contains("::") {
        return false;
    }
    let index = scope.get_or_insert_with(|| FileScopeIndex::build(src));
    !index.replacement_in_scope(replacement)
}

/// Oracle-vs-oracle overlap: LEFTMOST WINS — sorted by start; a wide
/// early span covers later ones via the running end. Each covered-over
/// candidate counts as a drop.
fn leftmost_wins(
    mut candidates: Vec<(usize, usize, String, String)>,
    dropped: &mut usize,
) -> Vec<(usize, usize, String, String)> {
    candidates.sort_by_key(|(start, _, _, _)| *start);
    let mut covered_until = 0usize;
    let mut kept: Vec<(usize, usize, String, String)> = Vec::new();
    for cand in candidates {
        let (start, end, _, _) = &cand;
        if *start < covered_until {
            *dropped += 1;
            continue;
        }
        covered_until = (*end).max(covered_until);
        kept.push(cand);
    }
    kept
}

/// P104: a file-level scope index for the oracle lane's import-existence
/// guard — the names the FILE can resolve at a path position, plus
/// whether any glob import (a `use x::*`) is present.
///
/// Soundness posture: the guard only PASSes a path root it can explain
/// (a keyword, the extern prelude, a use-tree name, a file-local item) or
/// a glob-plausible TYPE root; everything else declines. A false decline
/// loses one mechanical fix to the manual path; a false pass reintroduces
/// the E0433 class the guard exists for. The verify compile gate remains
/// the backstop for the guard's residual classes.
struct FileScopeIndex {
    /// Every name any `use` item brings into scope: path prefixes
    /// (`use a::b::{c}` makes both `a` and `b` usable as `x::...` roots
    /// AND `c` usable bare), leaf names, and rename targets.
    /// Over-collecting bare coverage is the safe direction here: the
    /// guard's consumers are PATH roots (`a::...`), and a prefix covers
    /// exactly that shape.
    imported: std::collections::HashSet<String>,
    /// Top-level item names of the file (mods, fns, types, consts — any
    /// visibility, any nesting depth).
    local_items: std::collections::HashSet<String>,
    /// Any glob import anywhere in the file (the P98 shape: a tests mod's
    /// `use super::*` covers bare type names but NOT crate-root module
    /// paths).
    has_glob: bool,
}

/// Path roots whose multi-segment forms always resolve: the keywords with
/// path semantics, the extern-prelude crates, and the prelude's own types
/// (`Vec::<T>::new()`, `String::from`, `std::mem::take` — the common
/// suggestion vocabularies must not pay the decline). A name missing from
/// this list that resolves anyway costs one decline, never a wrong edit.
const PATH_SCOPE_ALWAYS_OK: &[&str] = &[
    "crate", "self", "super", "std", "core", "alloc", "bool", "char", "str", "u8", "u16", "u32",
    "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "String",
    "Vec", "Box", "Option", "Result", "Some", "None", "Ok", "Err",
];

fn p104_is_ident_start(b: u8) -> bool {
    b == b'_' || b.is_ascii_alphabetic()
}

fn p104_is_ident_continue(b: u8) -> bool {
    b == b'_' || b.is_ascii_alphanumeric()
}

impl FileScopeIndex {
    /// Build from the file's source. An unparseable source yields an EMPTY
    /// index (every checked path declines) — conservative, and the
    /// whole-file parse gate drops those edits anyway.
    fn build(src: &str) -> Self {
        use syn::visit::Visit as _;
        let Ok(file) = syn::parse_file(src) else {
            return Self {
                imported: std::collections::HashSet::new(),
                local_items: std::collections::HashSet::new(),
                has_glob: false,
            };
        };
        let mut c = Collector::default();
        c.visit_file(&file);
        Self {
            imported: c.imported,
            local_items: c.local_items,
            has_glob: c.has_glob,
        }
    }

    /// Does `replacement` introduce any multi-segment path whose root the
    /// file cannot resolve? String-literal contents and line comments are
    /// skipped (a `"a::b"` is text, not a path); tokens are maximal
    /// `ident(::ident)+` sequences (a `::<` turbofish, a `!` macro, or a
    /// non-ident continuation ends the token).
    fn replacement_in_scope(&self, replacement: &str) -> bool {
        let bytes = replacement.as_bytes();
        let mut i = 0usize;
        let mut in_string = false;
        let mut in_line_comment = false;
        while i < bytes.len() {
            let b = bytes[i];
            if in_line_comment {
                if b == 0x0A {
                    in_line_comment = false;
                }
                i += 1;
                continue;
            }
            if in_string {
                match b {
                    0x5C => i += 2, // backslash: the escaped byte is text
                    0x22 => {
                        in_string = false;
                        i += 1;
                    }
                    _ => i += 1,
                }
                continue;
            }
            match b {
                b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => {
                    in_line_comment = true;
                    i += 2;
                }
                0x22 => {
                    in_string = true;
                    i += 1;
                }
                _ if p104_is_ident_start(b) => {
                    let start = i;
                    while i < bytes.len() && p104_is_ident_continue(bytes[i]) {
                        i += 1;
                    }
                    let first = &replacement[start..i];
                    let mut segments = 1usize;
                    while i + 2 < bytes.len()
                        && bytes[i] == b':'
                        && bytes[i + 1] == b':'
                        && p104_is_ident_start(bytes[i + 2])
                    {
                        i += 2;
                        while i < bytes.len() && p104_is_ident_continue(bytes[i]) {
                            i += 1;
                        }
                        segments += 1;
                    }
                    if segments >= 2 && !self.path_root_in_scope(first) {
                        return false;
                    }
                }
                _ => i += 1,
            }
        }
        true
    }

    fn path_root_in_scope(&self, root: &str) -> bool {
        if PATH_SCOPE_ALWAYS_OK.contains(&root) {
            return true;
        }
        if self.imported.contains(root) || self.local_items.contains(root) {
            return true;
        }
        // A glob import covers bare TYPE roots (the P98 shape: the tests
        // mod's `use super::*` sees the names bare), but a lowercase root
        // is a crate-root MODULE path shape — the measured E0433 class —
        // and globs do not carry those.
        if self.has_glob && root.chars().next().is_some_and(char::is_uppercase) {
            return true;
        }
        false
    }
}

/// P104 collector: use-tree names (prefixes + leaves + renames), item
/// names, and the glob flag, in one AST walk.
#[derive(Default)]
struct Collector {
    imported: std::collections::HashSet<String>,
    local_items: std::collections::HashSet<String>,
    has_glob: bool,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        self.walk_use_tree(&u.tree);
        syn::visit::visit_item_use(self, u);
    }

    fn visit_item(&mut self, i: &'ast syn::Item) {
        let name = match i {
            syn::Item::Fn(x) => Some(&x.sig.ident),
            syn::Item::Struct(x) => Some(&x.ident),
            syn::Item::Enum(x) => Some(&x.ident),
            syn::Item::Union(x) => Some(&x.ident),
            syn::Item::Trait(x) => Some(&x.ident),
            syn::Item::Type(x) => Some(&x.ident),
            syn::Item::Const(x) => Some(&x.ident),
            syn::Item::Static(x) => Some(&x.ident),
            syn::Item::Mod(x) => Some(&x.ident),
            _ => None,
        };
        if let Some(id) = name {
            self.local_items.insert(id.to_string());
        }
        syn::visit::visit_item(self, i);
    }
}

impl Collector {
    fn walk_use_tree(&mut self, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                // `use a::rest` — `a` is a usable path root.
                self.imported.insert(p.ident.to_string());
                self.walk_use_tree(&p.tree);
            }
            syn::UseTree::Name(n) => {
                self.imported.insert(n.ident.to_string());
            }
            syn::UseTree::Rename(r) => {
                // `use a as b` — `b` is the in-scope spelling.
                self.imported.insert(r.rename.to_string());
            }
            syn::UseTree::Glob(_) => self.has_glob = true,
            syn::UseTree::Group(g) => {
                for t in &g.items {
                    self.walk_use_tree(t);
                }
            }
        }
    }
}

/// P34 (riir-ai Issue 981, live evidence): does the for-loop containing
/// `edit_start` carry a LOCAL, SYNTACTIC length proof — a half-open range
/// from literal `0` whose end is a zero-argument `.len()` method call?
///
/// A `needless_range_loop` suggestion replaces `for i in 0..N { coll[i] }`
/// with full-iteration `for x in coll`, mechanically identical ONLY when
/// `N == coll.len()`. clippy establishes that equality with type-aware
/// cross-binding analysis this parse-only lane cannot audit; the 981
/// corruption (`let gs = &mut buf[h * sph..]`, len > sph — one head's decay
/// multiplied into every later head's slab, misread as a GPU kernel bug for
/// a forensic session) is the cost of trusting a proof you cannot see. The
/// only bounds this lane accepts are ones whose equality is syntactic:
/// `0..coll.len()` where `coll` is also the ident every body slot
/// `<coll>[<loop ident>]` indexes — a `len()` of the PARENT buffer over a
/// tail-slice slot (`0..buf.len() { gs[i] }`, `gs = &mut buf[base..]`)
/// passes the end-shape check and declines on receiver identity.
/// Computed bounds (`n`, `a * b`, `len() / heads`),
/// non-zero starts, and inclusive limits (`0..=n` iterates n+1 — a `len()`
/// end there is off by one) all decline; the sound manual forms keep the
/// range visible (`&mut buf[base..][..n]`, `.take(n)`).
///
/// The INNERMOST containing loop is the one judged — a suggestion inside a
/// nested loop belongs to the inner header, not the outer. Unparseable
/// source declines (the whole-file parse gate drops it anyway).
fn range_loop_len_proof(src: &str, edit_start: usize) -> bool {
    use syn::spanned::Spanned;
    use syn::visit::Visit as _;
    /// Receiver-identity slot scan: counts `<coll>[<loop ident>]` positions
    /// and whether every one indexes the bound's ident.
    struct Slots<'a> {
        idx: &'a syn::Ident,
        bound: &'a str,
        n: usize,
        all_match: bool,
    }
    impl<'ast> syn::visit::Visit<'ast> for Slots<'ast> {
        fn visit_expr_index(&mut self, ix: &'ast syn::ExprIndex) {
            let bare = matches!(&*ix.index, syn::Expr::Path(p) if p.path.is_ident(self.idx));
            if bare {
                self.n += 1;
                if single_ident(&ix.expr).is_none_or(|b| b != self.bound) {
                    self.all_match = false;
                }
            }
            syn::visit::visit_expr_index(self, ix);
        }
    }
    struct InnermostFor<'a> {
        start: usize,
        /// (whole-loop span len, loop) — smallest containing loop wins.
        best: Option<(usize, &'a syn::ExprForLoop)>,
    }
    impl<'ast> syn::visit::Visit<'ast> for InnermostFor<'ast> {
        fn visit_expr(&mut self, e: &'ast syn::Expr) {
            if let syn::Expr::ForLoop(fl) = e {
                // The WHOLE loop span (pat + iterable + body): a suggestion's
                // first part may target the pat, which sits outside the
                // iterable's own span.
                let span = e.span().byte_range();
                if span.start <= self.start && self.start < span.end {
                    let smaller = self.best.is_none_or(|(len, _)| span.len() < len);
                    if smaller {
                        self.best = Some((span.len(), fl));
                    }
                }
            }
            syn::visit::visit_expr(self, e);
        }
    }
    let Ok(file) = syn::parse_file(src) else {
        return false;
    };
    let mut v = InnermostFor {
        start: edit_start,
        best: None,
    };
    v.visit_file(&file);
    let Some((_, fl)) = v.best else {
        return false;
    };
    // Plain-ident loop pat only (the proposer's posture).
    let syn::Pat::Ident(pi) = &*fl.pat else {
        return false;
    };
    if pi.by_ref.is_some() || pi.subpat.is_some() {
        return false;
    }
    let syn::Expr::Range(range) = &*fl.expr else {
        return false;
    };
    // Full-prefix iteration only: literal-0 start, half-open limits (a
    // `0..=len()` end iterates one EXTRA element — inclusive limits carry
    // no proof this lane accepts).
    let zero_start = matches!(
        range.start.as_deref(),
        Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(li), .. }))
            if li.base10_digits() == "0"
    );
    let half_open = matches!(range.limits, syn::RangeLimits::HalfOpen(..));
    if !zero_start || !half_open {
        return false;
    }
    // The bound must be a zero-arg `.len()` on a single ident ...
    let Some(syn::Expr::MethodCall(mc)) = range.end.as_deref() else {
        return false;
    };
    if mc.method != "len" || !mc.args.is_empty() {
        return false;
    }
    let Some(bound) = single_ident(&mc.receiver) else {
        return false;
    };
    // ... AND it must name the collection it indexes: every body slot
    // `<coll>[<loop ident>]` (the positions a range-dropping rewrite
    // substitutes) indexes that same ident. A `len()` of the PARENT buffer
    // over a tail-slice slot (`0..buf.len() { gs[i] }`, `gs = &mut
    // buf[1..]`) passes the end-shape check and is exactly as unsound as
    // the plain-ident bound — the receiver identity is the proof.
    let mut slots = Slots {
        idx: &pi.ident,
        bound: &bound,
        n: 0,
        all_match: true,
    };
    slots.visit_block(&fl.body);
    slots.n >= 1 && slots.all_match
}

/// The single ident an expression is (a bare path), else `None` — the
/// receiver-identity seam of [`range_loop_len_proof`].
fn single_ident(e: &syn::Expr) -> Option<String> {
    if let syn::Expr::Path(p) = e {
        return p.path.get_ident().map(ToString::to_string);
    }
    None
}

/// Merge one suggestion's parts into a single atomic edit against `src`.
/// Gap text between parts is copied verbatim; any misaligned or
/// out-of-bounds part refuses the whole merge.
fn merged_suggestion_edit(
    sug: &FeedSuggestion,
    src: &str,
) -> Option<crate::edit_emitter::SourceEdit> {
    let &(first_start, _, _) = sug.parts.first()?;
    let last_end = sug.parts.last()?.1;
    if last_end > src.len() || !src.is_char_boundary(first_start) || !src.is_char_boundary(last_end)
    {
        return None;
    }
    let mut replacement = String::new();
    let mut prev_end = first_start;
    for &(start, end, ref repl) in &sug.parts {
        // `get` fails on misaligned or out-of-bounds gaps — refuse.
        replacement.push_str(src.get(prev_end..start)?);
        replacement.push_str(repl);
        prev_end = end;
    }
    Some(crate::edit_emitter::SourceEdit {
        start: first_start,
        end: last_end,
        replacement,
    })
}

/// Splice SORTED, non-overlapping, boundary-validated edits into a copy —
/// the parse-gate's scratch application (no selection semantics of its
/// own; callers validate before calling).
fn splice_sorted(src: &str, edits: &[crate::edit_emitter::SourceEdit]) -> String {
    let mut out = String::with_capacity(src.len());
    let mut pos = 0usize;
    for e in edits {
        if let Some(seg) = src.get(pos..e.start) {
            out.push_str(seg);
        }
        out.push_str(&e.replacement);
        pos = e.end;
    }
    if let Some(seg) = src.get(pos..) {
        out.push_str(seg);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(level: &str, code: Option<&str>, file: &str, line: u64, primary: bool) -> String {
        let code_json = code.map_or("null".to_string(), |c| format!(r#"{{"code": "{c}"}}"#));
        format!(
            r#"{{"reason": "compiler-message", "message": {{"level": "{level}", "code": {code_json}, "spans": [{{"file_name": "{file}", "line_start": {line}, "is_primary": {primary}}}]}}}}"#
        )
    }

    #[test]
    fn parses_a_clippy_warning_with_primary_span() {
        let stream = format!(
            "{}\n{}\n",
            row(
                "warning",
                Some("clippy::collapsible_if"),
                "tests/art_chaos.rs",
                320,
                true
            ),
            r#"{"reason": "build-finished", "success": true}"#
        );
        let got = parse_clippy_feed(&stream);
        assert_eq!(
            got,
            vec![ClippyDiagnostic {
                span: None,
                file: "tests/art_chaos.rs".to_string(),
                line: 320,
                lint: "collapsible_if".to_string(),
                suggestion: None,
            }]
        );
    }

    #[test]
    fn prefers_the_primary_span_over_the_first() {
        let stream = format!(
            "{}\n",
            r#"{"reason": "compiler-message", "message": {"level": "warning", "code": {"code": "clippy::collapsible_if"}, "spans": [{"file_name": "src/other.rs", "line_start": 1, "is_primary": false}, {"file_name": "src/lib.rs", "line_start": 42, "is_primary": true}]}}"#
        );
        let got = parse_clippy_feed(&stream);
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].file.as_str(), got[0].line), ("src/lib.rs", 42));
    }

    #[test]
    fn ignores_unlisted_rustc_codes_notes_and_malformed_lines() {
        let stream = format!(
            "{}\n{}\n{}\nnot json\n",
            row("warning", Some("unused_variables"), "src/a.rs", 3, true),
            row("note", Some("clippy::collapsible_if"), "src/a.rs", 4, true),
            row(
                "error",
                Some("clippy::needless_return"),
                "src/b.rs",
                5,
                true
            ),
        );
        let got = parse_clippy_feed(&stream);
        // -W runs report lints as "warning"; -D runs as "error" — both count.
        assert_eq!(
            got,
            vec![ClippyDiagnostic {
                span: None,
                file: "src/b.rs".to_string(),
                line: 5,
                lint: "needless_return".to_string(),
                suggestion: None,
            }]
        );
    }

    #[test]
    fn dedups_repeated_diagnostics() {
        let line = row(
            "warning",
            Some("clippy::collapsible_if"),
            "src/lib.rs",
            7,
            true,
        );
        let got = parse_clippy_feed(&format!("{line}\n{line}\n"));
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn path_tails_match_on_component_boundaries_only() {
        assert!(paths_ref_match("src/lib.rs", "crate/src/lib.rs"));
        assert!(paths_ref_match("crate\\src\\lib.rs", "src/lib.rs"));
        assert!(paths_ref_match("src/lib.rs", "src/lib.rs"));
        assert!(!paths_ref_match("a/mod.rs", "b/mod.rs"));
        assert!(!paths_ref_match("lib.rs", "my_lib.rs"));
    }

    // ── P21: suggestion capture (the probe-measured shape — clippy 1.98,
    // `.raw/oracle_probe` 2026-09-14 — is a TWO-PART suggestion in ONE
    // child: method rename + `false, ` deletion, `(` gap preserved).

    /// One diagnostic row carrying a suggestion child.
    fn row_with_suggestion(
        file: &str,
        line: u64,
        lint_id: &str,
        parts: &[(u64, u64, &str, &str)],
    ) -> String {
        let spans: Vec<String> = parts
            .iter()
            .map(|(bs, be, repl, applic)| {
                format!(
                    r#"{{"file_name": "{file}", "byte_start": {bs}, "byte_end": {be}, "suggested_replacement": "{repl}", "suggestion_applicability": "{applic}"}}"#
                )
            })
            .collect();
        format!(
            r#"{{"reason": "compiler-message", "message": {{"level": "warning", "code": {{"code": "clippy::{lint_id}"}}, "spans": [{{"file_name": "{file}", "line_start": {line}, "is_primary": true}}], "children": [{{"level": "help", "message": "for further information", "spans": []}}, {{"level": "help", "message": "use is_some_and instead", "spans": [{}]}}]}}}}"#,
            spans.join(", ")
        )
    }

    #[test]
    fn captures_multipart_machine_applicable_suggestion() {
        // Probe shape: `map_or` → `is_some_and` + delete `false, `.
        let stream = row_with_suggestion(
            "src/lib.rs",
            11,
            "unnecessary_map_or",
            &[
                (467, 473, "is_some_and", "MachineApplicable"),
                (474, 481, "", "MachineApplicable"),
            ],
        );
        let got = parse_clippy_feed(&stream);
        assert_eq!(got.len(), 1);
        let sug = got[0].suggestion.as_ref().expect("suggestion captured");
        assert_eq!(
            sug.parts,
            vec![
                (467usize, 473usize, "is_some_and".to_string()),
                (474, 481, String::new()),
            ]
        );
    }

    #[test]
    fn maybe_incorrect_suggestion_refused() {
        let stream = row_with_suggestion(
            "src/lib.rs",
            3,
            "some_lint",
            &[(10, 16, "rename", "MaybeIncorrect")],
        );
        let got = parse_clippy_feed(&stream);
        assert_eq!(got.len(), 1);
        assert!(got[0].suggestion.is_none(), "unsure grade must refuse");
    }

    #[test]
    fn multi_child_suggestion_refused() {
        // Two children each carrying a replacement span (the move class).
        // Plain data — single braces, no format! (the {{ }} escapes only
        // exist for format!, and clippy's useless_format `.to_string()` fix
        // would otherwise leave them doubled in the literal).
        let stream = r#"{"reason": "compiler-message", "message": {"level": "warning", "code": {"code": "clippy::some_lint"}, "spans": [{"file_name": "src/lib.rs", "line_start": 3, "is_primary": true}], "children": [{"level": "help", "spans": [{"file_name": "src/lib.rs", "byte_start": 10, "byte_end": 16, "suggested_replacement": "a", "suggestion_applicability": "MachineApplicable"}]}, {"level": "help", "spans": [{"file_name": "src/lib.rs", "byte_start": 50, "byte_end": 50, "suggested_replacement": "b", "suggestion_applicability": "MachineApplicable"}]}]}}"#.to_string();
        let got = parse_clippy_feed(&stream);
        assert_eq!(got.len(), 1);
        assert!(got[0].suggestion.is_none(), "multi-child must refuse");
    }

    #[test]
    fn cross_file_part_refused() {
        let stream = row_with_suggestion(
            "src/lib.rs",
            3,
            "some_lint",
            &[(10, 16, "x", "MachineApplicable")],
        );
        // Patch the PART's file to differ from the primary's.
        let stream = stream.replace(
            "\"file_name\": \"src/lib.rs\", \"byte_start\": 10",
            "\"file_name\": \"src/other.rs\", \"byte_start\": 10",
        );
        let got = parse_clippy_feed(&stream);
        assert_eq!(got.len(), 1);
        assert!(got[0].suggestion.is_none());
    }

    #[test]
    fn dedup_upgrades_a_suggestionless_first_occurrence() {
        let bare = row(
            "warning",
            Some("clippy::unnecessary_map_or"),
            "src/lib.rs",
            11,
            true,
        );
        let with = row_with_suggestion(
            "src/lib.rs",
            11,
            "unnecessary_map_or",
            &[(20, 26, "is_some_and", "MachineApplicable")],
        );
        let got = parse_clippy_feed(&format!("{bare}\n{with}\n"));
        assert_eq!(got.len(), 1, "same (file,line,lint) dedups");
        assert!(got[0].suggestion.is_some(), "the repeat upgrades the row");
    }

    // ── P21: the oracle edit consumer.

    /// A src whose `map_or(false, ` site sits at a KNOWN byte offset.
    fn probe_src() -> String {
        "fn f(items: &[u32]) -> bool {\n    items.iter().min().map_or(false, |x| *x > 1)\n}\n"
            .to_string()
    }

    fn mapor_feed(src: &str) -> Vec<ClippyDiagnostic> {
        let off = src.find("map_or").expect("fixture has the site");
        vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 2,
            lint: "unnecessary_map_or".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![
                    (off, off + 6, "is_some_and".to_string()),
                    // `(false, ` after the method name: `(` gap + 7-byte delete
                    (off + 7, off + 14, String::new()),
                ],
            }),
        }]
    }

    /// Issue 120: `doc_markdown` suggestions are single-part
    /// `MachineApplicable` backtick wraps — once the lint is in the lane's
    /// corpus set, the oracle consumes clippy's own span verbatim (the
    /// e2e dogfood at landing ran the real binary against the proposer's
    /// own module docs; this unit test pins the lane-set gate itself).
    #[test]
    fn oracle_edits_consumes_doc_markdown_backtick_wrap() {
        let src = "/// Runs the shader_perf stage over a HashMap.\nfn stage() {}\n";
        let off = src.find("shader_perf").unwrap();
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 1,
            lint: "doc_markdown".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off, off + "shader_perf".len(), "`shader_perf`".to_string())],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["doc_markdown"], false);
        assert_eq!(lane.dropped, 0);
        assert_eq!(lane.edits.len(), 1);
        assert_eq!(lane.edits[0].rule_id, "doc_markdown");
        assert_eq!(lane.edits[0].edit.replacement, "`shader_perf`");
        let patched = splice_sorted(src, std::slice::from_ref(&lane.edits[0].edit));
        assert!(
            patched.contains("Runs the `shader_perf` stage"),
            "{patched}"
        );
        // The lane-set gate is the point: the SAME feed is refused when
        // the lint is not in the lane (the corpus-gap signal).
        let refused = oracle_edits(&feed, "src/lib.rs", src, &["collapsible_if"], false);
        assert_eq!(refused.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
    }

    // ── the rustc-lint allowlist (Tier-1 batch, verdict C1) ───────────

    #[test]
    fn admits_the_allowlisted_rustc_lint_at_both_levels() {
        let stream = format!(
            "{}\n{}\n{}\n",
            row("warning", Some("unused_mut"), "src/a.rs", 3, true),
            row("error", Some("unused_mut"), "src/a.rs", 9, true),
            row("warning", Some("unused_variables"), "src/a.rs", 12, true),
        );
        let got = parse_clippy_feed(&stream);
        // The allowlisted rustc lint is admitted at -W (warning) AND -D
        // (error) level; `unused_variables` — not on the allowlist — stays
        // rejected.
        assert_eq!(got.len(), 2);
        assert!(got.iter().all(|d| d.lint == "unused_mut"));
    }

    #[test]
    fn parses_an_allowlisted_rustc_lint_with_its_suggestion() {
        // The real cargo-clippy shape for `unused_mut`: the code carries
        // NO `clippy::` prefix and the help child carries a single-part
        // MachineApplicable deletion (the `mut` keyword).
        let stream = r#"{"reason":"compiler-message","message":{"level":"warning","message":"variable does not need to be mutable","code":{"code":"unused_mut"},"spans":[{"file_name":"src/lib.rs","byte_start":30,"byte_end":34,"line_start":2,"is_primary":true,"suggested_replacement":null,"suggestion_applicability":null}],"children":[{"level":"help","message":"remove this `mut`","spans":[{"file_name":"src/lib.rs","byte_start":30,"byte_end":34,"suggested_replacement":"","suggestion_applicability":"MachineApplicable"}]}]}}"#;
        let got = parse_clippy_feed(stream);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].lint, "unused_mut");
        let sug = got[0].suggestion.as_ref().unwrap();
        // The REAL span shape: `mut ` — 4 bytes, replacement "" (captured
        // 2026-12-09, clippy 1.99.0).
        assert_eq!(sug.parts, vec![(30, 34, String::new())]);
    }

    // ── the unused_mut feature-casualty gate (Tier-1 batch, verdict C2) ─

    fn unused_mut_feed_at(_src: &str, off: usize) -> Vec<ClippyDiagnostic> {
        vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 1,
            lint: "unused_mut".to_string(),
            suggestion: Some(FeedSuggestion {
                // rustc's real span covers `mut ` (4 bytes — the keyword
                // plus its trailing space; captured 2026-12-09).
                parts: vec![(off, off + 4, String::new())],
            }),
        }]
    }

    fn let_mut_off(src: &str) -> usize {
        src.find("let mut").expect("let mut present") + 4
    }

    #[test]
    fn unused_mut_plain_case_consumes() {
        let src = "fn f() -> i32 {\n    let mut x = 0;\n    x += 1;\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.dropped, 0);
        assert_eq!(lane.edits.len(), 1);
        let patched = splice_sorted(src, std::slice::from_ref(&lane.edits[0].edit));
        assert!(patched.contains("let x = 0;"), "{patched}");
    }

    #[test]
    fn unused_mut_cfg_present_but_no_mutation_consumes() {
        // The realistic cfg-heavy shape: the lint FIRED, so the binding is
        // never mutated anywhere (the cfg'd line is a plain use). The gate
        // must not over-refuse it.
        let src = "fn f() -> i32 {\n    let mut x = 0;\n    #[cfg(feature = \"g\")]
    other(x);\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.dropped, 0, "a plain use under cfg is not a casualty");
        assert_eq!(lane.edits.len(), 1);
    }

    #[test]
    fn unused_mut_macro_and_range_reads_under_cfg_consume() {
        // The inverted check's over-refusal floor, extended: a macro LATER
        // argument and a range bound are provable reads even under cfg.
        let src = "fn f() -> usize {\n    let mut x = 0;\n    #[cfg(feature = \"g\")]\n    {\n        write_log!(\"{}\", x);\n    }\n    #[cfg(feature = \"g\")]\n    for a in x..10 {\n        let _ = a;\n    }\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.dropped, 0, "macro later-arg and range reads are reads");
        assert_eq!(lane.edits.len(), 1);
    }

    #[test]
    fn unused_mut_cfg_index_assignment_refuses() {
        // Cross-check hole 1: `x[i] = v` — the `[` after the name is an
        // assignment target the old allow-list missed (silent pass).
        let src = "fn f() -> usize {\n    let mut x = [0i32; 3];\n    #[cfg(feature = \"f\")]\n    {\n        x[0] = 1;\n    }\n    x[1]\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "index assignment under cfg must refuse"
        );
        assert_eq!(lane.dropped, 1);
    }

    #[test]
    fn unused_mut_cfg_deref_assignment_refuses() {
        // Cross-check hole 2: `*x = v` (and the reborrows `&mut *x`).
        let deref_assign = "fn f() -> usize {\n    let mut x = Box::new(0i32);\n    #[cfg(feature = \"f\")]\n    {\n        *x = 2;\n    }\n    *x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(deref_assign, let_mut_off(deref_assign)),
            "src/lib.rs",
            deref_assign,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "deref assignment under cfg must refuse"
        );
        let reborrow = "fn f() -> usize {\n    let mut x = Box::new(0i32);\n    #[cfg(feature = \"f\")]\n    {\n        let r = &mut *x;\n        *r = 3;\n    }\n    *x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(reborrow, let_mut_off(reborrow)),
            "src/lib.rs",
            reborrow,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "&mut *x reobrrrow under cfg must refuse"
        );
    }

    #[test]
    fn unused_mut_cfg_fnmut_call_refuses() {
        // Cross-check hole 3: `x()` — a stored FnMut call mutates through
        // `&mut self`.
        let src = "fn f() -> i32 {\n    let mut x = || 0i32;\n    #[cfg(feature = \"f\")]\n    {\n        x();\n    }\n    x()\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "a FnMut call under cfg must refuse"
        );
    }

    #[test]
    fn unused_mut_cfg_macro_first_arg_refuses() {
        // Cross-check hole 4: `write!(x, …)` — the macro expansion takes
        // `x` by `&mut` (write_fmt); the first-arg seat refuses while a
        // later-arg read consumes (the positive companion above).
        let src = "fn f() -> usize {\n    let mut x = String::new();\n    #[cfg(feature = \"f\")]\n    {\n        write!(x, \"a\");\n    }\n    x.len()\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "a macro first-arg under cfg must refuse"
        );
    }

    #[test]
    fn unused_mut_cfg_gated_assignment_refuses() {
        // The verdict's exact casualty shape — and per the round-3
        // verdict's nit, the cfg block carries ONLY the compound form so
        // the proof triggers ITS refusal by itself (the plain assignment's
        // refusal rides the dedicated cfg-gated test). The `let` sits
        // OUTSIDE the gate; the only mutation lives inside it. The
        // default-posture compile gate would stay green after the deletion
        // — the feature-on build would not.
        let src = "fn f() -> i32 {\n    let mut x = 0;\n    #[cfg(feature = \"f\")]\n    {\n        x += 1;\n    }\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        assert_eq!(lane.dropped, 1, "the refusal lands in the dropped bucket");
    }

    #[test]
    fn unused_mut_cfg_gated_method_call_refuses() {
        let src = "fn f(v: &mut Vec<i32>) {\n    let mut w = Vec::new();\n    #[cfg(feature = \"f\")]\n    {\n        w.push(1);\n    }\n    *v = w;\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(src, let_mut_off(src)),
            "src/lib.rs",
            src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
    }

    #[test]
    fn unused_mut_cfg_attr_allow_spelling_refuses() {
        // The deliberate feature-posture spelling the codebase itself
        // uses — the attribute names the lint, so the mut is load-bearing
        // somewhere this posture cannot see. Both spellings (above the
        // fn, above the let) refuse.
        let fn_attr = "#[cfg_attr(not(feature = \"f\"), allow(unused_mut))]\nfn f() -> i32 {\n    let mut x = 0;\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(fn_attr, let_mut_off(fn_attr)),
            "src/lib.rs",
            fn_attr,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        let let_attr = "fn f() -> i32 {\n    #[cfg_attr(not(feature = \"f\"), allow(unused_mut))]\n    let mut x = 0;\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(let_attr, let_mut_off(let_attr)),
            "src/lib.rs",
            let_attr,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
    }

    #[test]
    fn unused_mut_non_let_and_complex_pattern_shapes_refuse() {
        // `for mut x in` and a tuple-pattern `let` are outside the lane's
        // name-based scan → refuse.
        let for_src = "fn f(it: impl Iterator<Item = i32>) {\n    for mut x in it {\n        let _ = x;\n    }\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(for_src, for_src.find("mut").unwrap()),
            "src/lib.rs",
            for_src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        let tuple_src = "fn f(p: (i32, i32)) {\n    let mut (a, b) = p;\n    let _ = (a, b);\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(tuple_src, tuple_src.find("mut").unwrap()),
            "src/lib.rs",
            tuple_src,
            &["unused_mut"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
    }

    #[test]
    fn unused_mut_cfg_compound_assignment_refuses() {
        // The cross-check round-2 regression finding: the safe-context
        // inversion's single-character binary-operator tokens
        // prefix-matched `+=`/`<<=` — the most common casualty shape read
        // as safe. The compound-assign check must run FIRST; both spellings
        // refuse.
        let plus_eq = "fn f() -> i32 {\n    let mut x = 0;\n    #[cfg(feature = \"f\")]\n    {\n        x += 1;\n    }\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(plus_eq, let_mut_off(plus_eq)),
            "src/lib.rs",
            plus_eq,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "compound assignment under cfg must refuse"
        );
        assert_eq!(lane.dropped, 1);
        let shift_eq = "fn f() -> i32 {\n    let mut x = 0i32;\n    #[cfg(feature = \"f\")]\n    {\n        x <<= 1;\n    }\n    x\n}\n";
        let lane = oracle_edits(
            &unused_mut_feed_at(shift_eq, let_mut_off(shift_eq)),
            "src/lib.rs",
            shift_eq,
            &["unused_mut"],
            false,
        );
        assert_eq!(
            lane.edits,
            [] as [crate::edit_emitter::RuleEdit; 0],
            "a shift-assign under cfg must refuse"
        );
    }

    #[test]
    fn unused_mut_two_feature_set_compile_proof() {
        // The verdict's process row: two feature sets, REAL rustc. The
        // refused fix would have broken the feature-on build — proving the
        // casualty refusal is load-bearing, not decoration. Skips loud
        // without rustc on PATH (a deferral, never a green).
        let dir = std::env::temp_dir().join(format!("unused_mut_proof_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("fixture.rs");
        let src = "fn f() -> i32 {\n    let mut x = 0;\n    #[cfg(feature = \"f\")]\n    {\n        x += 1;\n    }\n    x\n}\n";
        std::fs::write(&path, src).expect("fixture written");
        let out = dir.join("out.rmeta");
        let compile = |extra: &[&str]| {
            std::process::Command::new("rustc")
                .args([
                    "--edition",
                    "2021",
                    "--crate-type",
                    "lib",
                    "--emit=metadata",
                ])
                .args(extra)
                .arg("-o")
                .arg(&out)
                .arg(&path)
                .output()
        };
        let Ok(base) = compile(&[]) else {
            let _ = std::fs::remove_dir_all(&dir);
            eprintln!("SKIP: rustc not on PATH");
            return;
        };
        assert!(
            base.status.success(),
            "untouched fixture compiles at the default posture: {}",
            String::from_utf8_lossy(&base.stderr)
        );
        let feature_on = compile(&["--cfg", "feature=\"f\""]).expect("rustc ran");
        assert!(
            feature_on.status.success(),
            "untouched fixture compiles with the feature on (the mut is load-bearing there): {}",
            String::from_utf8_lossy(&feature_on.stderr)
        );
        // Deleting the `mut` (what the lane WOULD do unguarded) breaks the
        // feature-on build while the default stays green.
        std::fs::write(&path, src.replace("let mut x", "let x")).expect("fixture rewritten");
        let fixed_default = compile(&[]).expect("rustc ran");
        let fixed_feature = compile(&["--cfg", "feature=\"f\""]).expect("rustc ran");
        assert!(fixed_default.status.success());
        assert!(
            !fixed_feature.status.success(),
            "the deleted mut MUST break the feature-on build — the refusal is load-bearing: {}",
            String::from_utf8_lossy(&fixed_feature.stderr)
        );
        // The cross-check round-2 extension: the index-assignment and
        // FnMut-call casualty shapes — real compiling code at BOTH
        // postures untouched, broken at the feature-on one by the
        // deletion (the two shapes the original proof did not cover).
        let src2 = "fn f() -> usize {\n    let mut a = [0i32; 3];\n    let mut c = || 0i32;\n    #[cfg(feature = \"f\")]\n    {\n        a[0] = 1;\n        c();\n    }\n    #[cfg(not(feature = \"f\"))]\n    {\n        let _ = (&a, &c);\n    }\n    0\n}\n";
        std::fs::write(&path, src2).expect("fixture 2 written");
        let proof2_base = compile(&[]).expect("rustc ran");
        let proof2_feature = compile(&["--cfg", "feature=\"f\""]).expect("rustc ran");
        assert!(
            proof2_base.status.success(),
            "untouched fixture 2 compiles at the default posture: {}",
            String::from_utf8_lossy(&proof2_base.stderr)
        );
        assert!(
            proof2_feature.status.success(),
            "untouched fixture 2 compiles with the feature on: {}",
            String::from_utf8_lossy(&proof2_feature.stderr)
        );
        let proof2_fixed = src2
            .replace("let mut a", "let a")
            .replace("let mut c", "let c");
        std::fs::write(&path, proof2_fixed).expect("fixture 2 rewritten");
        let proof2_fixed_default = compile(&[]).expect("rustc ran");
        let proof2_fixed_feature = compile(&["--cfg", "feature=\"f\""]).expect("rustc ran");
        assert!(proof2_fixed_default.status.success());
        assert!(
            !proof2_fixed_feature.status.success(),
            "the deleted muts MUST break the feature-on build (index assign + FnMut call): {}",
            String::from_utf8_lossy(&proof2_fixed_feature.stderr)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn oracle_finding_target_and_rustc_lane_predicate() {
        // The clippy_verify oracle's two halves (the cross-check verdict's
        // finding): allowlisted rustc builtins match by the BARE code and
        // never get a `-W clippy::` flag; clippy lints keep both
        // spellings.
        assert!(is_rustc_lane_lint("unused_mut"));
        assert!(!is_rustc_lane_lint("needless_return"));
        assert_eq!(oracle_finding_target("unused_mut"), "unused_mut");
        assert_eq!(
            oracle_finding_target("needless_return"),
            "clippy::needless_return"
        );
    }

    // ── the too_many_arguments draft advisory (Tier-1 batch, verdict T2) ─

    #[test]
    fn too_many_arguments_advisories_match_paths_and_lints() {
        let feed = vec![
            ClippyDiagnostic {
                span: None,
                file: "src/lib.rs".to_string(),
                line: 7,
                lint: "too_many_arguments".to_string(),
                suggestion: None,
            },
            ClippyDiagnostic {
                span: None,
                file: "src/lib.rs".to_string(),
                line: 9,
                lint: "unused_mut".to_string(),
                suggestion: None,
            },
            ClippyDiagnostic {
                span: None,
                file: "src/other.rs".to_string(),
                line: 3,
                lint: "too_many_arguments".to_string(),
                suggestion: None,
            },
        ];
        let got = too_many_arguments_advisories(&feed, "crate/src/lib.rs");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, 7);
        assert!(got[0].1.contains("reason = "), "{}", got[0].1);
        assert!(got[0].1.contains("<fill in"), "{}", got[0].1);
    }

    /// P122: clippy's own `identity_op` suggestion for an index-bracket
    /// operand is paren-wrapped (`m[2 * 3 + 0]` → `(2 * 3)` — precedence
    /// armor), and the armor trips `unnecessary_parens` on the next run
    /// (the influence-ring lane's field evidence). At an index position
    /// the lane strips the pair; the replacement still applies.
    #[test]
    fn identity_op_index_parens_stripped() {
        let src = "fn f(m: &[i32]) -> i32 { m[2 * 3 + 0] }\n";
        let off = src.find("2 * 3 + 0").unwrap();
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 1,
            lint: "identity_op".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off, off + "2 * 3 + 0".len(), "(2 * 3)".to_string())],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["identity_op"], false);
        assert_eq!(lane.dropped, 0);
        assert_eq!(lane.paren_stripped, 1);
        assert_eq!(lane.edits.len(), 1);
        assert_eq!(lane.edits[0].edit.replacement, "2 * 3");
        let patched = splice_sorted(src, std::slice::from_ref(&lane.edits[0].edit));
        assert!(patched.contains("m[2 * 3]"), "{patched}");
        assert!(!patched.contains("[("), "armor survived: {patched}");
        syn::parse_file(&patched).expect("re-parses");
    }

    /// P122 refusals: the strip is provable ONLY at an index position for
    /// a FULLY wrapped replacement — every other shape keeps clippy's
    /// text verbatim (the P21 trust anchor).
    #[test]
    fn identity_op_paren_strip_refusals() {
        let feed_at = |src: &str, needle: &str, repl: &str| {
            let off = src.find(needle).unwrap();
            vec![ClippyDiagnostic {
                span: None,
                file: "src/lib.rs".to_string(),
                line: 1,
                lint: "identity_op".to_string(),
                suggestion: Some(FeedSuggestion {
                    parts: vec![(off, off + needle.len(), repl.to_string())],
                }),
            }]
        };
        // not an index position (statement context) — verbatim
        let src = "fn f(n: i32) -> i32 { n + 0 }\n";
        let lane = oracle_edits(
            &feed_at(src, "n + 0", "(n)"),
            "src/lib.rs",
            src,
            &["identity_op"],
            false,
        );
        assert_eq!(lane.paren_stripped, 0);
        assert_eq!(lane.edits[0].edit.replacement, "(n)");
        // partially wrapped text (`(a) + (b)`) — the first pair is not the
        // whole form; verbatim
        let src = "fn f(m: &[i32]) -> i32 { m[(1) + (2) + 0] }\n";
        let lane = oracle_edits(
            &feed_at(src, "(1) + (2) + 0", "(1) + (2)"),
            "src/lib.rs",
            src,
            &["identity_op"],
            false,
        );
        assert_eq!(lane.paren_stripped, 0);
        assert_eq!(lane.edits[0].edit.replacement, "(1) + (2)");
        // index position but bare replacement — nothing to strip
        let src = "fn f(m: &[i32]) -> i32 { m[1 * 2 + 0] }\n";
        let lane = oracle_edits(
            &feed_at(src, "1 * 2 + 0", "2"),
            "src/lib.rs",
            src,
            &["identity_op"],
            false,
        );
        assert_eq!(lane.paren_stripped, 0);
        assert_eq!(lane.edits[0].edit.replacement, "2");
    }

    #[test]
    fn oracle_edits_merge_parts_with_gap_text_preserved() {
        let src = probe_src();
        let off = src.find("map_or").unwrap();
        let lane = oracle_edits(
            &mapor_feed(&src),
            "src/lib.rs",
            &src,
            &["unnecessary_map_or"],
            false,
        );
        assert_eq!(lane.dropped, 0);
        assert_eq!(lane.edits.len(), 1);
        let edit = &lane.edits[0].edit;
        assert_eq!(edit.start, off);
        assert_eq!(edit.end, off + 14);
        assert_eq!(edit.replacement, "is_some_and(");
        // The full splice produces the probe's verified terminal form.
        let patched = splice_sorted(&src, std::slice::from_ref(edit));
        assert!(
            patched.contains("items.iter().min().is_some_and(|x| *x > 1)"),
            "terminal form wrong: {patched}"
        );
        syn::parse_file(&patched).expect("parses");
    }

    #[test]
    fn oracle_edits_refuse_lints_outside_the_lane() {
        let src = probe_src();
        let lane = oracle_edits(
            &mapor_feed(&src),
            "src/lib.rs",
            &src,
            &["collapsible_if"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        assert_eq!(lane.dropped, 0, "out-of-lane is not a drop, it is a skip");
    }

    #[test]
    fn oracle_edits_refuse_non_matching_files() {
        let src = probe_src();
        let lane = oracle_edits(
            &mapor_feed(&src),
            "other/mod.rs",
            &src,
            &["unnecessary_map_or"],
            false,
        );
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
    }

    // ── P104: the oracle door's scope guard (the E0433 class) ──────────

    /// One diagnostic whose suggestion replaces `old` with `new` (both
    /// located by substring in `src`), under a lane lint the other
    /// guards do not key on.
    fn scope_feed(src: &str, old: &str, new: &str) -> Vec<ClippyDiagnostic> {
        let off = src.find(old).expect("marker");
        vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 1,
            lint: "unnecessary_map_or".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off, off + old.len(), new.to_string())],
            }),
        }]
    }

    // i262: the let-chain class — an edition-blind posture declines the
    // merged replacement that introduces `if let … && …`; an unlocked
    // posture consumes it. The measured incident: `cargo refine fix` on an
    // edition-2021 crate KEPT a let-chain write the compile gate proved
    // (clippy 1.99 only emits the collapse on a 2024 crate, so the guard
    // is the hand-fed/future-clippy armor).
    #[test]
    fn oracle_edits_decline_let_chain_on_edition_blind_posture() {
        let src = "fn f(o: Option<u32>, n: u32) {\n    if let Some(v) = o {\n        if v > n {\n            work();\n        }\n    }\n}\n";
        let off = src
            .find("if let Some(v) = o {")
            .expect("fixture has the site");
        let covered = "if let Some(v) = o {";
        let repl = "if let Some(v) = o && v > n {";
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 2,
            lint: "collapsible_if".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off, off + covered.len(), repl.to_string())],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["collapsible_if"], false);
        assert!(
            lane.edits.is_empty(),
            "chain must decline: {:?}",
            lane.edits
        );
        assert_eq!(lane.dropped, 1, "the decline lands in the dropped bucket");
        // Control: the SAME suggestion at an UNLOCKED posture consumes.
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["collapsible_if"], true);
        assert_eq!(lane.edits.len(), 1, "unlocked posture consumes");
        assert_eq!(lane.edits[0].edit.replacement, repl);
        syn::parse_file(&splice_sorted(
            src,
            std::slice::from_ref(&lane.edits[0].edit),
        ))
        .expect("parses");
    }

    #[test]
    fn oracle_edits_let_guard_never_touches_plain_suggestions() {
        // The P21 trust anchor is intact: a non-let replacement consumes
        // at every posture, and a let-chain-shaped STRING LITERAL inside
        // the replacement is not the shape (the detector reads code, not
        // data — and a plain `&&` without a `let` head never triggers).
        let src = "fn f(a: bool, b: bool) {\n    if a {\n        if b {\n            work();\n        }\n    }\n}\n";
        let off = src.find("if a {").expect("fixture has the site");
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 2,
            lint: "collapsible_if".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off, off + "if a {".len(), "if a && b {".to_string())],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["collapsible_if"], false);
        assert_eq!(lane.edits.len(), 1, "plain &&-fold consumes edition-blind");
        assert_eq!(lane.dropped, 0);
    }

    #[test]
    fn p104_scope_index_direct() {
        let src = "use a::b::{c};\nmod inner {\n    use super::*;\n}\nstruct Local;\n";
        let idx = FileScopeIndex::build(src);
        assert!(idx.has_glob, "the glob must be seen");
        for ok in [
            "a::x",
            "b::c::d",
            "c::new",
            "Local::new",
            "std::mem::take",
            "crate::x::y",
            "super::x",
            "Vec::<u8>::new()",
        ] {
            assert!(idx.replacement_in_scope(ok), "{ok} must pass");
        }
        for bad in [
            "draft::corpus_index::ScoredRule",
            "traj_store::TrajNeighbor",
        ] {
            assert!(!idx.replacement_in_scope(bad), "{bad} must decline");
        }
        // String contents are text, not paths.
        assert!(idx.replacement_in_scope("let s = \"a::b::c\";"));
        // Line comments are skipped too.
        assert!(idx.replacement_in_scope("// draft::corpus_index::ScoredRule\nlet x = 1;"));
    }

    #[test]
    fn oracle_edits_decline_crate_root_path_under_glob() {
        // The P98 dogfood's E0433 shape: the suggestion spells the type
        // as a crate-root-relative path; the file's tests mod sees names
        // bare via `use super::*` — which covers the bare type, never the
        // module path. The patched file still PARSES (the whole-file gate
        // is syntax-only), so only the scope guard can catch it.
        let src = "mod inner {\n    use super::*;\n\n    fn check(\n        items: &[DraftPair],\n    ) -> bool {\n        items.iter().min().map_or(false, |x| *x > 1)\n    }\n}\n";
        let feed = scope_feed(
            src,
            "map_or(false, |x| *x > 1)",
            "is_some_and(|x: &draft::corpus_index::ScoredRule| *x > 1)",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        assert_eq!(lane.path_scope_declined, 1, "the scope guard declines");
        assert_eq!(lane.dropped, 0, "a decline is not a drop");
    }

    #[test]
    fn oracle_edits_decline_unimported_root_without_glob() {
        // No glob in the file: an unexplained root declines regardless of
        // leading case.
        let src = "fn check(x: u32) -> bool {\n    x.map_or(false, |v| v > 1)\n}\n";
        let feed = scope_feed(
            src,
            "map_or(false, |v| v > 1)",
            "is_some_and(|v: &SomeType::Assoc| v > 1)",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        assert_eq!(lane.path_scope_declined, 1);
    }

    #[test]
    fn oracle_edits_pass_imported_and_glob_plausible_roots() {
        // An imported prefix root passes...
        let src = "use draft::corpus_index;\n\nfn check(x: u32) -> bool {\n    x.map_or(false, |v| v > 1)\n}\n";
        let feed = scope_feed(
            src,
            "map_or(false, |v| v > 1)",
            "is_some_and(|v: &corpus_index::ScoredRule| v > 1)",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits.len(), 1, "imported root passes");
        assert_eq!(lane.path_scope_declined, 0);

        // ...and a glob-file UPPERCASE root passes (the P98 bare-name
        // lesson: `use super::*` covers type names).
        let src = "mod inner {\n    use super::*;\n\n    fn check(x: u32) -> bool {\n        x.map_or(false, |v| v > 1)\n    }\n}\n";
        let feed = scope_feed(
            src,
            "map_or(false, |v| v > 1)",
            "is_some_and(|v: &ScoredRule::Assoc| v > 1)",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits.len(), 1, "glob-plausible type root passes");
        assert_eq!(lane.path_scope_declined, 0);
    }

    // ── P34: the needless_range_loop length proof (riir-ai Issue 981) ──

    /// One `needless_range_loop` diagnostic whose suggestion rewrites the
    /// loop header `header_old` → `header_new` plus one index slot
    /// `slot_old` → `slot_new` (both located by substring).
    fn range_loop_feed(
        src: &str,
        header_old: &str,
        header_new: &str,
        slot_old: &str,
        slot_new: &str,
    ) -> Vec<ClippyDiagnostic> {
        let h = src.find(header_old).expect("header marker");
        let s = src.find(slot_old).expect("slot marker");
        vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 1,
            lint: "needless_range_loop".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![
                    (h, h + header_old.len(), header_new.to_string()),
                    (s, s + slot_old.len(), slot_new.to_string()),
                ],
            }),
        }]
    }

    // The doc-command decline arm is `#[cfg(feature = "clippy_lints")]`-
    // gated (issue 135 T4 mirrors a proposer rule, so the arm exists only
    // under the domain's own feature). Each posture asserts its OWN true
    // expectation — the feature-gated-count law.
    #[cfg(feature = "clippy_lints")]
    #[test]
    fn oracle_edits_decline_doc_markdown_on_command_lines() {
        // Issue 135 T4: clippy's own suggestion for the reflex-site line is
        // the argv-token backtick — declined at the oracle door too, while
        // the same lint on a prose line is still consumed.
        let src = "//! Regen the shader_perf corpus.\n//!   cargo run --bin gen_corpus\npub fn one() {}\n";
        let diag = |word: &str| {
            let at = src.find(word).expect("marker");
            ClippyDiagnostic {
                span: Some((at, at + word.len())),
                file: "src/lib.rs".to_string(),
                line: 1,
                lint: "doc_markdown".to_string(),
                suggestion: Some(FeedSuggestion {
                    parts: vec![(at, at + word.len(), format!("`{word}`"))],
                }),
            }
        };
        let feed = vec![diag("shader_perf"), diag("gen_corpus")];
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["doc_markdown"], false);
        assert_eq!(lane.doc_command_declined, 1);
        assert_eq!(lane.dropped, 0, "a decline is not staleness");
        assert_eq!(lane.edits.len(), 1);
        assert_eq!(lane.edits[0].edit.replacement, "`shader_perf`");
    }

    /// The arm-compiled-out posture: the decline path is ABSENT, so both
    /// diagnostics flow to edits and the counter stays zero — the
    /// documented gating, asserted loudly instead of failing as a count
    /// mismatch (issue 228 D-a).
    #[cfg(not(feature = "clippy_lints"))]
    #[test]
    fn oracle_edits_doc_markdown_arm_compiled_out_flows_through() {
        let src = "//! Regen the shader_perf corpus.\n//!   cargo run --bin gen_corpus\npub fn one() {}\n";
        let diag = |word: &str| {
            let at = src.find(word).expect("marker");
            ClippyDiagnostic {
                span: Some((at, at + word.len())),
                file: "src/lib.rs".to_string(),
                line: 1,
                lint: "doc_markdown".to_string(),
                suggestion: Some(FeedSuggestion {
                    parts: vec![(at, at + word.len(), format!("`{word}`"))],
                }),
            }
        };
        let feed = vec![diag("shader_perf"), diag("gen_corpus")];
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["doc_markdown"], false);
        assert_eq!(
            lane.doc_command_declined, 0,
            "the decline arm is compiled out at this posture"
        );
        assert_eq!(lane.dropped, 0, "a decline is not staleness");
        assert_eq!(lane.edits.len(), 2, "both diagnostics flow through");
    }

    #[test]
    fn oracle_edits_decline_range_loop_with_computed_bound() {
        // The 981 shape: `for i in 0..sph { gs[i] *= d }` over
        // `let gs = &mut buf[h * sph..]` — a tail slice whose len > sph.
        // Whether clippy proved sph == gs.len() by cross-binding analysis
        // is untrustable here; the rewrite multiplied every later head's
        // slab by this head's decay and was misread as a GPU kernel bug
        // for a forensic session. Declined, loudly counted, never applied.
        let src = "fn decay(buf: &mut [f32], h: usize, sph: usize) {\n    let gs = &mut buf[h * sph..];\n    for i in 0..sph {\n        gs[i] *= 0.5;\n    }\n}\n";
        let feed = range_loop_feed(src, "i in 0..sph", "g in gs.iter_mut()", "gs[i]", "*g");
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["needless_range_loop"], false);
        assert!(lane.edits.is_empty(), "981 shape must not be applied");
        assert_eq!(lane.range_declined, 1);
        assert_eq!(
            lane.dropped, 0,
            "a decline is a deliberate refusal, not staleness"
        );
    }

    #[test]
    fn oracle_edits_consume_range_loop_with_len_end() {
        // The syntactic proof: the bound IS the iterated collection's
        // `len()` — full-prefix iteration is identical by construction.
        let src = "fn sum(v: Vec<i32>) -> i32 {\n    let mut t = 0;\n    for i in 0..v.len() {\n        t += v[i];\n    }\n    t\n}\n";
        let feed = range_loop_feed(src, "i in 0..v.len()", "x in &v", "v[i]", "*x");
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["needless_range_loop"], false);
        assert_eq!(lane.range_declined, 0);
        assert_eq!(lane.edits.len(), 1, "len-proven rewrite must be consumed");
        let patched = splice_sorted(src, std::slice::from_ref(&lane.edits[0].edit));
        assert!(patched.contains("for x in &v"), "{patched}");
        syn::parse_file(&patched).expect("parses");
    }

    #[test]
    fn oracle_edits_decline_parent_len_and_inclusive_bounds() {
        // (a) the bound is a len() of the PARENT buffer — `grad_s.len() /
        // heads` is not the tail slice's len for any offset head;
        // (b) `0..=n` — even a len() end there iterates one EXTRA element
        // (n+1 vs len): inclusive limits carry no proof this lane accepts.
        let parent = "fn f(grad_s: &mut [f32], h: usize, heads: usize) {\n    let sph = grad_s.len() / heads;\n    let gs = &mut grad_s[h * sph..];\n    for i in 0..(grad_s.len() / heads) {\n        gs[i] *= 0.5;\n    }\n}\n";
        let feed = range_loop_feed(
            parent,
            "i in 0..(grad_s.len() / heads)",
            "g in gs.iter_mut()",
            "gs[i]",
            "*g",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", parent, &["needless_range_loop"], false);
        assert!(lane.edits.is_empty(), "parent-len bound must decline");
        assert_eq!(lane.range_declined, 1);

        let incl = "fn s(v: &[i32]) -> i32 {\n    let mut t = 0;\n    for i in 0..=v.len() {\n        t += v[i];\n    }\n    t\n}\n";
        let feed = range_loop_feed(incl, "i in 0..=v.len()", "x in v", "v[i]", "*x");
        let lane = oracle_edits(&feed, "src/lib.rs", incl, &["needless_range_loop"], false);
        assert!(lane.edits.is_empty(), "inclusive limit must decline");
        assert_eq!(lane.range_declined, 1);
    }

    #[test]
    fn oracle_edits_decline_len_bound_over_different_collection() {
        // The receiver-identity case: the bound IS a zero-arg `.len()` (the
        // end-shape check alone passes) but of the PARENT buffer, while the
        // body slots index `gs`, a tail slice — `gs.len() < buf.len()` and
        // the suggestion iterates gs. The 981 hazard wearing a len() bound;
        // the receiver identity is the proof the end-shape cannot supply.
        let src = "fn decay(buf: &mut [f32], base: usize, sph: usize) {\n    let gs = &mut buf[base..];\n    for i in 0..buf.len() {\n        gs[i] *= 0.5;\n    }\n}\n";
        let feed = range_loop_feed(
            src,
            "i in 0..buf.len()",
            "g in gs.iter_mut()",
            "gs[i]",
            "*g",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["needless_range_loop"], false);
        assert!(
            lane.edits.is_empty(),
            "len() of the parent over a tail-slice slot must decline"
        );
        assert_eq!(lane.range_declined, 1);
    }

    #[test]
    fn oracle_edits_range_guard_judges_the_innermost_loop() {
        // A suggestion inside a nested loop is judged by the INNER header:
        // the outer loop carries the len proof, the inner does not — the
        // guard must not be satisfied by the enclosing loop's proof.
        let src = "fn f(v: Vec<Vec<i32>>, n: usize) -> i32 {\n    let mut t = 0;\n    for r in 0..v.len() {\n        for i in 0..n {\n            t += v[r][i];\n        }\n    }\n    t\n}\n";
        let feed = range_loop_feed(
            src,
            "i in 0..n",
            "(r, row) in v.iter().enumerate()",
            "v[r][i]",
            "row[i]",
        );
        let lane = oracle_edits(&feed, "src/lib.rs", src, &["needless_range_loop"], false);
        assert!(lane.edits.is_empty(), "inner unproven bound must decline");
        assert_eq!(lane.range_declined, 1);
    }

    #[test]
    fn oracle_edits_drop_stale_offsets() {
        let src = probe_src();
        let mut feed = mapor_feed(&src);
        // Offsets far past EOF: the feed predates a truncation.
        if let Some(FeedSuggestion { parts }) = feed[0].suggestion.as_mut() {
            for (s, e, _) in parts.iter_mut() {
                *s += 10_000;
                *e += 10_000;
            }
        }
        let lane = oracle_edits(&feed, "src/lib.rs", &src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        assert_eq!(lane.dropped, 1);
    }

    #[test]
    fn oracle_edits_parse_gate_drops_the_whole_file_set() {
        let src = probe_src();
        let mut feed = mapor_feed(&src);
        // A replacement that yields an unparseable file.
        if let Some(FeedSuggestion { parts }) = feed[0].suggestion.as_mut() {
            parts[0].2 = "1is_some_and".to_string();
        }
        let lane = oracle_edits(&feed, "src/lib.rs", &src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits, [] as [crate::edit_emitter::RuleEdit; 0]);
        assert_eq!(lane.dropped, 1, "gate refusal counts the candidate");
    }

    #[test]
    fn oracle_edits_leftmost_wins_on_self_overlap() {
        let src = probe_src();
        let off = src.find("map_or").unwrap();
        let mut feed = mapor_feed(&src);
        // A second diagnostic whose suggestion overlaps the first's span.
        feed.push(ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 2,
            lint: "unnecessary_map_or".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off + 2, off + 20, "zzz".to_string())],
            }),
        });
        let lane = oracle_edits(&feed, "src/lib.rs", &src, &["unnecessary_map_or"], false);
        assert_eq!(lane.edits.len(), 1, "leftmost wins");
        assert_eq!(lane.edits[0].edit.start, off);
        assert_eq!(lane.dropped, 1);
    }

    // ── P23: the `useless_format` escape guard — clippy's own suggestion
    // is WRONG on escape-carrying literals (it reuses the escaped literal
    // verbatim in a `.to_string()` position, freezing the doubled braces
    // the macro would have processed). The oracle lane must refuse.

    #[test]
    fn oracle_edits_refuse_useless_format_brace_escapes() {
        // `format!("{{x}}")` produces "{x}" — the literal carries escapes.
        let src = "fn f() -> String {\n    format!(\"{{x}}\")\n}\n".to_string();
        let off = src.find("format!").expect("fixture has the site");
        let covered = "format!(\"{{x}}\")"; // 17 bytes, brace-carrying
        // clippy's own (wrong) suggestion: the escaped literal verbatim.
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 2,
            lint: "useless_format".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(
                    off,
                    off + covered.len(),
                    "\"{{x}}\".to_string()".to_string(),
                )],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", &src, &["useless_format"], false);
        assert!(lane.edits.is_empty(), "escape class must refuse");
        assert_eq!(lane.dropped, 1, "the refusal counts the candidate");
    }

    #[test]
    fn oracle_edits_consume_useless_format_brace_free() {
        // Control: brace-free literal — the suggestion is exact and the
        // lane consumes it (the guard must not over-refuse the clean shape).
        let src = "fn f() -> String {\n    format!(\"plain\")\n}\n".to_string();
        let off = src.find("format!").expect("fixture has the site");
        let covered = "format!(\"plain\")"; // 16 bytes, brace-free
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 2,
            lint: "useless_format".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(
                    off,
                    off + covered.len(),
                    "\"plain\".to_string()".to_string(),
                )],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", &src, &["useless_format"], false);
        assert_eq!(lane.dropped, 0);
        assert_eq!(lane.edits.len(), 1, "clean shape still consumes");
        let patched = splice_sorted(&src, std::slice::from_ref(&lane.edits[0].edit));
        assert!(
            patched.contains("\"plain\".to_string()"),
            "terminal form wrong: {patched}"
        );
        syn::parse_file(&patched).expect("parses");
    }

    #[test]
    fn zero_width_parts_merge_as_pure_insertions() {
        let src = probe_src();
        // Insert `#[inline] ` immediately before `fn f` — a zero-width
        // part at a syntactically valid point (the parse gate accepts).
        let off = src.find("fn f").unwrap();
        let feed = vec![ClippyDiagnostic {
            span: None,
            file: "src/lib.rs".to_string(),
            line: 1,
            lint: "needless_return".to_string(),
            suggestion: Some(FeedSuggestion {
                parts: vec![(off, off, "#[inline] ".to_string())],
            }),
        }];
        let lane = oracle_edits(&feed, "src/lib.rs", &src, &["needless_return"], false);
        assert_eq!(lane.edits.len(), 1);
        assert_eq!(lane.edits[0].edit.replacement, "#[inline] ");
        assert_eq!(lane.edits[0].edit.start, lane.edits[0].edit.end);
        let patched = splice_sorted(&src, std::slice::from_ref(&lane.edits[0].edit));
        assert!(patched.starts_with("#[inline] fn f"));
    }

    #[test]
    fn spans_overlap_zero_width_only_strictly_inside() {
        let mk = |s: usize, e: usize, r: &str| crate::edit_emitter::SourceEdit {
            start: s,
            end: e,
            replacement: r.to_string(),
        };
        let range = mk(10, 20, "x");
        let inside = mk(15, 15, "");
        let at_start = mk(10, 10, "");
        let at_end = mk(20, 20, "");
        assert!(spans_overlap(&range, &inside));
        assert!(!spans_overlap(&range, &at_start));
        assert!(!spans_overlap(&range, &at_end));
    }

    // ── Plan 165: the repo-posture gate primitives ────────────────────

    /// A `row` variant whose primary span carries byte offsets — the real
    /// cargo JSON shape (`byte_start`/`byte_end` are always present on
    /// file-bearing spans; the base `row` omits them to pin the defensive
    /// `span: None` decode).
    fn row_bytes(
        level: &str,
        code: &str,
        file: &str,
        line: u64,
        byte_start: u64,
        byte_end: u64,
    ) -> String {
        format!(
            r#"{{"reason": "compiler-message", "message": {{"level": "{level}", "code": {{"code": "{code}"}}, "spans": [{{"file_name": "{file}", "line_start": {line}, "byte_start": {byte_start}, "byte_end": {byte_end}, "is_primary": true}}]}}}}"#
        )
    }

    #[test]
    fn parse_retains_primary_span_bytes() {
        let stream = format!(
            "{}\n{}\n",
            row_bytes(
                "warning",
                "clippy::manual_range_contains",
                "src/a.rs",
                7,
                120,
                145
            ),
            row("warning", Some("clippy::doc_markdown"), "src/a.rs", 9, true)
        );
        let got = parse_clippy_feed(&stream);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].span, Some((120, 145)));
        // A span row without byte offsets (defensive — never real cargo
        // JSON) decodes None: not posture-matchable, never a guessed span.
        assert_eq!(got[1].span, None);
    }

    #[test]
    fn posture_spans_partitions_by_lint_and_file() {
        let feed = vec![
            ClippyDiagnostic {
                span: Some((10, 30)),
                file: "src/lib.rs".to_string(),
                line: 2,
                lint: "manual_range_contains".to_string(),
                suggestion: None,
            },
            ClippyDiagnostic {
                span: Some((40, 60)),
                file: "src/lib.rs".to_string(),
                line: 4,
                lint: "manual_range_contains".to_string(),
                suggestion: None,
            },
            ClippyDiagnostic {
                span: Some((70, 90)),
                file: "src/other.rs".to_string(),
                line: 6,
                lint: "manual_range_contains".to_string(),
                suggestion: None,
            },
            ClippyDiagnostic {
                span: None,
                file: "src/lib.rs".to_string(),
                line: 8,
                lint: "doc_markdown".to_string(),
                suggestion: None,
            },
        ];
        // Path matching is the paths_ref_match tail rule, not equality.
        let idx = posture_spans(&feed, "crate/src/lib.rs");
        assert_eq!(
            idx.get("manual_range_contains").map(Vec::as_slice),
            Some(&[(10usize, 30usize), (40, 60)][..])
        );
        // Span-less diagnostics and other files contribute nothing.
        assert!(!idx.contains_key("doc_markdown"));
        let other = posture_spans(&feed, "src/other.rs");
        assert_eq!(
            other.get("manual_range_contains").map(Vec::as_slice),
            Some(&[(70usize, 90usize)][..])
        );
    }

    #[test]
    fn posture_allows_requires_same_lint_overlap() {
        let mut idx = std::collections::BTreeMap::new();
        idx.insert(
            "manual_range_contains".to_string(),
            vec![(10usize, 30usize)],
        );
        // Same lint, overlapping (contained / containing / partial).
        assert!(posture_allows(&idx, "manual_range_contains", 12, 18));
        assert!(posture_allows(&idx, "manual_range_contains", 8, 40));
        assert!(posture_allows(&idx, "manual_range_contains", 25, 35));
        // Zero-width insertion strictly inside passes; at a boundary not.
        assert!(posture_allows(&idx, "manual_range_contains", 15, 15));
        assert!(!posture_allows(&idx, "manual_range_contains", 30, 30));
        // Same lint, disjoint span — the target's gate never flagged here.
        assert!(!posture_allows(&idx, "manual_range_contains", 31, 50));
        // Different lint over the same bytes — posture is per-lint.
        assert!(!posture_allows(&idx, "doc_markdown", 12, 18));
        // Lint absent from the index entirely.
        assert!(!posture_allows(&idx, "needless_return", 12, 18));
    }
}
