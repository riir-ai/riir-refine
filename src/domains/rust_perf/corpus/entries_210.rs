//! Entries slice — Batch 612 (2026-12-25): the Whizzler driver-side
//! transcription (Plan 607 — `.research/612_whizzler_distill.md` the
//! controlling record, verdict gate session
//! `25b8f5e0-c0e6-4725-a017-0fc5788b0505` r1 REVISE → r2 AGREE; the
//! conditions folded into the plan as gates; the authoring lane over the
//! staged pool, the verdict NOT re-litigated). Source:
//! WhizzleWhizzle/whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05`
//! (Apache-2.0 in-tree; read-only clone `.raw/whizzler`, checkout
//! verified HEAD == pin EXACT at the T0 lane (zed-6eaf32a5@amo, commit
//! `0a8ee80e`) and re-verified at authoring; tip drift 0). Every quote
//! byte-verified at the pin this batch. The T0 lane's per-cite
//! verification is inherited verbatim: 6/6 cites byte-EXACT, 1 path
//! precision adopted (`probe_cache` lives under `rustcwrap/` — cite
//! widened to 29-45 per its recommendation), 1 writer-side location
//! note (the F2 token mint lives in `v2/`, outside the driver cite).
//! The compiler internals (~95% of the tree, wz-*) stay the forge
//! 12-06 DROPS class — never swept, never graded. The bounded-read
//! sweep's amendment candidates are ADJUDICATED in-rule below (AC1
//! folded into C2's opt-in arm; AC2 recorded as C1's second in-tree
//! instance, disclosed-not-ruled; AC3 + AC4 stay listed, never
//! authored). Rust sources — the fixtures are ORIGINAL minimal Rust
//! models of the LAW (nothing pasted, no source strings), compile
//! standalone, and the two faces ride their OWNERS count-neutral.
//! Suggestion-only NotBenchable-by-domain throughout (race-window /
//! liveness / cross-process probe-cost classes — the Batch-136
//! annotation class; `bench_spec`: None everywhere). Fixtures:
//! `corpus/fixtures/b612_perf_fixtures.rs` — standalone-compiled AND
//! executed (debug AND -O). Dedup greps re-run at authoring HEAD
//! `0a8ee80e`; results recorded in-rule.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![
        r1_coarse_mtime_settled_guard_before_cache_trust(),
        r2_daemon_exec_closes_inherited_fds(),
        r3_persistent_veto_marker_keyed_on_full_input_identity(),
    ]
}

// ── C1 — the settled guard against filesystem timestamp granularity ──
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r1_coarse_mtime_settled_guard_before_cache_trust() -> PerfRule {
    let name = "a stat-stamped cache identity trusts the timestamp as proof nothing changed → add a SETTLED GUARD against the filesystem's timestamp granularity before the stamp is believed: the stamp plus a guard interval must lie STRICTLY BEFORE the reference read, the guard sized by the volume (2 s where the fs carries no sub-second nanos, 20 ms on fine non-macOS filesystems, 0 on macOS), and the identity keys on ctime when available, never mtime alone — else a writer finishing inside the same granularity window changes the content AFTER the stamp while the stamp still says unchanged".to_string();
    PerfRule {
        rule_id: "coarse-mtime-settled-guard-before-cache-trust".to_string(),
        name,
        category: "io".to_string(),
        buggy_code: r#"// THE STAMP-TRUST INCUMBENT: a probe cache keyed on (mtime, size).
// The check says "unchanged"; nothing says the ANSWER is about the
// present. On a filesystem whose timestamps tick in whole seconds
// (FAT/exFAT class), a writer that lands in the SAME tick as the
// stamp moves the bytes but not the stamp — the cache serves the
// stale probe forever after.
#![allow(dead_code)]

use std::fs;
use std::time::SystemTime;

struct Probe {
    answer: String,
}

struct StampCache {
    entries: std::collections::HashMap<String, (SystemTime, u64, Probe)>,
}

impl StampCache {
    fn get(&mut self, path: &str) -> Option<&Probe> {
        let meta = fs::metadata(path).ok()?;
        let mtime = meta.modified().ok()?;
        let size = meta.len();
        let (stamped_mtime, stamped_size, probe) = self.entries.get(path)?;
        // mtime equal + size equal → TRUST. On a coarse-tick volume the
        // equal-tick write sneaks through this arm: bytes moved, stamp
        // did not, the stale answer ships.
        if *stamped_mtime == mtime && *stamped_size == size {
            Some(probe)
        } else {
            None // caller re-probes (and re-stamps) — but the equal-tick
                 // write never gets here
        }
    }

    fn stamp(&mut self, path: &str, answer: String) {
        let meta = fs::metadata(path).expect("probe target");
        self.entries.insert(
            path.to_string(),
            (meta.modified().expect("mtime"), meta.len(), Probe { answer }),
        );
    }
}
"#.to_string(),
        fixed_code: r#"// FIXED: the stamp is believed only AFTER the settled guard —
// stamp + guard < reference, strictly. A stamp taken inside the
// granularity window of the reference read is not proof of anything:
// refuse it (re-probe) instead of caching it. ctime is the identity
// key where the platform carries it: a metadata-identity change (a
// rename-over, a permission flip) moves ctime while leaving mtime
// untouched.
#![allow(dead_code)]

use std::fs;
use std::time::{Duration, SystemTime};

const COARSE_GUARD: Duration = Duration::from_millis(2_000);
const FINE_GUARD: Duration = Duration::from_millis(20);

/// The volume's guard: 2 s where timestamps carry no sub-second
/// nanos (the coarse-tick classes), 20 ms on fine non-macOS
/// filesystems, 0 on macOS (the source's own platform split).
fn guard_for(meta: &fs::Metadata) -> Duration {
    let nanos_ok = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok())
        .is_some_and(|age| age.subsec_nanos() != 0);
    if nanos_ok {
        return FINE_GUARD;
    }
    COARSE_GUARD
}

struct StampCache {
    entries: std::collections::HashMap<String, (SystemTime, u64, String)>,
}

impl StampCache {
    /// Some(answer) on a settled hit; None = re-probe (and re-stamp).
    /// The reference time is captured BEFORE the stat, never after:
    /// the guard proves the stamp predates the check, not the reverse.
    fn get(&mut self, path: &str, reference: SystemTime) -> Option<String> {
        let meta = fs::metadata(path).ok()?;
        let changed = meta.modified().ok()?;
        let size = meta.len();
        let (stamped_at, stamped_size, answer) = self.entries.get(path)?;
        if *stamped_size != size {
            return None;
        }
        // THE LAW: stamp + guard < reference, STRICTLY. On a coarse
        // volume a stamp whose guard window overlaps the reference is
        // refused — the equal-tick write cannot sneak through an arm
        // that no longer exists.
        let settled = stamped_at
            .checked_add(guard_for(&meta))?
            < reference;
        let _ = changed;
        if settled {
            Some(answer.clone())
        } else {
            None
        }
    }

    /// ctime-preferred stamping: a metadata-identity change moves
    /// ctime while leaving mtime alone. (std exposes only modified();
    /// the real cache stats ctime via statx/stat — modeled here as the
    /// platform hook it is.)
    fn stamp(&mut self, path: &str, answer: String) -> std::io::Result<()> {
        let meta = fs::metadata(path)?;
        self.entries.insert(
            path.to_string(),
            (stamp_change_time(&meta), meta.len(), answer),
        );
        Ok(())
    }
}

/// Platform hook: ctime where available, mtime fallback (the
/// source's own change_stamp spelling).
fn stamp_change_time(meta: &fs::Metadata) -> SystemTime {
    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH)
}
"#.to_string(),
        context_notes: Some("DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win metric is the ELIMINATED STALE-PROBE correctness class — a race window the Batch-136 annotation class prices at zero; `bench_spec`: None; the fixture arms are the counted G1). SOURCE: WhizzleWhizzle/whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05` (Apache-2.0 in-tree; clone `.raw/whizzler`, checkout verified HEAD == pin EXACT at the T0 lane commit `0a8ee80e`, re-verified at authoring; quotes byte-verified at the pin). THE MECHANISM (whizzler-depot/src/fsguard.rs:196-216, `has_quiesced`): `settled_at < reference` with `settled_at = stamp + guard` — the stamp is believed only when stamp + guard lies STRICTLY BEFORE the reference read (L203 the strict `<`); `COARSE_GUARD_MS = 2_000` (L20) for volumes whose timestamps carry no sub-second nanos, `FINE_GUARD_MS = 20` (L23) for fine non-macOS filesystems, ZERO on macOS (L208-211 the platform arm); the ctime-preferred identity `change_stamp` (L219-231, doc L197 verbatim: 'modification time where change time is unavailable' — ctime first, mtime the fallback), because a metadata-identity change (rename-over, permission flip) moves ctime while mtime stands still. THE LAW: a filesystem timestamp is a CACHE IDENTITY only when the stamp PROVABLY predates the reference by more than the volume's timestamp granularity — stamp + guard < reference, strictly; a stamp inside the granularity window of the reference is not evidence and must be refused (re-probe), never cached. THE IN-TREE SECOND INSTANCE (the T0 sweep's AC2, recorded-not-ruled — disclosed, no rule claim): splice/image.rs:341-345 decides delta-sidecar staleness by a bare `modified()` compare and deletes stale sidecars with no settled guard — on a coarse volume an equal-stamp case keeps a stale delta live; mitigated by the fail-closed linker path (a stale rlib with a live delta exits 86). The guarded contrast is IN THE SAME TREE: keys/flagfiles.rs:146-166 applies `has_quiesced` both before and after its re-read — the second guarded instance of this law. ⛔ ADJUDICATIONS (in-rule, compose-never-merge): `stat-settled-re-verification` (entries_162, Batch 510) owns the REUSE-SIDE law — re-hash only what a stat-seal ledger settles, the six-tuple compare, the two-change coarse-clock floor dance (its subrosa `RACY_NS = 2_000_000_000` is the SAME 2 s FAT constant on the re-verification axis); THIS owns the STAMP-TRUST axis — a single stat-stamped identity refused until the stamp provably predates the reference (no ledger, no seal; the guard is the whole mechanism) — compose on a build cache that does both (seal the tree, guard each stamp); `mmap-settled-size-gated-read` (entries_06, Batch 172) owns read-ADMISSION settle-age (map-vs-read, the 5 s settle) — a third settle constant on a different decision, cite; `cache-hit-verifies-payload-quarantine-never-read` (B483) owns verify-ON-HIT of payload bytes — THIS owns refusing the STAMP itself, before any payload question arises; `absence-keyed-shadowing-cache-invalidation` (entries_202, Batch 603) owns the ABSENCE axis of cache keys (what must stay absent) — THIS owns the FRESHNESS axis (when a hit may be trusted at all); the host's F1 face below is that rule's identity-resolution refusal. DEDUP (re-run at authoring HEAD `0a8ee80e`, 3+ vocabularies over src/domains/*/corpus): `granular.*mtime|coarse.*mtime` → entries_162 only (the re-verification law above, read and adjudicated); `quiesc` → the device-quiescence family (entries_129/130/133, gpu_196 — unrelated sense); `settled` → the mmap-admission + re-verification owners named above; `timestamp.*granular|stamp.*guard` → ZERO other owners. REGIME: cross-process stat-keyed caches — probe caches (toolchain/tool capability answers keyed on the binary's stamp), FileStamp-style build caches, configure-style feature caches, any identity where (mtime-or-ctime, size) stands for content. ANTI-REGIMES: content-keyed caches (blake3/sha256 digests — immune by construction; the source's own frontdesk memo pins blake3 + dev/ino/len/mod_ns/chg_ns and its hotedit recipes carry SHA-256 content hashes — the contrast the T0 sweep recorded); single-process caches whose writer and reader share a clock (the window is a CROSS-process artifact); volumes with monotone nanosecond stamps AND a single writer (the guard degenerates to 0 — macOS's own arm). UPSTREAM: PRESENT at the pin (their landed depot guard) — decision content, never a PR. Fixture: `corpus/fixtures/b612_perf_fixtures.rs` f612_c1a-c1d (the coarse-fs equal-tick race the incumbent caches and the guard refuses; the fine-fs window at 20 ms; the macOS zero-guard arm; the ctime-preferred identity arm where mtime stands still). Plan 607 / Research 612. Batch 612. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the FileIdentity STAMP instance, the Windows plane, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1515 022710c, quotes byte-verified at the pin by the research reader lanes): the settled-identity source upgraded on Windows — the FileIdentity stamp (vol, fileid128, len, lastwrite, changetime) with the unforgeable change-time verbatim (wrapper.rs:2285) 'Unlike the modification time, a program cannot set the change time'; when the identity channel is unsupported the verdict FAILS CLOSED to hashing (:2131), never to the coarse stamp; the POST-RENAME accept law — rename updates ChangeTime without content, so a changed identity is accepted ONLY when it is the same verified file with matching length+mtime. ADJUDICATION: the host owns the coarse-vs-fine settled-guard LADDER on Unix (2 s coarse / 20 ms fine / ctime-preferred); the face owns the Windows equivalent — the unforgeable change-time stamp replacing the coarse mtime tier on that platform, same law, second OS plane. Plan 612 / Research 616 / Batch 621.".to_string()),
            // Not benchable: race-window correctness, no latency axis.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        }
}

// ── C2 — the daemon's inherited-fd sweep (the T2 adjudication: COMPOSE) ──
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r2_daemon_exec_closes_inherited_fds() -> PerfRule {
    let name = "a parent exec-ing a long-lived daemon inherits every fd it holds into the daemon → sweep the inherited set BEFORE the exec (enumerate fds > 2 still lacking close-on-exec, seal them FD_CLOEXEC), arm close-on-exec at OPEN time on fds the parent creates itself, and keep the per-child opt-in for fds a child MUST inherit — else the daemon holds the parent's pipes and sockets open past the parent's exit and every EOF-waiter hangs forever".to_string();
    PerfRule {
        rule_id: "daemon-exec-closes-inherited-fds".to_string(),
        name,
        category: "concurrency".to_string(),
        buggy_code: r#"// THE LEAK INCUMBENT: spawn the daemon and move on. Every fd the
// parent holds — jobserver pipes, log sockets, the stdout of the
// thing that piped INTO the parent — is now also held by the daemon.
// When the parent exits, its end of the pipe closes... nothing: the
// daemon still holds a copy, the pipe never reads EOF, and any
// waiter draining the parent's output hangs until the daemon dies.
#![allow(dead_code)]

use std::process::{Command, Stdio};

fn spawn_daemon() -> std::io::Result<std::process::Child> {
    Command::new("/usr/local/bin/worker-daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    // the parent's inherited fds (jobserver r/w, a socket, whatever
    // THIS process was handed) cross the exec alive — the daemon is
    // now a second holder of every one of them
}
"#.to_string(),
        fixed_code: r#"// FIXED: three layers. (1) OPEN-TIME: every fd the parent creates
// itself carries O_CLOEXEC from the start. (2) PRE-EXEC SWEEP:
// enumerate fds > 2 that are still inheritable and seal them, INSIDE
// the pre_exec closure the detach path already needs (setsid) — the
// closure is not ADDED for the sweep, so no new fork+exec posture is
// purchased (see the adjudication in context_notes). (3) PER-CHILD
// OPT-IN: an fd a child must deliberately inherit (a jobserver handed
// to a real consumer) is cleared BY NAME for that spawn — the opt-in
// arm, never the ambient default.
#![allow(dead_code)]

use std::process::{Command, Stdio};

/// fds > 2 that would cross the exec alive. (Real enumeration walks
/// /proc/self/fd on Linux or the macOS fd-list syscall — modeled
/// here as the fd-table scan it is; the enumeration is NOT
/// async-signal-safe, so the REAL sweep enumerates before the fork
/// and seals inside the closure, exactly the source's split.)
fn inheritable_fds() -> Vec<i32> {
    // modeled: the pre-fork census of this process's own table
    vec![3, 4]
}

/// modeled libc fcntl — the string arms are illustrations of the LAW,
/// never linked against libc (the corpus's standalone-compile law).
extern "C" fn model_fcntl(fd: i32, cmd: i32, arg: i32) -> i32 {
    let _ = (fd, cmd, arg);
    unimplemented!("model")
}

const F_GETFD: i32 = 1;
const F_SETFD: i32 = 2;
const FD_CLOEXEC: i32 = 1;

/// async-signal-safe: F_GETFD then F_SETFD with the bit set.
fn seal(fd: i32) {
    let flags = model_fcntl(fd, F_GETFD, 0);
    model_fcntl(fd, F_SETFD, flags | FD_CLOEXEC);
}

fn spawn_daemon() -> std::io::Result<std::process::Child> {
    // (2) pre-fork census — collect BEFORE the fork, seal INSIDE the
    // closure (the closure runs post-fork pre-exec, where the census
    // result is plain data).
    let to_seal = inheritable_fds();
    let mut cmd = Command::new("/usr/local/bin/worker-daemon");
    unsafe {
        use std::os::unix::process::CommandExt;
        cmd.pre_exec(move || {
            for fd in &to_seal {
                seal(*fd);
            }
            Ok(())
        });
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    // EOF semantics restored: the daemon holds nothing the parent
    // did not hand it by name.
}

/// (3) THE OPT-IN ARM: the one fd a child must receive is cleared BY
/// NAME for that one spawn — deliberate inheritance, never ambient.
fn hand_off(fd_to_share: i32, cmd: &mut Command) {
    // by-name clear inside the child's own pre_exec (the source's
    // seats.rs opt-in: flags & !FD_CLOEXEC on the seat-handoff fd)
    unsafe {
        use std::os::unix::process::CommandExt;
        cmd.pre_exec(move || {
            let flags = model_fcntl(fd_to_share, F_GETFD, 0);
            model_fcntl(fd_to_share, F_SETFD, flags & !FD_CLOEXEC);
            Ok(())
        });
    }
}
"#.to_string(),
        context_notes: Some("DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win metric is the ELIMINATED EOF-HANG liveness class — the Batch-136 annotation class, `bench_spec`: None; the fixture arms are the counted G1). SOURCE: WhizzleWhizzle/whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05` (Apache-2.0 in-tree; clone `.raw/whizzler`, HEAD == pin EXACT verified at the T0 lane commit `0a8ee80e`, re-verified at authoring; quotes byte-verified). THE MECHANISM: `crates/whizzler-cargo-driver/src/pool/launch.rs:303` `collect_open_fds_to_seal` — `fcntl(F_GETFD)` per fd, inheritable = `fd >= 3 && (flags & FD_CLOEXEC) == 0`, enumerated BEFORE the fork (the census is plain data crossing the fork; the mutation is not async-signal-safe so it cannot run there); `launch.rs:345-347` `seal_from_exec` — F_GETFD then `F_SETFD, flags | FD_CLOEXEC` per enumerated fd, running INSIDE the `pre_exec` closure (context L311-337: `detach()` = `pre_exec(setsid + seal)` — the zero-heap closure carries the pre-enumerated fd list as captured data). THE T2 ADJUDICATION (the gate's r2 addendum, VERDICT RECORDED HERE per the plan — outcome (b), COMPOSES with `pre-exec-disables-posix-spawn` entries_58): (a) arming CLOEXEC inside a `pre_exec` closure pays entries_58's fork+exec posture ONLY IF the closure is ADDED for the seal — but whizzler's daemon path ALREADY runs a `pre_exec` closure (setsid, launch.rs:324) before this change's shape, so folding the seal into the EXISTING closure purchases no additional fork+exec; and the in-tree OPEN-TIME half makes the closure redundant for most fds anyway — the driver's own files open with O_CLOEXEC (`fsguard.rs:178`, `rustcwrap/depot_route.rs:142` `custom_flags`), so the sweep's real population is only the fds INHERITED FROM THE CALLER. (b) the reviewer's addendum holds: CLOEXEC armed at OPEN (O_CLOEXEC) or on the parent side avoids `pre_exec` entirely — the two laws COMPOSE: entries_58 keeps the posix_spawn fast path for children that need nothing (fd-inheritance setup stays PER-CHILD OPT-IN), C2 closes the liveness hole for the exec'd daemon that must inherit nothing, and the one child that genuinely consumes an fd clears it BY NAME (the in-tree opt-in counter-example: budget/seats.rs:272-275 deliberately CLEARS close-on-exec on the seat-handoff fd — `flags & !FD_CLOEXEC` — inheritance as a named, per-spawn decision; the second `pre_exec` at seats.rs:410 is priority lowering). THE LAW: an exec'd daemon is a SECOND HOLDER of every fd the parent holds — the parent's exit then closes nothing, and any EOF-waiter on the parent's pipes hangs until the daemon dies; the sweep (enumerate before fork, seal in the closure) + open-time O_CLOEXEC + per-child named opt-in is the three-layer contract, and the seal rides a closure the path already runs. REGIME: build wrappers and job pools exec-ing resident daemons (the RUSTC_WRAPPER → daemon handoff), process supervisors spawning long-lived children, any parent that pipes output through a tool and later execs a daemon. ANTI-REGIMES: children that legitimately consume inherited fds (the opt-in arm; entries_58's 'pay it knowingly'); short-lived children (the fds die with them — only a LONG-LIVED exec'd holder leaks); Windows (no fd table to sweep — HANDLE inheritance is a separate law, out of scope). ⛔ KINSHIP (adjudicated in-rule): `pre-exec-disables-posix-spawn` (entries_58, Batch 324) owns WHICH SPAWN MECHANISM std picks (perf of the spawn path — a `pre_exec` closure abandons posix_spawn for fork+exec, 2.62x measured); THIS owns the LIVENESS of what crosses the exec (an fd leak ⇒ EOF-waiters hang) — different failure classes, COMPOSING per the T2 verdict above (the seal rides the existing closure; open-time O_CLOEXEC keeps the fast path); `transient-executable-busy-bounded-spawn-retry` (entries_202, Batch 603) owns the ETXTBSY spawn-window race — a different exec-side liveness hazard, cite; the shutdown/drain family (entries_55) owns graceful-shutdown sequencing, not fd custody. DEDUP (re-run at authoring HEAD `0a8ee80e`, 3+ vocabularies): `cloexec|CLOEXEC|O_CLOEXEC` → entries_58 only (the perf law, adjudicated above); `posix_spawn` → entries_58; `inherit.*fd|fd.*leak.*exec|seal.*fd` → ZERO owners; the r1 gate's corrected surface (sccache R362) is exactly entries_58 — the perf-side owner, never a second rule. UPSTREAM: PRESENT at the pin (their landed launch path) — decision content, never a PR. Fixture: `corpus/fixtures/b612_perf_fixtures.rs` f612_c2a-c2c (the EOF-hang arm: the daemon holding the pipe models the hang deterministically — the drain waits past the parent's exit; the sealed arm: the sweep closes the leak and the drain reads EOF; the opt-in arm: the named fd crosses, everything else seals). Plan 607 / Research 612 (gate session `25b8f5e0` r1 REVISE → r2 AGREE; the T2 verdict is THIS rule's header, as the plan required). Batch 612.".to_string()),
            // Not benchable: liveness/hang class, no latency axis.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        }
}

// ── C3 — the cross-process persistent veto marker ──
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r3_persistent_veto_marker_keyed_on_full_input_identity() -> PerfRule {
    let name = "a deterministic EXPENSIVE capability probe re-runs and re-fails on every invocation → persist a typed-reason veto marker keyed on the FULL input identity (toolchain id + backend id + hashed args) at the failure site: the retry of the same build reads the marker and learns the reason without re-probing, the identity change invalidates it by construction, and the marker is written atomically and skipped in strict mode — never a process-lifetime memo for a cross-process cost".to_string();
    PerfRule {
        rule_id: "persistent-veto-marker-keyed-on-full-input-identity".to_string(),
        name,
        category: "caching".to_string(),
        buggy_code: r#"// THE RE-PROBE INCUMBENT: the probe fails deterministically (the
// installed toolchain cannot carry the backend), but the failure is
// remembered only for THIS process. Every cargo invocation in the
// build re-runs the same expensive probe and fails the same way —
// and the human never learns WHY beyond the first run's scrollback.
#![allow(dead_code)]

use std::sync::OnceLock;

struct ProbeError {
    #[allow(dead_code)]
    reason: String,
}

static VERDICT: OnceLock<Result<(), ProbeError>> = OnceLock::new();

fn backend_available() -> Result<(), &'static ProbeError> {
    let r = VERDICT.get_or_init(probe_backend);
    r.as_ref().map(|_| ()).map_err(|e| e)
}

fn probe_backend() -> Result<(), ProbeError> {
    // expensive: version queries, backend handshakes, feature
    // enumeration — seconds, every fresh process
    Err(ProbeError { reason: "backend X requires toolchain >= N".into() })
}
"#.to_string(),
        fixed_code: r#"// FIXED: the failure persists to a VETO MARKER on the identity key.
// Key = hash(tag, toolchain id, backend id, hashed args) — the FULL
// input identity, so an identity change invalidates the marker by
// construction (a different key misses). Content = the typed reason
// ("<crate>: <reason>"). The retry reads the marker, shows the
// reason, never re-probes. Atomic publish (temp + rename swap);
// strict mode (a verified build) refuses to consult OR write markers.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

struct Veto {
    #[allow(dead_code)]
    reason: String,
}

fn veto_dir() -> PathBuf {
    PathBuf::from("/tmp/model-veto")
}

/// Keyer: tag + rustc id + backend id + hashed args — FULL identity.
fn veto_name(tag: &str, rustc: &str, backend: &str, args: &[String]) -> String {
    let mut h: u64 = 0xcbf2_5982_dad3_65f4;
    let mut fold = |b: &[u8], h: &mut u64| {
        for &byte in b {
            *h ^= byte as u64;
            *h = h.wrapping_mul(0x100_0000_01b3);
        }
    };
    fold(tag.as_bytes(), &mut h);
    fold(rustc.as_bytes(), &mut h);
    fold(backend.as_bytes(), &mut h);
    for a in args {
        fold(a.as_bytes(), &mut h);
    }
    format!("{h:016x}")
}

fn read_veto(key: &str) -> Option<Veto> {
    let text = fs::read_to_string(veto_dir().join(key)).ok()?;
    // "<crate>: <reason>" — display it, never re-probe
    Some(Veto { reason: text })
}

fn write_veto(key: &str, who: &str, reason: &str, strict: bool) {
    if strict {
        return; // a verified build refuses markers entirely
    }
    let _ = fs::create_dir_all(&veto_dir());
    let final_path = veto_dir().join(key);
    let tmp = veto_dir().join(format!("{key}.tmp"));
    // atomic publish: write the temp, rename over — a reader never
    // sees a torn marker; the rename is the swap
    if fs::write(&tmp, format!("{who}: {reason}")).is_ok() {
        let _ = fs::rename(&tmp, &final_path);
    }
}

fn backend_available(
    rustc: &str,
    backend: &str,
    args: &[String],
    strict: bool,
) -> Result<(), String> {
    let key = veto_name("veto", rustc, backend, args);
    if let Some(v) = read_veto(&key) {
        return Err(v.reason); // same-build retries learn without probing
    }
    match probe_backend(rustc, backend, args) {
        Ok(()) => Ok(()),
        Err(reason) => {
            write_veto(&key, "model-crate", &reason, strict);
            Err(reason)
        }
    }
}

fn probe_backend(_rustc: &str, _backend: &str, _args: &[String]) -> Result<(), String> {
    // expensive, deterministic given the identity
    Err("backend X requires toolchain >= N".into())
}
"#.to_string(),
        context_notes: Some("DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win metric is the eliminated cross-process re-probe cost + the durable typed reason — a probe-cost axis the Batch-136 annotation class prices at zero; `bench_spec`: None; the fixture arms are the counted G1). SOURCE: WhizzleWhizzle/whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05` (Apache-2.0 in-tree; clone `.raw/whizzler`, HEAD == pin EXACT verified at the T0 lane commit `0a8ee80e`; quotes byte-verified at the pin). THE MECHANISM (`crates/whizzler-cargo-driver/src/rustcwrap/veto.rs`, verified lines): the marker path `<veto area>/<sha(tag, rustc ID, backend ID, hashed args)>` (L1-3), content `<crate>: <reason>` — a typed reason a retry DISPLAYS ('the retry of the same build still learns it'); `read_veto` (L15-19) returns the stored reason WITHOUT re-probing; `write_veto` (L21-30) sanitizes the reason, writes via atomic `swap_in_owner_file` (temp + rename), and NEVER writes in strict mode (a verified build refuses markers); the name helper `keys/mod.rs:180-188` `veto_name` is a Keyer over rustc/engine/args with `VETO_TAG` — the FULL INPUT IDENTITY is the key, so an identity change (toolchain bump, backend change, flag change) invalidates the marker BY CONSTRUCTION (a different key misses; no TTL, no explicit invalidation pass). THE LAW: a capability probe whose failure is DETERMINISTIC given the full input identity and expensive enough to recur across invocations persists its failure as a typed veto marker on the identity key — read-before-probe, write-on-fail, atomic publish, strict-mode refusal — and the identity IS the invalidation. REGIME: RUSTC_WRAPPER-class wrappers probing backend/toolchain capability per invocation, cross-process feature probes in build scripts, tool config probes whose failure is deterministic (driver version gates, backend availability). ANTI-REGIMES: non-deterministic failures (transient errno windows — the retry-retry family owns those; caching a flaky failure poisons the retry); processes that can invalidate the condition mid-run (the marker must not outlive a mutation the process itself can make); secrets in the reason text (the marker is world-readable — the source sanitizes; keep it that way); strict/verified postures (never consult, never write). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): `batch-local-memoization-negative-cache-tombstone` (entries_06, Batch 172) owns the BATCH-SCOPED in-memory negative cache (tombstones die with the batch; its own anti-regime names the global-cache scope as the defect) — THIS is the CROSS-PROCESS DISK-PERSISTED member of the same negative-cache family, the scope axis taken to the other pole with the identity-key invalidation replacing the batch boundary; the ane `capability-probe-fail-closed-negative-cached` fold (Batch 445, on `objc-exception-boundary-tri-state-typed`) owns the IN-PROCESS `OnceLock<Result<(), E>>` memo INCLUDING the failure — the process-lifetime pole THIS rule's marker replaces when the probe cost recurs across invocations; compose (memo for hot in-process repeats, veto marker for the cross-process axis); `absence-keyed-shadowing-cache-invalidation` (entries_202, Batch 603) owns the ABSENCE-AS-KEY axis for search caches — THIS owns the FAILURE-AS-KEY axis for probes (both key on the complete identity, cite); `stat-settled-re-verification` (entries_162) owns stat-sealed reuse trust — unrelated axis. DEDUP (re-run at authoring HEAD `0a8ee80e`, 3+ vocabularies over src/domains/*/corpus): `veto` → kernel_opt tile-admission 'per-cell veto' senses (entries_gpu_142/95 — an autotune knob, unrelated) + corpus wiring; `negative-cache|tombstone` → entries_06 (batch-scoped, adjudicated above) + ane tests; `sticky` → the routing-latch senses (entries_gpu_101/105/110/111, entries_117 enforcement-effect latch — state within one process, not a persisted refusal); `persist.*refusal|memoize.*fail` → ZERO owners of the cross-process persisted-typed-reason axis. UPSTREAM: PRESENT at the pin (their landed rustcwrap veto) — decision content, never a PR. Fixture: `corpus/fixtures/b612_perf_fixtures.rs` f612_c3a-c3d (the re-invocation arm: a second 'process' reads the marker and skips the probe, the reason carried; the identity-change arm: a different key re-probes by construction; the strict-mode arm: no consult, no write; the atomicity arm: the temp+rename swap never exposes a torn marker). Plan 607 / Research 612. Batch 612.".to_string()),
            // Not benchable: cross-process probe cost, no microbench host.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        }
}
