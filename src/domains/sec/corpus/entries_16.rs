//! Entries slice 16 — Batch 555, the post-mining-intake head solo: the
//! P114 conversion, `dir-walk-strict-parse-propagates-foreign-file`
//! (ONE suggest-only rule, `InputValidation` — the healer's-own-usage
//! intake class, surfaced 2026-11-03 by our OWN #2977 round-4 CI
//! failure, intake row P114 by zed-m3-mozilla-wetrun; converted
//! 2026-12-18 by zed-12a0a065@4090, the claim `f32b0cb81` the lease).
//!
//! THE LAW: a recursive directory walk or keyed store-read that feeds
//! EVERY entry into a strict format parser and PROPAGATES the
//! read/parse error (`?`/unwrap) turns any foreign file, crash-truncated
//! remnant, or foreign-VERSION entry in the walked tree into a hard
//! failure of the whole operation. Correct shape: (a) the WALK arm —
//! skip entries the parser does not own (name/marker-gated) and degrade
//! per-entry parse failures to a counted warn, the walk CONTINUES; the
//! operation's outcome is the union of parseable entries, never hostage
//! to one unparseable one; (b) the KEYED-READ arm — read+parse consumed
//! as a typed MISS with a loud log naming the key, never an
//! operation-failing Err (a corrupt entry is a miss; the write path
//! overwrites it on the next store). The blast radius of one bad datum
//! is ONE entry, never the operation.
//!
//! SOURCE: mozilla/sccache (Apache-2.0, LICENSE in tree) @ pin
//! `97bd4af` — BOTH instances re-verified in-source this session
//! (2026-12-18, fresh clone `.raw/p114-sccache`, HEAD == pin EXACT):
//! (1) `src/commands.rs` `Command::DebugPreprocessorCacheEntries` —
//! `WalkDir::new(entries_dir)` with `entry?` → `std::fs::read(path)?` →
//! `PreprocessorCacheEntry::read(&contents)?`: every foreign file in the
//! walked tree hard-fails the debug command (the intake's demonstrated
//! class: our own PR's `CACHEDIR.TAG` — first byte `'S'` — made it
//! exit-2; upstream's skip arm gates the marker by name);
//! (2) the OPEN, worse-severity instance at the pin:
//! `src/compiler/c.rs`'s `generate_hash_key` implementation reads the
//! preprocessor cache — `storage.get_preprocessor_cache_entry(..)` →
//! `read_to_end(&mut buf)?` → `PreprocessorCacheEntry::read(&buf)?` —
//! and the caller `src/compiler/compiler.rs` `get_cached_or_compile`
//! special-cases ONLY `ProcessError` in its `downcast` (compiler.rs:612
//! class): every OTHER error is a hard compile-request failure. One
//! corrupt/foreign-version cache entry poisons every compile whose key
//! collides until the user nukes the cache — the availability bug, the
//! hot path (silent, per-compile, user-visible as "sccache is broken").
//! REMEDY PROVENANCE: upstream main
//! `d4fbd237c7e182a7bb4e9030479217d0d990f744` (read 2026-12-18) carries
//! the exact shape this rule's fix arm transcribes —
//! `read_preprocessor_cache_entry()` returns `Option` with the verbatim
//! law "An entry that cannot be read, such as one truncated by a crash,
//! is a miss rather than a failed compilation: the miss path overwrites
//! it." + `debug!("Ignoring unreadable preprocessor cache entry {key}:
//! {e}")`, and the walk skips the `CACHEDIR_TAG_FILE_NAME` marker — the
//! source converged on THIS rule's law; the corpus row transcribes the
//! demonstrated-at-pin failure class that remedy closes. NOTHING
//! INVENTED — every shape re-derived in-source at the pin this session.
//!
//! All suggestion-only, NotBenchable-by-domain (an availability win —
//! the fixture-falsification proof path, no Pareto bench: the
//! dial9/Batch-136 annotation class). Detector none at landing — the
//! walk×strict-parse join needs cross-statement policy history (a `?`
//! inside a loop whose iteration variable feeds a strict parse), the
//! B412/B436 detector posture; the corpus row + fixtures are the
//! authoritative model. The WRITER half of the lesson ("introducing a
//! file into a walked tree — grep every walk") is NOT corpus material:
//! a cross-file JOIN (the `len_derived_binding_audit` class), already
//! mechanized as the outbound-pr G-PR1b harness
//! (`scripts/outbound_pr_ci_harness.sh`, landed `529d5023`).
//!
//! DEDUP VERDICT (the intake's, re-verified this landing): 41 sec rule
//! names grepped — arc-refcount, gateway-ctor, keyed-state-cap,
//! ptr-deref-null-check, slice-len-guard, zeroize, … — NONE owns the
//! walk×strict-parse axis; `path_join_escape` is traversal, a different
//! family; `length-prefix-validate-before-alloc` is alloc-size, a
//! different decision. KINSHIP (compose, never merge): B422
//! `probe-unknown-tri-state` (an unreadable input is its own typed
//! state, never silently folded — THAT owns probe-verdict collapse, THIS
//! owns parse-failure propagation into operation outcome); B483
//! `cache-hit-verifies-payload-quarantine-never-read` (the damaged-cache
//! sibling: quarantine-never-delete on the SHARED-cache integrity
//! posture — THIS is the tool's OWN cache availability axis, the remedy
//! is degrade-to-miss); B542 `config-bound-checked-at-intake-not-at-use`
//! (both are "one bad persisted datum must not detonate a later
//! operation" laws — THAT bounds VALUES at intake, THIS degrades PARSE
//! failures at read); B447 `unbounded-depth-walker-needs-stack-guard-
//! typed-defer` (walk hazards split: THAT owns DEPTH exhaustion, THIS
//! owns CONTENT-failure propagation; compose in-rule).
//!
//! Fixture: `fixtures/b555_sec_fixtures.rs` (standalone rustc debug AND
//! -C opt-level=3, executed before entry). Batch 555 / no plan number
//! (the solo-intake precedent, P114); queue head claim `f32b0cb81`.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)] // the corpus IS the data (the entries_15 posture)
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        // ══ dir-walk-strict-parse-propagates-foreign-file
        // (InputValidation; suggest-only; Batch 555 — the P114 intake
        // conversion) ══
        SecRule {
            rule_id: "dir-walk-strict-parse-propagates-foreign-file".to_string(),
            sec_concept: "a directory walk or keyed store-read that feeds EVERY entry into a \
strict format parser and PROPAGATES the read/parse error (`?`/unwrap) turns one foreign file, \
crash-truncated remnant, or foreign-VERSION entry into a hard failure of the whole operation. \
THE SOURCE (mozilla/sccache, Apache-2.0 @ pin `97bd4af`; both instances re-derived in-source \
2026-12-18): (1) commands.rs `DebugPreprocessorCacheEntries` — `entry?` + `fs::read(path)?` + \
`PreprocessorCacheEntry::read(&contents)?` inside the WalkDir loop: our own PR's CACHEDIR.TAG \
(first byte 'S') made the debug command exit-2 — one marker file the walk does not own killed \
it; (2) the OPEN hot-path instance — c.rs's `generate_hash_key` does \
`storage.get_preprocessor_cache_entry(..)` → `read_to_end(&mut buf)?` → \
`PreprocessorCacheEntry::read(&buf)?`, and the caller (compiler.rs `get_cached_or_compile`) \
special-cases ONLY `ProcessError` in its downcast, so the parse Err is a hard \
compile-request failure: one corrupt/foreign-version entry poisons every compile whose key \
collides until the cache is nuked. THE LAW: (a) walk arm — skip entries the parser does not \
own (name/marker-gated; CACHEDIR.TAG is the canonical foreign file) AND degrade per-entry \
failures to a counted warn; the walk continues — the outcome is the union of parseable \
entries; (b) keyed-read arm — read+parse consumed as a typed MISS with a loud log naming the \
key, never an operation-failing Err; a corrupt entry is a miss and the write path overwrites \
it. Upstream main `d4fbd237c7` (read 2026-12-18) carries exactly this remedy — \
`read_preprocessor_cache_entry()` returns Option with the verbatim law \"An entry that cannot \
be read, such as one truncated by a crash, is a miss rather than a failed compilation: the \
miss path overwrites it.\" — the source converged on this rule; the row transcribes the \
demonstrated class. REGIME: walks/reads over directories or stores whose membership the \
program does not fully control — tool caches, scratch dirs, user-writable state dirs, mounts \
shared with other tool versions, crash-truncated entries; BOTH the inspection walk and the \
hot keyed read (the hot path is worse: silent, per-operation, user-visible as \"the tool is \
broken, delete the cache\"). ANTI-REGIMES (fail-closed boundaries): when the parse IS the \
load-bearing decision — a verifier that must prove every file was inspected, a policy gate, \
a security scanner — a silent skip is a fail-open hole; there the strict failure is correct \
(the B483 trust-walk fail-closed posture, the B422 fail-loud census law) and the skipped \
file is its own finding, never a warning. Parsers over caller-SUPPLIED lists are the API's \
documented contract (an invalid element failing the call is intended), not this rule. The \
depth-exhaustion walk hazard is B447 `unbounded-depth-walker-needs-stack-guard-typed-defer` \
— THAT owns DEPTH, THIS owns CONTENT-failure propagation; compose. KINSHIP (compose never \
merge): B422 `probe-unknown-tri-state` (an unreadable input is its own typed state — THAT \
owns probe-verdict collapse, THIS owns propagation into operation outcome); B483 \
`cache-hit-verifies-payload-quarantine-never-read` (damaged-cache handling on the \
SHARED-cache integrity posture — THIS is the tool's OWN cache availability axis); B542 \
`config-bound-checked-at-intake-not-at-use` (one bad persisted datum must not detonate a \
later operation — THAT bounds VALUES at intake, THIS degrades PARSE failures at read). \
NotBenchable-by-domain: availability win, the fixture-falsification proof path. Detector \
none at landing (the loop-feeds-parse join needs policy history — the B412 posture)."
                .to_string(),
            buggy_code: r#"// BUGGY: the two shapes from the sccache class, re-authored as
// original std-only models (never upstream code). Shape A — the
// inspection walk: no ownership gate, every entry `?`-propagates into a
// strict parser; one foreign file hard-fails the whole walk. Shape B —
// the hot keyed read: `?` inside the lookup path; the caller upstream
// special-cases only its own ProcessError, so this Err kills the
// whole request.
#![allow(dead_code)]

use std::fmt;

#[derive(Debug)]
struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "parse error: {}", self.0)
    }
}

/// A strict parser: accepts ONLY the canonical `ENT1` framing.
fn parse_entry(bytes: &[u8]) -> Result<u32, ParseError> {
    if bytes.len() < 5 || &bytes[..4] != b"ENT1" {
        return Err(ParseError(format!("not an entry ({} bytes)", bytes.len())));
    }
    Ok(u32::from(bytes[4]))
}

/// Shape A: the debug walk over a directory's files. NO ownership
/// gate; every entry is parsed and every failure propagates — the
/// marker file another feature dropped into the tree (name, bytes
/// arbitrary) aborts the whole operation.
fn debug_walk(files: &[(&str, Vec<u8>)]) -> Result<Vec<u32>, ParseError> {
    let mut out = Vec::new();
    for (name, bytes) in files {
        out.push(parse_entry(bytes)?); // one foreign file => whole walk fails
    }
    Ok(out)
}

/// Shape B: the hot keyed cache read, `?` inside. The caller only
/// downcasts its own ProcessError; a parse Err here is a HARD failure
/// of the whole compile-class operation.
fn lookup_entry(store: &[(&str, Vec<u8>)], key: &str) -> Result<u32, ParseError> {
    let &(_, bytes) = store
        .iter()
        .find(|(k, _)| *k == key)
        .ok_or_else(|| ParseError("key not present".to_string()))?;
    parse_entry(bytes) // corrupt bytes => Err => the operation fails
}

#[test]
fn one_foreign_file_kills_the_walk() {
    let files = [
        ("a.entry", b"ENT1\x07".to_vec()),
        ("CACHEDIR.TAG", b"Signature: 8\n".to_vec()), // foreign marker
        ("b.entry", b"ENT1\x09".to_vec()),
    ];
    // The bug: the good entries are hostage to the foreign one.
    assert!(debug_walk(&files).is_err());
    // The hot path: one corrupt entry poisons its key forever.
    let store = [("k1", b"not-an-entry".to_vec())];
    assert!(lookup_entry(&store, "k1").is_err());
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: (a) the walk skips entries the parser does not own
// (name/marker gate) AND degrades per-entry parse failures to a
// counted warning — the operation's outcome is the union of parseable
// entries; (b) the hot keyed read degrades a corrupt entry to a typed
// MISS with a loud log naming the key — "a miss rather than a failed
// compilation; the miss path overwrites it" (the upstream remedy's own
// law). The blast radius of one bad datum is ONE entry, never the
// operation. NOT shown: the fail-closed boundary — when the parse IS
// the load-bearing decision (a policy gate proving every file was
// inspected), a silent skip is a fail-open hole and the strict failure
// is correct.
#![allow(dead_code)]

use std::fmt;

#[derive(Debug)]
struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "parse error: {}", self.0)
    }
}

fn parse_entry(bytes: &[u8]) -> Result<u32, ParseError> {
    if bytes.len() < 5 || &bytes[..4] != b"ENT1" {
        return Err(ParseError(format!("not an entry ({} bytes)", bytes.len())));
    }
    Ok(u32::from(bytes[4]))
}

/// The entry grammar this walker owns — the ownership gate.
fn owned_entry(name: &str) -> bool {
    name.ends_with(".entry")
}

#[derive(Debug, PartialEq, Eq)]
struct WalkReport {
    parsed: Vec<u32>,
    skipped_foreign: usize,
    warned_unreadable: usize,
}

/// Shape A, fixed: gate by ownership, warn per bad entry, keep going.
fn debug_walk(files: &[(&str, Vec<u8>)]) -> WalkReport {
    let mut rep = WalkReport {
        parsed: Vec::new(),
        skipped_foreign: 0,
        warned_unreadable: 0,
    };
    for (name, bytes) in files {
        if !owned_entry(name) {
            rep.skipped_foreign += 1; // the marker class: skipped, not fatal
            continue;
        }
        match parse_entry(bytes) {
            Ok(v) => rep.parsed.push(v),
            Err(e) => {
                eprintln!("warn: skipping unreadable entry {name}: {e}");
                rep.warned_unreadable += 1;
            }
        }
    }
    rep
}

/// Shape B, fixed: a corrupt entry is a typed MISS with a loud log —
/// the caller treats None exactly like an absent key and the next
/// store overwrites the bad bytes.
fn lookup_entry(store: &[(&str, Vec<u8>)], key: &str) -> Option<u32> {
    let &(_, bytes) = store.iter().find(|(k, _)| *k == key)?;
    match parse_entry(bytes) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("debug: ignoring unreadable cache entry {key}: {e}");
            None
        }
    }
}

#[test]
fn one_foreign_file_costs_one_entry() {
    let files = [
        ("a.entry", b"ENT1\x07".to_vec()),
        ("CACHEDIR.TAG", b"Signature: 8\n".to_vec()), // foreign marker
        ("b.entry", b"ENT1\x09".to_vec()),
        ("c.entry", b"truncated-crash-remnant".to_vec()), // bad CONTENT
    ];
    let rep = debug_walk(&files);
    assert_eq!(rep.parsed, vec![7, 9]);
    assert_eq!(rep.skipped_foreign, 1);
    assert_eq!(rep.warned_unreadable, 1);
    // The hot path: the corrupt entry degrades to a miss, named.
    let store = [("k1", b"not-an-entry".to_vec())];
    assert_eq!(lookup_entry(&store, "k1"), None);
    assert_eq!(lookup_entry(&store, "absent"), None);
}
"#
            .to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
