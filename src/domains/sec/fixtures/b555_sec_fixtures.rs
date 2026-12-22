//! Batch 555 sec fixture preflight — the P114 intake conversion, the
//! `dir-walk-strict-parse-propagates-foreign-file` rule (one rule,
//! `InputValidation`). Source: mozilla/sccache @ pin `97bd4af`
//! (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-18, both instances
//! re-derived in-source at the pin by the batch lane). ORIGINAL MODELS
//! ONLY — every LAW re-authored here as a neutral std-only model, never
//! upstream code.
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b555_sec_dbg b555_sec_fixtures.rs && /tmp/b555_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b555_sec_opt b555_sec_fixtures.rs && /tmp/b555_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's name starts f555):
//! - `f555_a1`  the walk trap — NO ownership gate, every entry
//!   `?`-propagates into a strict parser; one foreign marker file in
//!   the tree hard-fails the whole walk (the intake's demonstrated
//!   class: our own PR's CACHEDIR.TAG made the debug command exit-2);
//! - `f555_a2`  the walk fix — gate by ownership, warn per bad entry,
//!   keep going; the outcome is the union of parseable entries, the
//!   counts name exactly what was skipped/warned;
//! - `f555_b1`  the hot keyed-read trap — `?` inside the lookup; a
//!   corrupt entry poisons its key forever (the caller only
//!   special-cases its own process-error class);
//! - `f555_b2`  the hot keyed-read fix — a corrupt entry degrades to a
//!   typed MISS with a loud log naming the key ("a miss rather than a
//!   failed compilation; the miss path overwrites it");
//! - `f555_c1`  the anti-regime (fail-closed boundary) — when the parse
//!   IS the load-bearing decision (a policy gate that must prove every
//!   file was inspected), a silent skip is a fail-open hole; the strict
//!   failure is CORRECT there and the unreadable file is its own
//!   finding, never a warning;
//! - `f555_c2`  the regime boundary (documented contract) — parsers over
//!   caller-SUPPLIED lists may fail the call on an invalid element:
//!   membership is the caller's contract, not a walked tree.

#![allow(dead_code)]

use std::collections::HashMap;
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

fn owned_entry(name: &str) -> bool {
    name.ends_with(".entry")
}

// ═══ f555_a — the inspection walk ═══

/// BUGGY: no ownership gate, every failure propagates.
fn debug_walk_buggy(files: &[(&str, Vec<u8>)]) -> Result<Vec<u32>, ParseError> {
    let mut out = Vec::new();
    for (_name, bytes) in files {
        out.push(parse_entry(bytes)?);
    }
    Ok(out)
}

#[derive(Debug, PartialEq, Eq)]
struct WalkReport {
    parsed: Vec<u32>,
    skipped_foreign: usize,
    warned_unreadable: usize,
}

/// FIXED: gate by ownership, warn per bad entry, keep going.
fn debug_walk_fixed(files: &[(&str, Vec<u8>)]) -> WalkReport {
    let mut rep = WalkReport {
        parsed: Vec::new(),
        skipped_foreign: 0,
        warned_unreadable: 0,
    };
    for (name, bytes) in files {
        if !owned_entry(name) {
            rep.skipped_foreign += 1;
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

fn f555_a1_walk_trap() {
    let files = [
        ("a.entry", b"ENT1\x07".to_vec()),
        ("CACHEDIR.TAG", b"Signature: 8\n".to_vec()),
        ("b.entry", b"ENT1\x09".to_vec()),
    ];
    let r = debug_walk_buggy(&files);
    assert!(r.is_err(), "the defect: one foreign file aborts the walk");
    if let Err(e) = r {
        assert!(
            e.0.contains("not an entry"),
            "the killer is the strict parse, not the walk itself: {e}"
        );
    }
    println!("f555_a1 PASS: one foreign marker file hard-fails the whole walk");
}

fn f555_a2_walk_fix() {
    let files = [
        ("a.entry", b"ENT1\x07".to_vec()),
        ("CACHEDIR.TAG", b"Signature: 8\n".to_vec()),
        ("b.entry", b"ENT1\x09".to_vec()),
        ("c.entry", b"truncated-crash-remnant".to_vec()),
    ];
    let rep = debug_walk_fixed(&files);
    assert_eq!(rep.parsed, vec![7, 9], "the good entries still parse");
    assert_eq!(rep.skipped_foreign, 1, "the marker is skipped, not fatal");
    assert_eq!(rep.warned_unreadable, 1, "bad CONTENT is a counted warn");
    println!("f555_a2 PASS: ownership gate + counted warn; outcome = union of parseable entries");
}

// ═══ f555_b — the hot keyed read ═══

/// BUGGY: `?` inside the lookup path — a corrupt entry poisons its key.
fn lookup_buggy(store: &HashMap<String, Vec<u8>>, key: &str) -> Result<u32, ParseError> {
    let bytes = store
        .get(key)
        .ok_or_else(|| ParseError("key not present".to_string()))?;
    parse_entry(bytes)
}

/// FIXED: corrupt entry => typed MISS, loudly named. None == absent.
fn lookup_fixed(store: &HashMap<String, Vec<u8>>, key: &str) -> Option<u32> {
    let bytes = store.get(key)?;
    match parse_entry(bytes) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("debug: ignoring unreadable cache entry {key}: {e}");
            None
        }
    }
}

fn f555_b1_keyed_read_trap() {
    let mut store = HashMap::new();
    store.insert("k1".to_string(), b"garbage-from-a-crash".to_vec());
    let r = lookup_buggy(&store, "k1");
    assert!(r.is_err(), "the defect: a corrupt entry is a hard failure");
    println!("f555_b1 PASS: one corrupt entry poisons every colliding operation");
}

fn f555_b2_keyed_read_fix() {
    let mut store = HashMap::new();
    store.insert("k1".to_string(), b"garbage-from-a-crash".to_vec());
    store.insert("k2".to_string(), b"ENT1\x42".to_vec());
    assert_eq!(lookup_fixed(&store, "k1"), None, "corrupt => typed miss");
    assert_eq!(lookup_fixed(&store, "absent"), None, "absent == miss, same shape");
    assert_eq!(lookup_fixed(&store, "k2"), Some(0x42), "good entries unaffected");
    println!("f555_b2 PASS: corrupt entry = typed MISS with a named log; write path overwrites");
}

// ═══ f555_c — the boundaries ═══

/// The load-bearing gate: the parse IS the decision (prove every file
/// was inspected). A silent skip here is a FAIL-OPEN hole.
fn policy_gate(files: &[(&str, Vec<u8>)]) -> Result<(), ParseError> {
    for (name, bytes) in files {
        let _v = parse_entry(bytes).map_err(|e| {
            ParseError(format!("gate: unreadable file {name} must fail CLOSED: {e}"))
        })?;
    }
    Ok(())
}

fn f555_c1_fail_closed_boundary() {
    let files = [
        ("a.entry", b"ENT1\x07".to_vec()),
        ("CACHEDIR.TAG", b"Signature: 8\n".to_vec()),
    ];
    // The walk remedy (skip) is WRONG here; the strict failure is right.
    assert!(
        policy_gate(&files).is_err(),
        "anti-regime: a load-bearing gate must fail closed on an unreadable file"
    );
    // And the fail-closed posture is sound on an all-clean tree.
    let clean = [("a.entry", b"ENT1\x07".to_vec())];
    assert!(policy_gate(&clean).is_ok());
    println!("f555_c1 PASS: the rule does NOT apply when the parse is the decision (fail closed)");
}

fn f555_c2_caller_contract_boundary() {
    // Parser over a caller-SUPPLIED list: an invalid element failing the
    // call is the API's documented contract, NOT a walked-tree hazard.
    fn parse_batch(batch: &[Vec<u8>]) -> Result<Vec<u32>, ParseError> {
        batch.iter().map(|b| parse_entry(b)).collect()
    }
    let batch = vec![b"ENT1\x01".to_vec(), b"junk".to_vec()];
    assert!(
        parse_batch(&batch).is_err(),
        "caller-contract parse: the strict failure is intended, not this rule"
    );
    println!("f555_c2 PASS: caller-supplied lists stay outside the rule (documented contract)");
}

fn main() {
    f555_a1_walk_trap();
    f555_a2_walk_fix();
    f555_b1_keyed_read_trap();
    f555_b2_keyed_read_fix();
    f555_c1_fail_closed_boundary();
    f555_c2_caller_contract_boundary();
    println!("b555_sec: ALL 6 ARMS PASS");
}
