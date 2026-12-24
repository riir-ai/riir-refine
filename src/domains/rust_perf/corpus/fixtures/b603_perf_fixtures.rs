//! Batch 603 `rust_perf` fixture preflight — the forge v0.2.3 re-distill
//! delta (Plan 598 / Research 603). Source: `0xtlt/forge` v0.2.3 COMMIT
//! pin `1a743bd24ca2e8a974fd0e7007f985ef19d27873` (MIT OR Apache-2.0).
//! ORIGINAL MODELS ONLY (the transcription law — every arm below is our
//! own Rust model of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b603_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R1 busy-then-clear: a spawn retried on `ExecutableFileBusy`
//!   succeeds once the holder clears; a persistent OTHER errno
//!   surfaces on attempt one (the kind gate).
//! - R1 bounded-exhaustion: a stuck-busy file fails with the ORIGINAL
//!   error after the cap — bounded, never an infinite loop; the delay
//!   ladder is 1→2→4→5 ms doubling, capped.
//! - R1 tamper: retrying on a NON-busy kind (e.g. NotFound) is the
//!   defect class — the gate must retry only the transient kind.
//! - R2 over-cap: the measured UTF-16 bound crossing the cap wraps
//!   into an @argfile carrying every argument one-per-line; under-cap
//!   passes the plain command line.
//! - R2 custody: the argfile still exists when the child reads it and
//!   is removed only after completion (the handle outlives the child).
//! - R2 refusals: a newline-containing arg and a leading-@ arg each
//!   SKIP the wrap (the recorded defect class is wrapping them).
//! - R3 shadow: a higher-priority candidate appears under an absent
//!   path → the verified hit REFUSES (fallback to the exact re-run).
//! - R3 absent-still-absent: the hit survives when every absence
//!   precondition holds; a `.gch` sibling appearing also refuses.
//! - R3 found-changed: a digest mismatch on a found file refuses.

use std::collections::HashMap;

// ─────────────────────────────────────────────────────────────
// R1 — the kind-gated bounded spawn retry
// ─────────────────────────────────────────────────────────────

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Kind {
    Busy,
    NotFound,
    PermissionDenied,
}

#[derive(Debug)]
struct FakeErr {
    kind: Kind,
}

impl PartialEq for FakeErr {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

struct Clock {
    sleeps_ms: Vec<u64>,
}

fn retry_busy<T>(
    op: &mut dyn FnMut() -> Result<T, FakeErr>,
    clock: &mut Clock,
) -> Result<T, FakeErr> {
    let mut delay: u64 = 1;
    for _ in 1..10 {
        match op() {
            Err(e) if e.kind == Kind::Busy => {
                clock.sleep(delay);
                delay = (delay * 2).min(5);
            }
            other => return other,
        }
    }
    op()
}

impl Clock {
    fn sleep(&mut self, ms: u64) {
        self.sleeps_ms.push(ms);
    }
}

#[test]
fn f603_r1_busy_then_clear_and_other_errno_surfaces() {
    // busy on attempts 1..=3, clears on attempt 4 → success.
    let mut attempts = 0u32;
    let mut clock = Clock { sleeps_ms: vec![] };
    let mut op = || {
        attempts += 1;
        if attempts < 4 {
            Err(FakeErr { kind: Kind::Busy })
        } else {
            Ok(7u32)
        }
    };
    let out = retry_busy(&mut op, &mut clock);
    assert_eq!(out, Ok(7));
    assert_eq!(attempts, 4);
    // the ladder: 1, 2, 4 (doubling, cap 5 later)
    assert_eq!(clock.sleeps_ms, vec![1, 2, 4]);

    // a persistent OTHER errno surfaces on attempt ONE — never retried.
    let mut other_attempts = 0u32;
    let mut clock2 = Clock { sleeps_ms: vec![] };
    let mut op2 = || -> Result<u32, FakeErr> {
        other_attempts += 1;
        Err(FakeErr {
            kind: Kind::PermissionDenied,
        })
    };
    let out2 = retry_busy(&mut op2, &mut clock2);
    assert_eq!(out2.unwrap_err().kind, Kind::PermissionDenied);
    assert_eq!(
        other_attempts, 1,
        "non-busy kind must surface on attempt one"
    );
    assert!(clock2.sleeps_ms.is_empty(), "no sleeps for a real error");
}

#[test]
fn f603_r1_bounded_exhaustion_keeps_the_original_error() {
    // stuck busy: exactly the cap's worth of attempts, the ORIGINAL
    // error comes back, total sleep bounded (10 attempts, ≤ 37 ms).
    let mut attempts = 0u32;
    let mut clock = Clock { sleeps_ms: vec![] };
    let mut op = || {
        attempts += 1;
        Err::<u32, FakeErr>(FakeErr { kind: Kind::Busy })
    };
    let out = retry_busy(&mut op, &mut clock);
    assert_eq!(out.unwrap_err().kind, Kind::Busy);
    assert_eq!(attempts, 10, "the cap is the attempt count");
    let total: u64 = clock.sleeps_ms.iter().sum();
    assert!(
        total <= 37,
        "the bounded ladder stays under 37 ms, got {total}"
    );
    // ladder shape: 1,2,4 then capped at 5
    assert_eq!(&clock.sleeps_ms[..3], &[1, 2, 4]);
    assert!(clock.sleeps_ms[3..].iter().all(|d| *d == 5));
}

#[test]
#[should_panic(expected = "retrying NotFound is the defect")]
fn f603_r1_tamper_retrying_a_non_transient_kind_is_the_defect() {
    // TAMPER: the gate widened to retry NotFound — a real defect gets
    // retried 10 times and then surfaces anyway; the bound that makes
    // this "safe" is exactly what the rule refuses (kind-gated only).
    let mut attempts = 0u32;
    let mut clock = Clock { sleeps_ms: vec![] };
    let mut op = || {
        attempts += 1;
        Err::<u32, FakeErr>(FakeErr {
            kind: Kind::NotFound,
        })
    };
    let mut delay: u64 = 1;
    let mut out: Option<Result<u32, FakeErr>> = None;
    for _ in 1..10 {
        out = match op() {
            Err(e) if e.kind == Kind::NotFound || e.kind == Kind::Busy => {
                clock.sleep(delay);
                delay = (delay * 2).min(5);
                continue;
            }
            other => Some(other),
        };
    }
    let out = out.unwrap_or_else(|| op());
    assert_eq!(
        attempts, 10,
        "the tampered gate burned the full ladder on a real defect"
    );
    assert_eq!(out.unwrap_err().kind, Kind::NotFound);
    panic!("retrying NotFound is the defect — the kind gate must be busy-only");
}

// ─────────────────────────────────────────────────────────────
// R2 — the Windows command-line argfile wrap
// ─────────────────────────────────────────────────────────────

/// UTF-16 units an arg takes after std's CommandLineToArgvW-style
/// quoting (simplified conservative model: +2 for forced quotes).
fn quoted_len(arg: &str, force_quote: bool) -> usize {
    let base = arg.encode_utf16().count();
    if force_quote || arg.is_empty() || arg.bytes().any(|b| matches!(b, b' ' | b'\t' | b'"')) {
        base + 2
    } else {
        base
    }
}

fn cmdline_len(parts: &[&str]) -> usize {
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| quoted_len(p, i == 0) + usize::from(i > 0))
        .sum()
}

struct ArgFilePlan {
    wrap: bool,
    /// None = not wrapped (under cap, or a refusal class).
    lines: Option<Vec<String>>,
    /// The refusal reason when `wrap == false` but the line is over cap.
    refusal: Option<&'static str>,
}

fn plan_wrap(args: &[String], limit: usize) -> ArgFilePlan {
    let mut parts: Vec<&str> = vec!["rustc"];
    parts.extend(args.iter().map(String::as_str));
    if args.is_empty() {
        return ArgFilePlan {
            wrap: false,
            lines: None,
            refusal: None,
        };
    }
    let over = cmdline_len(&parts) > limit;
    if !over {
        return ArgFilePlan {
            wrap: false,
            lines: None,
            refusal: None,
        };
    }
    if let Some(bad) = args.iter().find_map(|a| {
        if a.contains('\n') || a.ends_with('\r') {
            Some("not a single line")
        } else if a.starts_with('@') {
            Some("nested @file")
        } else {
            None
        }
    }) {
        return ArgFilePlan {
            wrap: false,
            lines: None,
            refusal: Some(bad),
        };
    }
    ArgFilePlan {
        wrap: true,
        lines: Some(args.to_vec()),
        refusal: None,
    }
}

struct TempArgDir {
    path: std::path::PathBuf,
    /// False once the "child" has finished — the custody witness.
    live: bool,
}

impl TempArgDir {
    fn create() -> Self {
        let path = std::env::temp_dir().join(format!("b603-args-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create argdir");
        Self { path, live: true }
    }
    fn write_args(&self, args: &[String]) -> std::path::PathBuf {
        let f = self.path.join("args");
        std::fs::write(&f, args.join("\n") + "\n").expect("write args");
        f
    }
    fn finish(&mut self) {
        self.live = false;
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

impl Drop for TempArgDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn f603_r2_over_cap_wraps_under_cap_passes() {
    let limit = 30_000usize;
    // under cap: plain command line.
    let short = vec!["--edition=2021".to_string(), "lib.rs".to_string()];
    let plan = plan_wrap(&short, limit);
    assert!(!plan.wrap);
    assert!(plan.refusal.is_none());

    // over cap: every arg goes into the file, one per line.
    let big = vec![
        "--cfg".to_string(),
        format!("feature=\"{}\"", "x".repeat(40_000)),
    ];
    let plan2 = plan_wrap(&big, limit);
    assert!(plan2.wrap, "over-cap safe args must wrap");
    let lines = plan2.lines.as_ref().unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1], big[1], "the file carries every argument verbatim");
}

#[test]
fn f603_r2_custody_file_outlives_the_child() {
    let big = vec![
        "--cfg".to_string(),
        format!("feature=\"{}\"", "x".repeat(40_000)),
    ];
    let plan = plan_wrap(&big, 30_000);
    assert!(plan.wrap);
    let mut dir = TempArgDir::create();
    let file = dir.write_args(plan.lines.as_ref().unwrap());
    // "the child runs": the file MUST exist while it reads.
    assert!(file.exists(), "the argfile must outlive the child");
    let child_read = std::fs::read_to_string(&file).expect("child reads the file");
    assert_eq!(child_read.trim_end(), big.join("\n"));
    // only after completion is it removed.
    dir.finish();
    assert!(!dir.live);
    assert!(
        !file.exists(),
        "removed after the child is done, never before"
    );
}

#[test]
fn f603_r2_two_refusal_classes_skip_the_wrap() {
    let filler = "x".repeat(40_000);
    // refusal 1: an argument containing a newline (rustc's @file is line-based).
    let with_nl = vec![
        "--cfg".to_string(),
        format!("feature=\"{filler}\""),
        "weird\narg".to_string(),
    ];
    let p1 = plan_wrap(&with_nl, 30_000);
    assert!(!p1.wrap, "a newline arg must skip the wrap");
    assert_eq!(p1.refusal, Some("not a single line"));

    // refusal 2: an argument starting with @ (no recursive expansion).
    let with_at = vec![
        "--cfg".to_string(),
        format!("feature=\"{filler}\""),
        "@nested.rsp".to_string(),
    ];
    let p2 = plan_wrap(&with_at, 30_000);
    assert!(!p2.wrap, "a nested @ arg must skip the wrap");
    assert_eq!(p2.refusal, Some("nested @file"));
}

// ─────────────────────────────────────────────────────────────
// R3 — the absence-keyed search cache
// ─────────────────────────────────────────────────────────────

#[derive(Clone)]
struct Entry {
    key: String,
    found: Vec<(String, u64)>,
    absent: Vec<String>,
    object: u64,
}

struct World {
    /// path -> current digest; a missing path is absent.
    files: HashMap<String, Option<u64>>,
}

impl World {
    fn digest(&self, p: &str) -> Option<u64> {
        *self.files.get(p)?
    }
    fn is_absent(&self, p: &str) -> bool {
        matches!(self.files.get(p), None | Some(None))
    }
}

fn lookup<'a>(entries: &'a [Entry], key: &str, world: &World) -> Result<u64, &'static str> {
    let e = entries.iter().find(|e| e.key == key).ok_or("miss")?;
    for (p, d) in &e.found {
        if world.digest(p) != Some(*d) {
            return Err("found file changed — re-run the exact search");
        }
    }
    for p in &e.absent {
        if !world.is_absent(p) {
            return Err("a shadowing candidate appeared — key invalid");
        }
        // precompiled-sibling refusal: <path>.gch existing counts as present
        let gch = format!("{p}.gch");
        if !world.is_absent(&gch) {
            return Err("a precompiled sibling appeared — key invalid");
        }
    }
    Ok(e.object)
}

fn world_of(pairs: &[(&str, Option<u64>)]) -> World {
    World {
        files: pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

#[test]
fn f603_r3_shadowing_candidate_refuses_the_hit() {
    let entries = vec![Entry {
        key: "k".into(),
        found: vec![("usr/include/header.h".into(), 11)],
        absent: vec!["dir/header.h".into()], // higher-priority candidate
        object: 42,
    }];
    let w1 = world_of(&[("usr/include/header.h", Some(11)), ("dir/header.h", None)]);
    assert_eq!(lookup(&entries, "k", &w1), Ok(42), "absences hold — hit");

    // a shadowing header appears in the earlier search dir.
    let w2 = world_of(&[
        ("usr/include/header.h", Some(11)),
        ("dir/header.h", Some(99)),
    ]);
    assert!(
        lookup(&entries, "k", &w2).is_err(),
        "the shadow must refuse the stale hit"
    );

    // a precompiled sibling (.gch) beside the absent path also refuses.
    let w3 = world_of(&[
        ("usr/include/header.h", Some(11)),
        ("dir/header.h", None),
        ("dir/header.h.gch", Some(7)),
    ]);
    assert!(
        lookup(&entries, "k", &w3).is_err(),
        "a .gch sibling invalidates the absence"
    );
}

#[test]
fn f603_r3_found_changed_and_fallback() {
    let entries = vec![Entry {
        key: "k".into(),
        found: vec![("usr/include/header.h".into(), 11)],
        absent: vec![],
        object: 42,
    }];
    // the found file's digest moved.
    let w = world_of(&[("usr/include/header.h", Some(12))]);
    assert!(
        lookup(&entries, "k", &w).is_err(),
        "a changed found file refuses"
    );

    // absent key = the exact re-run (the fallback path), not a guess.
    let w2 = world_of(&[]);
    assert_eq!(lookup(&entries, "nope", &w2), Err("miss"));
}
