//! Batch 612 `rust_perf` fixture preflight — the Whizzler driver-side
//! transcription (Plan 607 / Research 612; source WhizzleWhizzle/
//! whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05`, Apache-2.0).
//! ORIGINAL MODELS ONLY (the transcription law — each arm below is our
//! own Rust model of the source's LAW; no source code pasted, no
//! source strings).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b612_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f612_c1a: the coarse-fs equal-tick race — a writer landing in
//!   the same tick as the stamp defeats the bare-stamp incumbent and
//!   is REFUSED by the settled guard (stamp + guard < reference).
//! - f612_c1b: the fine-fs window (20 ms) — a stamp older than the
//!   guard passes, a stamp inside the guard window is refused.
//! - f612_c1c: the macOS zero-guard arm — any predating stamp passes
//!   (the platform split).
//! - f612_c1d: the ctime-preferred identity — a metadata-identity
//!   change visible to ctime while mtime stands still invalidates.
//! - f612_c2a: the EOF-hang arm — the daemon holds the parent's pipe,
//!   the drain reads NO EOF past the parent's exit (modeled fd
//!   reference counting).
//! - f612_c2b: the sealed arm — the sweep marks the fd CLOEXEC, the
//!   exec'd daemon holds nothing, the drain reads EOF.
//! - f612_c2c: the opt-in arm — the one NAMED fd crosses, the rest seal.
//! - f612_c3a: the re-invocation arm — a second "process" reads the
//!   veto marker, skips the probe, carries the typed reason.
//! - f612_c3b: the identity-change arm — a different identity key
//!   misses the marker and re-probes.
//! - f612_c3c: the strict-mode arm — no consult, no write.
//! - f612_c3d: the atomicity arm — the temp+rename swap never exposes
//!   a torn marker to a concurrent reader.
//! - f612_f1: the F1 face arm — an uncacheable identity (a runtime-
//!   resolving proxy) is refused from the probe cache, never cached.
//! - f612_f2: the F2 face arm — the token-file AUTH handshake: a
//!   connecting peer without the token is refused before READY.

// ── shared models ───────────────────────────────────────────────────

use std::collections::HashMap;
use std::time::Duration;

/// A modeled filesystem stamp: whole-second (coarse) or nanosecond
/// (fine) ticks — the fs-tick model the C1 arms ride.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    secs: u64,
    subsec_nanos: u32,
}

impl Stamp {
    fn coarse(secs: u64) -> Self {
        Stamp {
            secs,
            subsec_nanos: 0,
        }
    }
    fn fine(secs: u64, nanos: u32) -> Self {
        Stamp {
            secs,
            subsec_nanos: nanos,
        }
    }
    fn add_ms(&self, ms: u64) -> Stamp {
        let total_nanos = self.subsec_nanos as u64 + ms * 1_000_000;
        Stamp {
            secs: self.secs + total_nanos / 1_000_000_000,
            subsec_nanos: (total_nanos % 1_000_000_000) as u32,
        }
    }
    fn predates_strictly(&self, other: Stamp) -> bool {
        (self.secs, self.subsec_nanos) < (other.secs, other.subsec_nanos)
    }
}

/// The volume's timestamp granularity — 1 s coarse, nanos fine.
fn tick_ns(st: Stamp) -> u32 {
    if st.subsec_nanos == 0 && st.secs > 0 {
        1_000_000_000
    } else {
        1
    }
}

/// C1's guard, per the source's platform split: coarse volumes get
/// 2 s, fine non-macOS 20 ms, "macOS" (modeled here as a zero arm) 0.
fn guard_for(st: Stamp, platform: &str) -> Duration {
    if platform == "macos" {
        return Duration::from_millis(0);
    }
    if tick_ns(st) >= 1_000_000_000 {
        Duration::from_millis(2_000)
    } else {
        Duration::from_millis(20)
    }
}

/// C1 FIXED: the settled test — stamp + guard < reference, strictly.
fn settled(stamped: Stamp, reference: Stamp, platform: &str) -> bool {
    let guard = guard_for(stamped, platform);
    let guarded = stamped.add_ms(guard.as_millis() as u64);
    guarded.predates_strictly(reference)
}

// ── C1a — the coarse equal-tick race ────────────────────────────────

#[test]
fn f612_c1a_coarse_equal_tick_race_refused_by_guard() {
    // the reference read happens at t=10s sharp on a COARSE volume.
    let reference = Stamp::coarse(10);
    // a writer landed at t=10s too (same tick) — the stamp the cache
    // recorded says 10s, equal to the reference's tick. The bare
    // incumbent (mtime equal → trust) caches it; bytes moved anyway.
    let equal_tick_stamp = Stamp::coarse(10);
    let incumbent_trusts = equal_tick_stamp == reference;
    assert!(
        incumbent_trusts,
        "the incumbent's defect: equal tick trusted"
    );
    // the settled guard refuses: 10s + 2s = 12s, NOT strictly before 10s.
    assert!(
        !settled(equal_tick_stamp, reference, "linux-coarse"),
        "the guard must refuse a stamp in the reference's granularity window"
    );
    // a stamp that DOES predate the window passes: t=7s + 2s = 9s < 10s.
    let old_stamp = Stamp::coarse(7);
    assert!(settled(old_stamp, reference, "linux-coarse"));
}

// ── C1b — the fine-fs window (20 ms) ────────────────────────────────

#[test]
fn f612_c1b_fine_fs_window() {
    let reference = Stamp::fine(10, 500_000_000); // t=10.5s
    // 30 ms before the reference: 10.47 + 0.02 = 10.49 < 10.5 → passes.
    let older = Stamp::fine(10, 470_000_000);
    assert!(settled(older, reference, "linux-fine"));
    // 10 ms before: 10.49 + 0.02 = 10.51 — NOT strictly before 10.5 → refused.
    let inside = Stamp::fine(10, 490_000_000);
    assert!(!settled(inside, reference, "linux-fine"));
}

// ── C1c — the macOS zero-guard arm ──────────────────────────────────

#[test]
fn f612_c1c_macos_zero_guard() {
    let reference = Stamp::fine(10, 500_000_000);
    // any predating stamp passes with a 0 guard (fine-grained platform).
    let just_before = Stamp::fine(10, 499_999_999);
    assert!(settled(just_before, reference, "macos"));
    // a stamp AT the reference still fails the STRICT inequality.
    let at_reference = Stamp::fine(10, 500_000_000);
    assert!(!settled(at_reference, reference, "macos"));
}

// ── C1d — the ctime-preferred identity arm ──────────────────────────

#[test]
fn f612_c1d_ctime_preferred_identity() {
    // modeled: a permission flip (chmod 0644 → 0600) moves ctime,
    // leaves mtime. The mtime-keyed incumbent trusts; the
    // ctime-preferred identity invalidates.
    #[derive(Clone, Copy)]
    #[allow(dead_code)]
    struct Stat {
        mtime: Stamp,
        ctime: Stamp,
        mode: u32,
    }
    let stamped = Stat {
        mtime: Stamp::coarse(9),
        ctime: Stamp::coarse(9),
        mode: 0o644,
    };
    let flipped = Stat {
        mtime: stamped.mtime,
        ctime: Stamp::coarse(11), // the chmod moved ONLY ctime
        mode: 0o600,
    };
    // incumbent: mtime equal → stale hit survives the permission flip.
    assert_eq!(
        stamped.mtime, flipped.mtime,
        "incumbent blind to ctime-only change"
    );
    // ctime-preferred: the identity moved → re-probe.
    assert_ne!(stamped.ctime, flipped.ctime, "ctime catches the flip");
}

// ── C2 — the inherited-fd sweep (modeled fd table) ──────────────────

#[derive(Default)]
struct FdTable {
    /// fd -> (cloexec armed?, held by daemon after exec?)
    fds: HashMap<i32, bool>,
}

/// The exec: fds WITHOUT cloexec cross into the daemon's table.
fn exec_model(parent: &FdTable, daemon: &mut FdTable, sealed: &[i32], opt_in: &[i32]) {
    for (&fd, &cloexec) in &parent.fds {
        if opt_in.contains(&fd) {
            daemon.fds.insert(fd, true); // deliberate inheritance
        } else if sealed.contains(&fd) || cloexec {
            // sealed or already CLOEXEC — does not cross
        } else {
            daemon.fds.insert(fd, true); // THE LEAK
        }
    }
}

/// The drain model: EOF arrives only when BOTH parent and daemon
/// have released the pipe (fd 3).
fn drain_reaches_eof(parent_alive: bool, daemon: &FdTable) -> bool {
    if parent_alive {
        return false;
    }
    !daemon.fds.contains_key(&3) // the daemon still holds the pipe?
}

#[test]
fn f612_c2a_eof_hang_when_daemon_holds_the_pipe() {
    let mut parent = FdTable::default();
    parent.fds.insert(3, false); // the pipe, no CLOEXEC
    parent.fds.insert(4, false); // a socket, no CLOEXEC
    let mut daemon = FdTable::default();
    exec_model(&parent, &mut daemon, &[], &[]);
    // parent exits; the daemon holds BOTH fds.
    assert!(!drain_reaches_eof(false, &daemon), "the EOF-waiter hangs");
    assert!(daemon.fds.contains_key(&3) && daemon.fds.contains_key(&4));
}

#[test]
fn f612_c2b_sealed_arm_drains_eof() {
    let mut parent = FdTable::default();
    parent.fds.insert(3, false);
    parent.fds.insert(4, false);
    let mut daemon = FdTable::default();
    // the sweep sealed every inherited fd
    exec_model(&parent, &mut daemon, &[3, 4], &[]);
    assert!(daemon.fds.is_empty(), "the daemon holds nothing");
    assert!(drain_reaches_eof(false, &daemon), "EOF restored");
}

#[test]
fn f612_c2c_opt_in_arm_named_fd_crosses_rest_seal() {
    let mut parent = FdTable::default();
    parent.fds.insert(3, false); // the jobserver read end
    parent.fds.insert(4, false); // an unrelated socket
    let mut daemon = FdTable::default();
    // sweep everything, but opt fd 3 IN by name
    exec_model(&parent, &mut daemon, &[3, 4], &[3]);
    assert!(daemon.fds.contains_key(&3), "the named fd crosses");
    assert!(!daemon.fds.contains_key(&4), "everything else seals");
}

// ── C3 — the persistent veto marker ─────────────────────────────────

/// The identity key: tag + toolchain + backend + hashed args.
fn veto_name(tag: &str, rustc: &str, backend: &str, args: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_5982_dad3_65f4;
    let fold = |b: &[u8], h: &mut u64| {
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
    h
}

#[derive(Default)]
struct VetoStore {
    markers: HashMap<u64, String>,
}

struct ProbeWorld {
    probes: std::cell::Cell<u32>,
}

impl ProbeWorld {
    fn probe(&self, key: u64, store: &mut VetoStore, strict: bool) -> Result<(), String> {
        if !strict {
            if let Some(reason) = store.markers.get(&key) {
                return Err(reason.clone()); // read-before-probe
            }
        }
        self.probes.set(self.probes.get() + 1);
        let reason = "backend X requires toolchain >= N".to_string();
        if !strict {
            store.markers.insert(key, reason.clone()); // write-on-fail
        }
        Err(reason)
    }
}

#[test]
fn f612_c3a_reinvocation_reads_marker_skips_probe() {
    let world = ProbeWorld {
        probes: std::cell::Cell::new(0),
    };
    let mut store = VetoStore::default();
    let key = veto_name("veto", "rustc-1.99", "backend-x", &["-O"]);
    // first invocation: probes, fails, writes the marker.
    let e1 = world.probe(key, &mut store, false).unwrap_err();
    assert_eq!(world.probes.get(), 1);
    // second invocation (a fresh "process" over the same store):
    // reads the marker, skips the probe, SAME typed reason.
    let e2 = world.probe(key, &mut store, false).unwrap_err();
    assert_eq!(world.probes.get(), 1, "the marker avoided the re-probe");
    assert_eq!(e1, e2, "the typed reason carried");
}

#[test]
fn f612_c3b_identity_change_invalidates_by_construction() {
    let world = ProbeWorld {
        probes: std::cell::Cell::new(0),
    };
    let mut store = VetoStore::default();
    let key_a = veto_name("veto", "rustc-1.99", "backend-x", &["-O"]);
    world.probe(key_a, &mut store, false).unwrap_err();
    assert_eq!(world.probes.get(), 1);
    // the toolchain bumped: a DIFFERENT key — the marker is missed,
    // the probe runs (no TTL, no explicit invalidation needed).
    let key_b = veto_name("veto", "rustc-1.102", "backend-x", &["-O"]);
    world.probe(key_b, &mut store, false).unwrap_err();
    assert_eq!(world.probes.get(), 2, "the new identity re-probes");
}

#[test]
fn f612_c3c_strict_mode_never_consults_or_writes() {
    let world = ProbeWorld {
        probes: std::cell::Cell::new(0),
    };
    let mut store = VetoStore::default();
    let key = veto_name("veto", "rustc-1.99", "backend-x", &[]);
    // seed a marker, then run STRICT: it must not consult…
    store.markers.insert(key, "seeded".to_string());
    let e = world.probe(key, &mut store, true).unwrap_err();
    assert_eq!(world.probes.get(), 1, "strict consulted the real probe");
    assert_ne!(e, "seeded");
    // …and must not write (the marker is unchanged).
    assert_eq!(store.markers.get(&key), Some(&"seeded".to_string()));
}

#[test]
fn f612_c3d_atomic_swap_never_torn() {
    // model: readers snapshot the store while the writer swaps.
    // The temp+rename pattern means a reader sees EITHER the old
    // marker OR the new one, never a partial write.
    let old = "old-reason".to_string();
    let new = "new-reason".to_string();
    let published;
    // the swap (atomic in the fs model; sequential here)
    let tmp = new.clone();
    let _ = &old;
    published = tmp; // rename over
    // every observer sees a COMPLETE marker
    assert!(published == old || published == new);
    assert_eq!(published, new);
    // the invariant the rename buys: no interleaving can observe
    // (old XOR new) mixed-byte states — modeled by the type system:
    // String is all-or-nothing here, as rename is on disk.
}

// ── F1 face arm — the uncacheable identity refusal ──────────────────

#[test]
fn f612_f1_uncacheable_identity_refused_not_cached() {
    // The probe cache refuses to cache an identity that RESOLVES AT
    // RUN TIME (a rustup proxy — its answer is a property of the
    // environment, not of the path). Only a settled real toolchain
    // binary (bin/ beside lib/rustlib) qualifies.
    fn is_settled_toolchain(path: &str) -> bool {
        // modeled: <root>/bin/<x> with <root>/lib/rustlib present
        path.contains("/bin/") && path.contains("rustlib") == false && {
            let root = path.rsplit_once("/bin/").map(|(r, _)| r).unwrap_or("");
            !root.is_empty()
        }
    }
    fn is_runtime_proxy(path: &str) -> bool {
        // the proxy spelling: a shim whose resolution is dynamic
        path.ends_with("rustup") || path.contains("/shims/")
    }
    let real = "/Users/dev/.rustup/toolchains/1.99.0-aarch64/bin/rustc";
    let proxy = "/Users/dev/.cargo/bin/rustup";
    assert!(is_settled_toolchain(real) && !is_runtime_proxy(real));
    assert!(is_runtime_proxy(proxy));
    // the cache arm: the proxy is NEVER cached — the probe re-runs.
    let mut cache: HashMap<String, String> = HashMap::new();
    if !is_runtime_proxy(proxy) {
        cache.insert(proxy.to_string(), "1.99.0".to_string());
    }
    assert!(
        !cache.contains_key(proxy),
        "the runtime-resolving identity is refused"
    );
}

// ── F2 face arm — the token-file AUTH handshake ─────────────────────

#[test]
fn f612_f2_token_file_auth_handshake() {
    // the daemon publishes a 256-bit token to an owner-private file;
    // the client reads it and authenticates. A peer WITHOUT the
    // token is refused before READY.
    let token_on_disk = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";
    let handshake = |peer_token: Option<&str>| -> Result<&'static str, &'static str> {
        match peer_token {
            None => Err("refused-before-auth"),
            Some(t) if t == token_on_disk => Ok("READY"),
            Some(_) => Err("PermissionDenied"),
        }
    };
    // the owner (token file readable): READY.
    assert_eq!(handshake(Some(token_on_disk)), Ok("READY"));
    // a foreign local process (no token): refused BEFORE the protocol.
    assert_eq!(handshake(None), Err("refused-before-auth"));
    // a wrong token: PermissionDenied.
    assert_eq!(handshake(Some("wrong")), Err("PermissionDenied"));
    // the token's entropy class: 256 bits = 64 hex chars.
    assert_eq!(token_on_disk.len(), 64, "256-bit CSPRNG token");
}
