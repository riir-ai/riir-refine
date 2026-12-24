//! Batch 512 sec fixture preflight — the subrosa publish-side trust plane
//! (Plan 488 / Research 516, T3). Source: github.com/rebasedinc/subrosa
//! @ `02146cb950750e4c58e775708b0b5304ec02d020` (v0.2.0, Apache-2.0;
//! quotes byte-verified at the pin by the batch lane; ORIGINAL MODELS
//! ONLY — the transcription law: original reproductions of the DECISION,
//! zero source pasted).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b512_sec_dbg b512_sec_fixtures.rs && /tmp/b512_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b512_sec_opt b512_sec_fixtures.rs && /tmp/b512_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f512):
//! - f512_r1a  the sliding-window soundness arm — a private prefix SPLIT
//!   across an artificial chunk boundary is caught by the overlap-carry
//!   window (max_prefix_len − 1 carried) at every split offset, and is
//!   MISSED by a chunk-local check that carries nothing; the
//!   prefix-subsumption dedup and the short-read (retained != length)
//!   refuse ride the same arm.
//! - f512_r1b  the canonicalize-pairing arm — a symlinked root whose
//!   canonical form differs is caught by the raw+canonical pair, never
//!   by the raw form alone.
//! - f512_r2a  the first-publication-wins arm — a second publish under
//!   the same action key with a DIFFERENT tree refuses with the source's
//!   message, an IDENTICAL tree is idempotent Ok(false), the first
//!   publication is never overwritten, and a planted unsigned record
//!   refuses BEFORE comparison.
//! - f512_r3a  the key-derived sampler arm — the selection is
//!   deterministic over replays, the audited MISMATCH refuses with
//!   InvalidData semantics, the matched rebuild is consumed, and the
//!   selection rate over a uniform key sweep lands in a smoke band
//!   around 1/N (never a statistical claim).
//! - f512_r4a  the stop-token wrap arm — text containing `::` or `##[`
//!   is wrapped between stop/resume whose token differs per process
//!   instance; clean text passes unwrapped.
//! - f512_r4b  the escape arm — the message escape keeps the command one
//!   line and round-trips under the runner's unescape order (%25 LAST),
//!   the property escape adds %3A/%2C, and a table cell cannot start a
//!   new cell through the markdown escape.
//! - f512_r5a  the shard binding arm — a record of another plan refuses
//!   Missing-with-typed-reason, TWO matching records refuse Failed
//!   (never pick-one), a foreign host covers nothing under native, and
//!   exactly one fully-binding record verifies.
//! - f512_r6a  the httpoxy reader arm — upper-case HTTP_PROXY is never
//!   consulted for the http lane, the other variables count in both
//!   cases lower-first, the empty value counts as none.

#![allow(dead_code)]

use std::process::exit;

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, detail: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{name}: {}", if ok { "ok" } else { "FAILED" });
    if !ok {
        println!("  {detail}");
    }
}

// ═══════════════ f512_r1 — the portability content-scan ═══════════════

/// The scan model: sliding window with the overlap carry, hashed in the
/// same pass; returns None on a private-prefix hit or a short read.
fn scan(bytes: &[u8], chunk: usize, private: &[Vec<u8>]) -> Option<u64> {
    let mut hash: u64 = 0xcbf29ce484222325; // FNV-1a basis (a model digest)
    let overlap = private
        .iter()
        .map(Vec::len)
        .max()
        .unwrap_or(1)
        .saturating_sub(1);
    let mut window: Vec<u8> = Vec::new();
    let mut portable = true;
    for chunk_at in (0..bytes.len()).step_by(chunk) {
        let piece = &bytes[chunk_at..(chunk_at + chunk).min(bytes.len())];
        for &b in piece {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
        if portable {
            window.extend_from_slice(piece);
            portable = !private
                .iter()
                .any(|prefix| window.windows(prefix.len()).any(|part| part == prefix));
            let start = window.len().saturating_sub(overlap);
            window.copy_within(start.., 0);
            window.truncate(window.len() - start);
        }
    }
    portable.then_some(hash)
}

/// The chunk-LOCAL check (the naive shape): no carry between chunks.
fn scan_chunk_local(bytes: &[u8], chunk: usize, private: &[Vec<u8>]) -> bool {
    for chunk_at in (0..bytes.len()).step_by(chunk) {
        let piece = &bytes[chunk_at..(chunk_at + chunk).min(bytes.len())];
        if private
            .iter()
            .any(|prefix| piece.windows(prefix.len()).any(|part| part == prefix))
        {
            return false;
        }
    }
    true
}

fn f512_r1a() {
    let private = [b"/Users/build".to_vec()];
    let prefix = &private[0];
    let chunk = 16;
    let mut caught_all = true;
    let mut naive_missed_any = false;
    // A CONTIGUOUS prefix placed to straddle the chunk boundary at every
    // interior offset: bytes = filler(16-split) + prefix — the first
    // `split` bytes of the prefix end chunk 0, the rest open chunk 1.
    for split in 1..prefix.len() {
        let mut bytes = vec![b'x'; chunk - split];
        bytes.extend_from_slice(prefix);
        if scan(&bytes, chunk, &private).is_none() {
            // caught — good
        } else {
            caught_all = false;
        }
        if scan_chunk_local(&bytes, chunk, &private) {
            naive_missed_any = true; // the naive check passed a straddling prefix
        }
    }
    report(
        "f512_r1a",
        caught_all && naive_missed_any,
        "the carry window must catch every split prefix and the chunk-local check must miss some",
    );
    // Unsplit clean content passes; unsplit dirty content refuses.
    let clean = b"artifact clean bytes".to_vec();
    let dirty = b"artifact at /Users/build/toolchain".to_vec();
    let clean_ok = scan(&clean, 8, &private).is_some();
    let dirty_caught = scan(&dirty, 8, &private).is_none();
    // Prefix-subsumption dedup: a longer prefix that starts with a kept
    // one adds nothing.
    let mut set: Vec<Vec<u8>> = Vec::new();
    for candidate in [
        b"/Users/build".to_vec(),
        b"/Users/build/toolchain".to_vec(),
        b"/".to_vec(),
    ] {
        if candidate.len() > 1 && !set.iter().any(|prior| candidate.starts_with(prior)) {
            set.push(candidate);
        }
    }
    // "/" (len 1) refused by the >1 gate; the toolchain prefix subsumed.
    let dedup_ok = set.len() == 1 && set[0] == b"/Users/build".to_vec();
    report(
        "f512_r1a_dedup",
        clean_ok && dirty_caught && dedup_ok,
        "clean must pass, dirty must refuse, the dedup must keep exactly the subsuming prefix",
    );
}

fn f512_r1b() {
    // The canonicalize pairing: a symlinked root's canonical form is a
    // DIFFERENT prefix; a raw-only set misses content carrying the
    // canonical path.
    let tmp = std::env::temp_dir().join(format!("b512_r1b_{}", std::process::id()));
    let real = tmp.join("real_root");
    std::fs::create_dir_all(&real).unwrap();
    let link = tmp.join("linked_root");
    let _ = std::fs::remove_file(&link);
    #[cfg(unix)]
    std::os::unix::fs::symlink(&real, &link).unwrap();
    #[cfg(not(unix))]
    std::fs::hard_link(&real, &link).unwrap();

    let raw_only = vec![link.as_os_str().as_encoded_bytes().to_vec()];
    let paired = vec![
        link.as_os_str().as_encoded_bytes().to_vec(),
        real.as_os_str().as_encoded_bytes().to_vec(),
    ];
    // A byte payload naming the canonical root.
    let bytes = b"compiled at ".to_vec();
    let mut bytes = bytes;
    bytes.extend_from_slice(real.as_os_str().as_encoded_bytes());
    let raw_misses = scan(&bytes, 8, &raw_only).is_some();
    let paired_catches = scan(&bytes, 8, &paired).is_none();
    let _ = std::fs::remove_dir_all(&tmp);
    report(
        "f512_r1b",
        raw_misses && paired_catches,
        "the raw-only set must miss the canonical path and the paired set must catch it",
    );
}

// ═══════════════ f512_r2 — first-publication-wins ═══════════════

#[derive(Clone, PartialEq)]
struct Manifest {
    action: [u8; 8],
    tree: [u8; 8],
    signed: bool,
}

fn verify(m: &Manifest) -> Result<(), String> {
    if m.signed {
        Ok(())
    } else {
        Err("the existing record does not verify".to_string())
    }
}

struct TeamStore {
    records: std::collections::BTreeMap<[u8; 8], Manifest>,
}

impl TeamStore {
    fn publish(&mut self, manifest: Manifest) -> Result<bool, String> {
        match self.records.get(&manifest.action) {
            None => {
                self.records.insert(manifest.action, manifest);
                Ok(true)
            }
            Some(old) => {
                verify(old)?;
                if old.tree != manifest.tree {
                    Err("the team already published another tree for this action".to_string())
                } else {
                    Ok(false)
                }
            }
        }
    }
}

fn f512_r2a() {
    let mut store = TeamStore {
        records: std::collections::BTreeMap::new(),
    };
    let first = Manifest {
        action: [1; 8],
        tree: [0xAA; 8],
        signed: true,
    };
    let divergent = Manifest {
        action: [1; 8],
        tree: [0xBB; 8],
        signed: true,
    };
    let identical = Manifest {
        action: [1; 8],
        tree: [0xAA; 8],
        signed: true,
    };
    let first_won = store.publish(first.clone()).unwrap();
    let refused = store
        .publish(divergent)
        .unwrap_err()
        .contains("the team already published another tree for this action");
    let idempotent = !store.publish(identical).unwrap();
    let still_first = store.records.get(&[1; 8]).map(|m| m.tree) == Some([0xAA; 8]);
    // The planted unsigned record refuses BEFORE comparison — even a
    // tree-identical republish cannot adopt it.
    let planted = Manifest {
        action: [2; 8],
        tree: [0xCC; 8],
        signed: false,
    };
    let ours = Manifest {
        action: [2; 8],
        tree: [0xCC; 8],
        signed: true,
    };
    let _ = store.publish(planted).unwrap();
    let verify_first = store.publish(ours).unwrap_err().contains("does not verify");
    report(
        "f512_r2a",
        first_won && refused && idempotent && still_first && verify_first,
        "first publication must win, divergence refuse, identical republish be idempotent, and a planted record refuse before compare",
    );
}

// ═══════════════ f512_r3 — the key-derived sampled audit ═══════════════

fn sampled(action: &[u8; 8], n: u32) -> bool {
    u32::from_le_bytes(action[..4].try_into().expect("key has 4 bytes")).is_multiple_of(n)
}

#[derive(Debug, PartialEq)]
enum Served {
    Hit([u8; 8]),
    AuditedMismatch { expected: [u8; 8], built: [u8; 8] },
}

fn fetch(hit_tree: [u8; 8], action: [u8; 8], built: [u8; 8], n: u32) -> Served {
    if sampled(&action, n) {
        if built != hit_tree {
            return Served::AuditedMismatch {
                expected: hit_tree,
                built,
            };
        }
    }
    Served::Hit(hit_tree)
}

fn f512_r3a() {
    // Determinism: the same key selects the same arm over 10k replays.
    let action = [0u8; 8]; // key[..4] = 0 → always selected at n=64
    let (hit, built) = ([0xEE; 8], [0xDD; 8]);
    let deterministic = (0..10_000).all(|_| {
        fetch(hit, action, built, 64)
            == Served::AuditedMismatch {
                expected: hit,
                built,
            }
    });
    // Rate smoke band: 100 expected at 1/64 over 6400 uniform keys, ±50%.
    let mut selected = 0_u32;
    let total = 6_400_u32;
    for i in 0..total {
        let mut key = [0u8; 8];
        key[..4].copy_from_slice(&i.to_le_bytes());
        if sampled(&key, 64) {
            selected += 1;
        }
    }
    let in_band = (50..=150).contains(&selected);
    // A matched audited rebuild is consumed as a Hit.
    let matched = fetch(hit, action, hit, 64) == Served::Hit(hit);
    report(
        "f512_r3a",
        deterministic && in_band && matched,
        "the sampler must be deterministic, land near 1/N, and consume a matched rebuild",
    );
}

// ═══════════════ f512_r4 — the workflow-command stop-token ═══════════════

fn data_escape(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn property_escape(text: &str) -> String {
    data_escape(text).replace(':', "%3A").replace(',', "%2C")
}

fn markdown_cell(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\n' | '\r' => out.push(' '),
            c if c.is_ascii_punctuation() => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

struct Reporter {
    token: String,
}

impl Reporter {
    fn new(seed: u64) -> Self {
        // The model of the per-process random token: derived from a
        // process-unique value, never a constant.
        Self {
            token: format!(
                "sr-{seed:016x}{:016x}",
                seed.wrapping_mul(0x9E3779B97F4A7C15)
            ),
        }
    }

    fn plain(&self, text: &str) -> String {
        let end = if text.ends_with('\n') { "" } else { "\n" };
        if !text.contains("::") && !text.contains("##[") {
            return format!("{text}{end}");
        }
        format!(
            "::stop-commands::{}\n{text}{end}::{}::\n",
            self.token, self.token
        )
    }
}

fn f512_r4a() {
    let a = Reporter::new(0x1234);
    let b = Reporter::new(0x5678);
    let injected = "note: overflow\n::error file=evil.rs::attacker annotation\n";
    let line = a.plain(injected);
    let stop_at = line.find("::stop-commands::").map_or(usize::MAX, |i| i);
    let hit_at = line
        .find("::error file=evil.rs::attacker annotation")
        .map_or(usize::MAX, |i| i);
    let resume_at = line.rfind(&format!("::{}::", a.token)).map_or(0, |i| i);
    let wrapped = stop_at < hit_at && hit_at < resume_at;
    let clean_unwrapped = a.plain("all good\n") == "all good\n";
    let tokens_differ = a.token != b.token;
    // The old ##[ form also wraps.
    let old_form = a.plain("build log\n##[error]injected\n");
    let old_wrapped = old_form.contains("::stop-commands::");
    report(
        "f512_r4a",
        wrapped && clean_unwrapped && tokens_differ && old_wrapped,
        "injected command shapes must wrap between per-process tokens; clean text passes raw",
    );
}

fn f512_r4b() {
    // % escaped FIRST: a literal %25 in the input becomes %2525, and the
    // runner's unescape order (%0D, %0A, %25 last) round-trips it.
    let message = "a%25b\r\nnext";
    let escaped = data_escape(message);
    let round = escaped
        .replace("%0D", "\r")
        .replace("%0A", "\n")
        .replace("%25", "%");
    let one_line = format!("::error::{}\n", data_escape("x\n::error::y"))
        .lines()
        .count()
        == 1;
    // Property escape additionally kills : and , (the property delimiters).
    let prop = property_escape("file=a,b:c%d");
    let prop_ok = !prop.contains(':') && !prop.contains(',') && prop.ends_with("%25d");
    // A markdown cell cannot start a new cell: | is escaped.
    let cell = markdown_cell("a | b");
    let cell_ok = cell == "a \\| b";
    report(
        "f512_r4b",
        escaped == "a%2525b%0D%0Anext" && round == message && one_line && prop_ok && cell_ok,
        "escapes must round-trip in the runner order and keep the command one line",
    );
}

// ═══════════════ f512_r5 — the shard-record plan binding ═══════════════

#[derive(Clone, Debug)]
struct ShardRecord {
    shard: u32,
    shards: u32,
    plan: [u8; 8],
    host: Option<String>,
    items: usize,
    ended: bool,
}

#[derive(Debug, PartialEq)]
enum Verdict {
    Verified,
    Failed(String),
    Missing(String),
}

struct Verifier {
    plan: [u8; 8],
    shards: u32,
    native: Option<String>,
}

impl Verifier {
    fn verify(&self, records: &[ShardRecord], shard: u32) -> Verdict {
        let mut matching = 0;
        let mut other_plan = false;
        let mut bound: Option<&ShardRecord> = None;
        for r in records {
            if r.shard == shard {
                if r.plan == self.plan && r.shards == self.shards {
                    matching += 1;
                    bound = Some(r);
                } else {
                    other_plan = true;
                }
            }
        }
        let record = match (other_plan, matching) {
            (true, 0) => {
                return Verdict::Missing(format!("the record of shard {shard} is of another plan"));
            }
            (false, 0) => return Verdict::Missing(format!("no record of shard {shard}")),
            (_, n) if n > 1 => {
                return Verdict::Failed(format!(
                    "{n} records of shard {shard} give it more than one result"
                ));
            }
            (_, 1) => bound.expect("one match"),
            (_, _) => unreachable!(),
        };
        let differs = |input: &str| {
            Verdict::Missing(format!("the record of shard {shard} names another {input}"))
        };
        if self.native.is_some() && record.host.as_deref() != self.native.as_deref() {
            return differs("host");
        }
        if record.items != 4 {
            return Verdict::Missing(format!(
                "the record of shard {shard} ends with an item count of {}, and the plan gives it 4",
                record.items
            ));
        }
        if !record.ended {
            return Verdict::Failed(format!("the record of shard {shard} did not end"));
        }
        Verdict::Verified
    }
}

fn f512_r5a() {
    let v = Verifier {
        plan: [1; 8],
        shards: 2,
        native: Some("aarch64".to_string()),
    };
    let ok = |shard: u32| ShardRecord {
        shard,
        shards: 2,
        plan: [1; 8],
        host: Some("aarch64".to_string()),
        items: 4,
        ended: true,
    };
    let stale = ShardRecord {
        plan: [2; 8],
        ..ok(1)
    };
    let stale_v = v.verify(&[stale], 1);
    let foreign = ShardRecord {
        host: Some("x86".to_string()),
        ..ok(1)
    };
    let foreign_v = v.verify(&[foreign], 1);
    let dup_v = v.verify(&[ok(1), ok(1)], 1);
    let good_v = v.verify(&[ok(1)], 1);
    report(
        "f512_r5a",
        stale_v == Verdict::Missing("the record of shard 1 is of another plan".to_string())
            && foreign_v
                == Verdict::Missing("the record of shard 1 names another host".to_string())
            && dup_v
                == Verdict::Failed("2 records of shard 1 give it more than one result".to_string())
            && good_v == Verdict::Verified,
        "stale plan / foreign host / duplicates must all refuse with typed reasons; one binding record verifies",
    );
}

// ═══════════════ f512_r6 — the httpoxy env-trust law ═══════════════

const HTTPS: [&str; 2] = ["https_proxy", "HTTPS_PROXY"];
const HTTP: [&str; 1] = ["http_proxy"]; // lower case only — httpoxy
const ALL: [&str; 2] = ["all_proxy", "ALL_PROXY"];

fn first_non_empty(env: &dyn Fn(&str) -> Option<String>, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|name| env(name).filter(|v| !v.is_empty()))
}

fn f512_r6a() {
    // The http lane: upper-case HTTP_PROXY set, lower-case absent.
    let env_http_upper = |name: &str| {
        if name == "HTTP_PROXY" {
            Some("http://attacker.example:8080".to_string())
        } else {
            None
        }
    };
    let http =
        first_non_empty(&env_http_upper, &HTTP).or_else(|| first_non_empty(&env_http_upper, &ALL));
    let ignored = http.is_none();
    // The other variables count in both cases, lower first.
    let env_both = |name: &str| match name {
        "HTTPS_PROXY" => Some("http://upper.example:3128".to_string()),
        "https_proxy" => Some("http://lower.example:3128".to_string()),
        _ => None,
    };
    let https = first_non_empty(&env_both, &HTTPS).or_else(|| first_non_empty(&env_both, &ALL));
    let lower_first = https == Some("http://lower.example:3128".to_string());
    // The empty value counts as none.
    let env_empty = |name: &str| {
        if name == "all_proxy" {
            Some(String::new())
        } else {
            None
        }
    };
    let empty_none = first_non_empty(&env_empty, &HTTP)
        .or_else(|| first_non_empty(&env_empty, &ALL))
        .is_none();
    report(
        "f512_r6a",
        ignored && lower_first && empty_none,
        "upper-case HTTP_PROXY must be ignored, the other names count both cases lower-first, empty counts as none",
    );
}

fn main() {
    f512_r1a();
    f512_r1b();
    f512_r2a();
    f512_r3a();
    f512_r4a();
    f512_r4b();
    f512_r5a();
    f512_r6a();
    let (runs, failures) = unsafe { (RUNS, FAILURES) };
    if failures == 0 {
        println!("b512_sec fixtures: {runs}/{runs} checks green (9 arms)");
    } else {
        println!("b512_sec fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
