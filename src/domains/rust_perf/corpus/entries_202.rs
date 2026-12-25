//! Entries slice — Batch 603 (2026-12-24): the `0xtlt/forge` `v0.2.3`
//! re-distill delta batch (Plan 598 / Research 603 — verdict YES B− corpus
//! DELTA THINNER, gate session `44dc18e4` r1 REVISE (pin = COMMIT not tag
//! object; clone at the pin; numbers from committed counters) → r2 AGREE
//! (conditions folded: R1 decision-content framing, R2 custody+refusals
//! falsifiers, R3 Rust-shaped regime + sound-fallback fold-to-face)). THE
//! `rust_perf` HALF: THREE rules:
//!
//! - `transient-executable-busy-bounded-spawn-retry` (concurrency) — a
//!   spawn of a freshly-written binary retries ONLY
//!   `io::ErrorKind::ExecutableFileBusy` (Linux ETXTBSY), bounded (10
//!   attempts, 1→2→4→5 ms doubling, ≤ 37 ms total, zero overhead on
//!   success), through ONE `child::{spawn, output, status}` seam.
//! - `windows-command-line-argfile-overflow` (io) — on Windows a command
//!   line whose conservative UTF-16 upper bound passes a measured cap
//!   (30 000 of the 32 767 the OS starts) moves the arguments into a
//!   private-temp `@argfile` that OUTLIVES the child, skipping the wrap
//!   when an argument is not a single line or starts with `@`.
//! - `absence-keyed-shadowing-cache-invalidation` (caching) — a cache
//!   keyed on the result of a PRIORITY-ORDERED SEARCH records, beside the
//!   present digests, every higher-priority candidate path that must STAY
//!   ABSENT (a later shadowing header changes the resolution); anything
//!   it cannot prove sound falls back to re-running the exact search.
//!
//! Source: `0xtlt/forge` v0.2.3 COMMIT pin
//! `1a743bd24ca2e8a974fd0e7007f985ef19d27873` (tag object `bf0fdc05` is
//! NOT a checkout target; MIT OR Apache-2.0, dual LICENSE in-tree;
//! read-only clone `.raw/forge`, checkout verified at the pin this
//! batch). Every quote byte-verified at the pin; every fix-shaped row is
//! PRESENT at the pin — decision content, never an outbound-PR lead. All
//! rules suggestion-only NotBenchable-by-platform/-by-model (a spawned
//! process's transient errno window, an OS command-line limit, and a
//! filesystem-search cache have no CPU validator host — the Batch-136
//! annotation class). Fixtures: `corpus/fixtures/b603_perf_fixtures.rs`
//! — ORIGINAL models only, standalone debug AND -O. Dedup greps re-run
//! at authoring HEAD `209ff2169`; results recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── concurrency: the transient ETXTBSY spawn window ──
        PerfRule {
            rule_id: "transient-executable-busy-bounded-spawn-retry".to_string(),
            name: "a spawn of a freshly written binary retries the one transient errno (ETXTBSY) with a bounded backoff, through one seam".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: spawn the freshly written shim directly. On Linux a
// concurrent fork in another thread can hold the new script's fd open
// for a few microseconds; this execve then fails with ETXTBSY
// (io::ErrorKind::ExecutableFileBusy) and the whole build aborts —
// intermittently, only under parallel load.
use std::process::Command;

fn run_shim(path: &str) -> std::io::Result<std::process::ExitStatus> {
    Command::new(path).status() // Err(ExecutableFileBusy) under load
}
"#.to_string(),
            fixed_code: r#"// FIXED: retry ONLY the transient kind, bounded, through the one
// seam every spawn site already goes through. 1 -> 2 -> 4 -> 5 ms
// doubling, 10 attempts, <= 37 ms worst case, zero overhead when the
// first spawn succeeds (the happy path is one match arm).
use std::io;
use std::process::{Child, Command, ExitStatus, Output};
use std::time::Duration;

const BUSY_MAX_ATTEMPTS: usize = 10;

fn retry_busy<T>(mut op: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut delay = Duration::from_millis(1);
    for _ in 1..BUSY_MAX_ATTEMPTS {
        match op() {
            Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(delay);
                delay = (delay * 2).min(Duration::from_millis(5));
            }
            other => return other,
        }
    }
    op()
}

fn spawn(cmd: &mut Command) -> io::Result<Child> {
    retry_busy(|| cmd.spawn())
}
fn output(cmd: &mut Command) -> io::Result<Output> {
    retry_busy(|| cmd.output())
}
fn status(cmd: &mut Command) -> io::Result<ExitStatus> {
    retry_busy(|| cmd.status())
}
"#.to_string(),
            context_notes: Some(r"Grade B− decision content, suggestion-only NotBenchable-by-platform — the win metric is the eliminated intermittent CI/build failure rate under parallel load (a transient errno window, not a CPU-time axis; source-reported), no validator host prices a race window (the Batch-136 annotation class, bench_spec None; the fixture arms are the counted G1). SOURCE: 0xtlt/forge v0.2.3 COMMIT pin 1a743bd24ca2e8a974fd0e7007f985ef19d27873 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — commit 431da293 #1465 'fix(forge-tool): retry transient ETXTBSY when spawning child processes', crates/forge-tool/src/child.rs: the const comment verbatim 'With 1, 2, 4, 5... ms sleeps, 10 attempts sleep at most 37 ms in total and add zero overhead on success.' (ETXTBSY_MAX_ATTEMPTS = 10); `retry_busy` over `child::{spawn, output, status}` — the match arm `Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy` retries, EVERYTHING ELSE returns through `other => return other` unchanged (the transient-kind gate is the whole rule); the delay `1 ms → *2 → min 5 ms` cap; the mechanism comment verbatim 'if another thread forks a child while a newly written script or shim is briefly open for writing, the child inherits that writable fd until `execve` closes `O_CLOEXEC` descriptors, causing a concurrent `execve` of the script to fail with `ETXTBSY`'; the three seams all route through it (Group::spawn's `let child = spawn(cmd)?` included), so no call site hand-rolls its own retry. THE LAW: the retry is (a) KIND-GATED to the one transient errno — an ENOENT, EACCES or permission failure is a real defect and must surface on the first attempt; (b) BOUNDED — a cap with capped backoff (≤ 37 ms) so a persistent condition fails fast with the ORIGINAL error, never a wedged build; (c) SEAMED — one wrapper per spawn verb, call sites never duplicate it. REGIME: build tools / test harnesses / supervisors that write a binary or script and immediately exec it while other forks run in parallel (CI runners, daemon supervisors restarting helpers, plugin loaders). ANTI-REGIMES: spawning long-lived stable binaries (the file is not freshly written — no window exists; the retry is dead code); interactive commands where a 37 ms stall is user-visible per attempt (surface the error, let the caller decide); filesystems/platforms without the ETXTBSY semantics (the kind never fires — the gate compiles to a passthrough, fine, but do not add sleep-retry on a BROAD error class instead). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): the retry family — entries_109/117/118/121/134 own QUEUE/COMMIT/PIN retry axes (bounded retry over operations that can transiently fail at a COORDINATION step: claims, pins, locks); the spawn/temp families (entries_56 exclusive-mkdir, entries_70 stable-temp) own RESOURCE CREATION — none owns the EXEC-VIEW transient errno of a just-written executable; this is the process-image half of the same bounded-retry discipline (kind-gated, bounded, seamed). DEDUP (re-run at authoring HEAD 209ff2169, 3+ vocabularies): grep `etxtbsy|ExecutableFileBusy` over src/domains → ZERO owners; grep `transient.*retry|retry.*spawn|busy.*retry` → ZERO owners of the exec-view axis (the coordination-retry family hits are claim/pin/lock wording); grep `O_CLOEXEC|fork.*fd|freshly written.*exec` → ZERO owners. UPSTREAM: PRESENT at the pin (their own landed machinery, commit 431da293 merged) — decision content, never a PR. Fixture: corpus/fixtures/b603_perf_fixtures.rs f603_r1 (busy-then-clear arm: the retry succeeds within the bound and a persistent-other-errno surfaces on attempt one; the bounded-exhaustion arm: a stuck-busy file fails with the original error after the cap, never an infinite loop; the tamper arm: retrying on a NON-busy kind is the defect the gate catches). Batch 603 / Plan 598 / Research 603.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: the Windows command-line overflow argfile ──
        PerfRule {
            rule_id: "windows-command-line-argfile-overflow".to_string(),
            name: "a Windows command line over the OS limit moves the arguments into an @argfile that outlives the child, skipping the wrap for non-line-safe args".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: pass every argument on the command line. Windows starts a
// process with at most 32 767 UTF-16 units; a long rustc/clang
// invocation (big crate, many -C flags) crosses it and CreateProcess
// answers `os error 206` (ERROR_FILENAME_EXCED_RANGE) — the build
// fails only when the inputs are big enough, and only on Windows.
use std::process::Command;

fn run_rustc(compiler: &str, args: &[String]) -> std::io::Result<()> {
    let mut cmd = Command::new(compiler);
    cmd.args(args); // os error 206 past ~32K UTF-16 units
    cmd.status().map(|_| ())
}
"#.to_string(),
            fixed_code: r#"// FIXED: measure the CONSERVATIVE upper bound (Rust std's
// CommandLineToArgvW quoting per argument) and past a cap that leaves
// wrapper headroom (30 000 of 32 767), write the args one-per-line to
// a private @argfile and pass ONLY that. The argfile must OUTLIVE the
// child (keep the directory handle beside the Command). Skip the wrap
// when an argument contains \n / \r (rustc's @file is line-based) or
// starts with @ (rustc does not recursively expand nested @files) —
// those invocations must fail loudly, never silently mis-parse.
use std::fs;
use std::process::Command;

/// The longest command line Windows starts is 32 767 UTF-16 units;
/// this leaves room for any wrapper overhead.
const WINDOWS_COMMAND_LINE: usize = 30_000;

fn argfile_safe(args: &[String]) -> bool {
    !args.is_empty()
        && args.iter().all(|a| !a.contains('\n') && !a.ends_with('\r') && !a.starts_with('@'))
}

fn run_rustc(compiler: &str, args: &[String]) -> std::io::Result<()> {
    let over = args.iter().map(|a| a.encode_utf16().count() + 1).sum::<usize>() > WINDOWS_COMMAND_LINE;
    let dir = if over && argfile_safe(args) {
        let dir = std::env::temp_dir().join(format!("rustc-args-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let mut text = String::new();
        for a in args {
            text.push_str(a);
            text.push('\n');
        }
        fs::write(dir.join("args"), text.as_bytes())?;
        Some(dir)
    } else {
        None
    };
    let mut cmd = Command::new(compiler);
    match &dir {
        Some(d) => {
            cmd.arg(format!("@{}", d.join("args").display()));
        }
        None => {
            cmd.args(args);
        }
    }
    let st = cmd.status()?;
    if let Some(d) = dir {
        let _ = fs::remove_dir_all(d); // AFTER the child is done
    }
    if st.success() {
        Ok(())
    } else {
        Err(std::io::Error::other("rustc failed"))
    }
}
"#.to_string(),
            context_notes: Some(r"Grade B− decision content, suggestion-only NotBenchable-by-platform — the win metric is the eliminated os-error-206 failure class on Windows (an OS command-line limit, not a CPU axis), no validator host prices a CreateProcess limit (bench_spec None; the fixture arms are the counted G1). SOURCE: 0xtlt/forge v0.2.3 COMMIT pin 1a743bd24ca2e8a974fd0e7007f985ef19d27873 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — commit 271ef92b #1382 'fix(forge-tool): pass rustc an argfile when its command line is too long for Windows' (supersedes #1380), crates/forge-tool/src/wrapper.rs: WINDOWS_COMMAND_LINE = 30_000 with the comment verbatim 'The longest command line Windows starts a process with is 32 767 UTF-16 units; this leaves room for any wrapper overhead.'; `windows_quoted_utf16_len` prices each arg AFTER Rust std's CommandLineToArgvW quoting (backslash/dquote runs counted), the sum across compiler+args is the conservative pre-check; `long_args_file` returns None when `args.is_empty() || len <= limit || args.iter().any(|a| a.contains('\n') || a.ends_with('\r') || a.starts_with('@'))` — the two typed refusals verbatim in the doc comment 'when an argument is not a single line, or when an argument starts with `@` (rustc does not expand nested `@file` references inside an argfile)'; CUSTODY verbatim 'The file must outlive the compiler.' — the signature returns `(Command, Option<PrivateDir>)` so the private-temp dir handle is held BESIDE the command and dropped only after the child completes; the file content is one arg per line, the child gets exactly `@<path>`. THE LAW: (a) a MEASURED cap, not a magic guess — price the quoting, leave wrapper headroom under the OS constant; (b) CUSTODY — the argfile's lifetime is the CHILD's lifetime, never the building block's (a tempdir dropped at scope exit deletes the file the child has not read yet); (c) the two refusals are LOUD — an unsafe argument set falls back to the plain command line and fails with os error 206 rather than being silently mis-parsed by the line-based reader. REGIME: Windows tooling that builds long compiler/linker command lines (build wrappers, codegen drivers, test runners with huge filter sets). ANTI-REGIMES: non-Windows targets (the cfg arm compiles out — forge itself wraps only `if cfg!(windows)`); short command lines (the conservative bound passes — zero overhead); argument sets that legitimately contain newlines or nested @files (the refusal arm — surface the limit, split the invocation, or use a different channel). ⛔ KINSHIP (adjudicated in-rule): entries_116 xattr-skipped-per-attribute (errno-table granularity — THIS is the E2BIG/206 family's own limit, recorded in entries_116's unrelated errno sense only); entries_56 exclusive-mkdir-temp-resource + entries_70 stable-temp (the private-temp DIRECTORY creation — compose: the argfile lives in exactly such a private dir, forge's own `private_tmp::PrivateDir` is that shape); B402 deny-list-completeness (profile CONSTRUCTION, different family); the corpus's os-error-206 hits are all riir-refine AGENTS.md §Formatting's own cargo-fmt documentation (the home-fire witness, not a corpus owner). FIRES AT HOME: riir-refine AGENTS.md Issue 1254 ('cargo fmt --all dies os error 206 — the 32K command-line limit') + seal-game-editor windows-build lane — the fleet's own Windows lanes are the named consumers. DEDUP (re-run at authoring HEAD 209ff2169, 3+ vocabularies): grep `argfile|arg file|os error 206|error 206|32 767|32767` over src/domains → ZERO owners; grep `command.line.*limit|utf16|CommandLineToArgvW` → ZERO owners; grep `private.*temp|PrivateDir` → entries_56/70 own the dir-creation shape (compose, never merge). UPSTREAM: PRESENT at the pin (their own landed machinery) — decision content, never a PR. Fixture: corpus/fixtures/b603_perf_fixtures.rs f603_r2 (over-cap arm: the wrap fires and the argfile carries every arg one-per-line; under-cap arm: plain command line, no file; the custody arm: the file still exists when the child reads it and is removed only after completion; the two refusal arms: a newline-containing arg and a leading-@ arg each skip the wrap — the recorded defect class is WRAPPING them, the gate catches the wrapper that does). Batch 603 / Plan 598 / Research 603.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the absence-keyed search cache ──
        PerfRule {
            rule_id: "absence-keyed-shadowing-cache-invalidation".to_string(),
            name: "a cache over a priority-ordered search records the higher-priority candidates that must stay ABSENT — absence is part of the key, the exact re-run is the sound fallback".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: key the cache on the files you FOUND. `dir/header.h` was
// resolved from `usr/include` this build, so the manifest records its
// digest. Next build, a `dir/header.h` appears in an EARLIER search
// dir — the include resolution now answers the new file, but the key
// (source + flags + found-file digests) is unchanged, so the stale
// object is served: the build compiles against a header nobody
// included. Unprovable cases have no fallback either.
#![allow(dead_code)]

#[derive(Clone)]
struct Entry {
    key: String,           // source + flags + found-file digests only
    object: Vec<u8>,
}

struct SearchCache {
    entries: Vec<Entry>,
}

impl SearchCache {
    fn lookup(&self, key: &str) -> Option<&Vec<u8>> {
        self.entries.iter().find(|e| e.key == key).map(|e| &e.object)
    }
    // a newly created higher-priority `dir/header.h` changes nothing here:
    // the key never mentions that dir, so the stale hit survives it
}
"#.to_string(),
            fixed_code: r#"// FIXED: record, beside every found file's digest, every
// higher-priority candidate path that must STAY ABSENT for the hit to
// remain sound. At lookup, re-verify: found digests unchanged, absent
// paths still absent (and no precompiled sibling appeared). Anything
// the manifest cannot prove sound — an unverifiable shape, a
// __has_include-style dynamic probe, a macro that embeds the date —
// falls back to re-running the EXACT search (the compiler pass).
#![allow(dead_code)]

#[derive(Clone)]
struct Entry {
    key: String,              // source + flags
    found: Vec<(String, u64)>, // resolved path -> digest
    absent: Vec<String>,      // higher-priority candidates that must stay absent
    object: Vec<u8>,
}

struct SearchCache {
    entries: Vec<Entry>,
}

fn digest_at(path: &str) -> Option<u64> {
    // stand-in for a content hash of the file at `path`
    Some(path.len() as u64)
}

fn path_is_absent(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_err()
}

impl SearchCache {
    /// Ok(object) on a verified hit; Err(()) = re-run the exact search.
    fn lookup(&self, key: &str) -> Result<&Vec<u8>, ()> {
        let e = self.entries.iter().find(|e| e.key == key).ok_or(())?;
        for (p, d) in &e.found {
            if digest_at(p) != Some(*d) {
                return Err(()); // a found file changed
            }
        }
        for p in &e.absent {
            if !path_is_absent(p) {
                return Err(()); // a shadowing candidate appeared — key invalid
            }
        }
        Ok(&e.object)
    }
}
"#.to_string(),
            context_notes: Some(r"Grade C+/B− decision content, suggestion-only NotBenchable-by-model — the win metric is the eliminated STALE-HIT correctness class plus the skipped re-run cost under warm repeat builds (a filesystem-search cache axis; source-reported), no validator host prices a cross-build cache key (bench_spec None; the fixture arms are the counted G1). SOURCE: 0xtlt/forge v0.2.3 COMMIT pin 1a743bd24ca2e8a974fd0e7007f985ef19d27873 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — commit 3ac0918a #1464 'perf(forge-tool): add sound direct mode and fix OUT_DIR misses in native object cache', crates/forge-tool/src/native_objects.rs: the module doc verbatim 'a direct manifest records every included file's BLAKE3 digest and symlink shape, plus every higher-priority candidate path that must stay absent so a newly created shadowing header or `__has_include` target invalidates the entry. Anything direct mode cannot prove sound falls back to `-E`.'; the manifest grammar carries `abs\t<esc>` rows beside the found-file rows (`absent: Vec<String>` at :1085, pushed at :1289, parsed at :1373); `path_is_absent` (:1468) = `symlink_metadata` NotFound/NotADirectory — symlink-aware absence, not a bare exists() negation; `has_precompiled_sibling` (:1471-1481) also refuses when a `.gch`/`.pch` sibling of an absent path EXISTS (the precompiled-header shadow class); `verify_direct_entry` (:1453-1466) walks `entry.absent` per hit and returns None (the `-E` fallback) on the first violated absence — the sound fallback IS the mechanism, the cache never guesses. THE LAW: a cache whose key derives from a PRIORITY-ORDERED SEARCH must key on the COMPLETE resolution precondition set — the present entries AND the absent higher-priority candidates (absence is part of the key) — and the exact re-run of the underlying search is the only sound fallback when any precondition is unverifiable; an unprovable dynamic shape (__has_include-style probes, date/time macros per forge's `-Wdate-time` bypass) is EXCLUDED from the cache, never approximately keyed. REGIME (Rust-shaped): PATH-based tool lookup caches (a newer binary installed earlier in PATH must invalidate), rerun-if probe caches (a new file matching a rerun-if-changed glob), cargo config layering (a new higher-precedence config file changes resolution), include/module resolution caches, feature-detection caches keyed on probe results. ANTI-REGIMES: content-addressed caches whose key IS the input bytes (no search, no absence axis); caches behind an explicit user bust command (the user owns invalidation); single-source directories with no priority order (nothing to shadow). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): entries_99 `cache-restore-adopt-or-drop-whole-entry` — THAT owns restore-side all-or-nothing adoption of an artifact SET at load; THIS owns the KEY-side soundness of what a hit may be answered from (absence preconditions) — different phases, cite. entries_83 `restore-via-cow-clone-not-copy` / B483 `cache-hit-verifies-payload-quarantine-never-read` — THAT family owns verify-ON-HIT of cached PAYLOAD bytes; THIS owns verify-ON-HIT of the SEARCH CONTEXT that made the key — compose: a sound entry needs both halves (bytes verified AND resolution context verified). entries_49/B438 `code-cache-survives-coarse-invalidation-by-content-revalidate` — THAT owns generation-retire + content-revalidate across COARSE invalidation events; THIS owns the FINE-GRAINED absence precondition inside one generation's key — the coarse/fine pair, cite. The sec-family `absent stays absent` rows (entries_03's preview semantics, audit_hit_fingerprint) are DISPLAY-ABSENCE semantics, unrelated. DEDUP (re-run at authoring HEAD 209ff2169, 3+ vocabularies): grep `absence.key|absent.*key|must stay absent|shadowing.*header` over src/domains → ZERO owners in rust_perf (the sec hits are preview semantics; entries_01's insert_if_absent is the HashMap idiom); grep `priority.*search|search.*priority|shadow` → ZERO owners; grep `-E` fallback / exact re-run → ZERO owners of the sound-fallback axis. UPSTREAM: PRESENT at the pin (their own landed machinery; the ccache-lineage provenance — direct mode + absent-file manifests — is forge's own recorded cite) — decision content, never a PR. FIXTURE: corpus/fixtures/b603_perf_fixtures.rs f603_r3 (the shadow arm: a higher-priority candidate appears and the verified hit REFUSES — Err fallback; the absent-still-absent arm: the hit survives; the precompiled-sibling arm: a .gch appearing beside an absent path also refuses; the found-file-changed arm: a digest mismatch refuses; the fallback arm: the exact re-run path is taken on any unverifiable shape). Batch 603 / Plan 598 / Research 603. FACE (Batch 612, Plan 607 / Research 612, count-neutral - the UNCACHEABLE-IDENTITY instance; WhizzleWhizzle/whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05` Apache-2.0, quotes byte-verified at the pin, T0 HEAD == pin EXACT): crates/whizzler-cargo-driver/src/rustcwrap/probe_cache.rs:29-45 `toolchain_binary` - rustup proxies and wrappers RESOLVE toolchains at run time (doc L29-30 verbatim: 'rustup proxies and wrappers choose toolchains at run time'), so their probe answers are properties of the environment, not of the path - they are NEVER cached; only a settled real toolchain binary (`<root>/bin/<x>` beside `<root>/lib/rustlib`) qualifies for the cache. THE FACE beside this rule's law: both rules key a cache on the COMPLETE identity - this rule keys on the resolution precondition set (absent higher-priority candidates), the face REFUSES identities that cannot be keyed at all (a runtime-resolving proxy has no stable key, so caching its answer would be unsound by construction); the refusal IS the identity-completeness test taken to its degenerate case. The settled-guard kin (coarse-mtime-settled-guard-before-cache-trust, entries_210, same batch) is the freshness axis of the same refusal family. Fixture: fixtures/b612_perf_fixtures.rs f612_f1 (the proxy refused from the cache, the settled binary cached). Batch 612 / Plan 607 / Research 612.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
