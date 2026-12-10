//! Batch 483 sec fixture preflight — the Ataraxy-Labs/flint build-driver
//! distill (Plan 451 / Research 485). Source: Ataraxy-Labs/flint @
//! `e68e3673b69486d32b3b265d0ca20d8edafbaf18` (MIT).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the MECHANISM, zero source pasted.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b483_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - f483_r2a  the compliant chain — every component owned by euid/root,
//!   nothing world- or group-writable, the symlink owned by euid: the
//!   walk passes and the RESOLVED path is what loads (never the asked
//!   path).
//! - f483_r2b  a world-writable, non-sticky component: refused
//!   fail-closed; the override const is NOT set, so the load site
//!   refuses.
//! - f483_r2c  a symlink owned by another user inside a sticky
//!   directory: refused (the sticky-symlink law — the sticky dir itself
//!   passes, the foreign-owned link does not).
//! - f483_r2d  the 40-link hop cap trips on a 41-hop chain, and an
//!   uninspectable component (its metadata read errors) fails closed.
//! - f483_r5a  verify-on-hit: a stored entry whose bytes' digest
//!   differs from the recorded digest counts as a MISS; the output dir
//!   never receives the damaged bytes (the control: a good hit
//!   restores; a missing entry is a miss, never an error).
//! - f483_r5b  quarantine-not-delete: the damaged entry is MOVED into
//!   the quarantine dir (present there, absent from the store), and
//!   the build read path never resolves into quarantine (the
//!   separation pinned — the bytes survive in quarantine, unreachable
//!   through the reader's only entry).
//! - f483_r5c  gc-by-age: quarantine entries older than the cutoff are
//!   drained, fresh ones kept (the real-mtime posture drains nothing
//!   fresh; the scripted-age posture pins the law deterministically —
//!   std cannot backdate an mtime).
//!
//! Modeling notes (disclosed): the R2 walk runs over a HERMETIC VFS —
//! std cannot chown a file to another user or fail an existing
//! component's metadata read on demand, so the foreign-owned symlink,
//! the hop cap and the uninspectable component are modeled as a path →
//! node map the walk reads; euid is a PARAMETER (std has no geteuid —
//! the source reads it via rustix/libc). The walk logic mirrors the
//! corpus fixed_code check-for-check. The R5 arms run on the real
//! filesystem under a pid-unique temp dir.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;

// ── R2 model: the hermetic VFS + the per-component trust walk ──────────
mod r2 {
    use std::collections::HashMap;

    /// The modeled effective uid. std has no geteuid; the source reads
    /// the real one via rustix/libc (`geteuid(3)`). The arms pick EUID
    /// (the tool's own user) or OTHER (a different local user).
    pub const EUID: u32 = 1000;
    pub const OTHER: u32 = 1001;
    pub const ROOT: u32 = 0;

    /// The explicit override, pinned as a const so the model stays
    /// self-contained: the source arms on the exact literal
    /// FLINT_ALLOW_UNTRUSTED_BACKEND (non-empty, not "0"). The bypass
    /// prints a warning and loads the UNCHECKED path — the operator's
    /// explicit act, never a silent fallback. It is NOT set in any arm.
    pub const ALLOW_UNTRUSTED_BACKEND: bool = false;

    #[derive(Clone)]
    pub struct Node {
        pub uid: u32,
        pub gid: u32,
        pub mode: u32, // the low 12 bits: permissions + setuid/sgid/sticky
        pub is_dir: bool,
        pub is_symlink: bool,
        pub target: Option<String>,
    }

    impl Node {
        pub fn dir(uid: u32, mode: u32) -> Node {
            Node { uid, gid: 0, mode, is_dir: true, is_symlink: false, target: None }
        }
        pub fn file(uid: u32, mode: u32) -> Node {
            Node { uid, gid: 0, mode, is_dir: false, is_symlink: false, target: None }
        }
        pub fn link(uid: u32, target: &str) -> Node {
            Node {
                uid,
                gid: 0,
                mode: 0o777,
                is_dir: false,
                is_symlink: true,
                target: Some(target.to_string()),
            }
        }
    }

    /// A path → node map standing in for the filesystem. The root
    /// ("" — the model's spelling of `/`) is seeded per arm; a MISSING
    /// key is an inspection error (the fail-closed arm).
    pub struct Vfs {
        pub nodes: HashMap<String, Node>,
        pub files: HashMap<String, String>,
    }

    impl Vfs {
        pub fn with_trusted_root() -> Vfs {
            let mut nodes = HashMap::new();
            nodes.insert(String::new(), Node::dir(ROOT, 0o755));
            Vfs { nodes, files: HashMap::new() }
        }
        pub fn inspect(&self, p: &str) -> Result<Node, String> {
            self.nodes
                .get(p)
                .cloned()
                .ok_or_else(|| format!("cannot inspect {p}: no such entry"))
        }
        pub fn put_node(&mut self, p: &str, n: Node) {
            self.nodes.insert(p.to_string(), n);
        }
        pub fn put_file(&mut self, p: &str, content: &str) {
            self.files.insert(p.to_string(), content.to_string());
        }
    }

    /// One non-link component's verdict: owned by euid or root, not
    /// world-writable unless sticky, not group-writable unless the
    /// group is trusted.
    fn check(
        p: &str,
        n: &Node,
        euid: u32,
        trusted_group: &dyn Fn(u32) -> bool,
    ) -> Result<(), String> {
        let sticky = n.is_dir && n.mode & 0o1000 != 0;
        let what = if n.is_dir { "the directory " } else { "" };
        if n.uid != euid && n.uid != ROOT {
            Err(format!("{what}{p} belongs to another user (uid {})", n.uid))
        } else if n.mode & 0o002 != 0 && !sticky {
            Err(format!("{what}{p} is writable by every user (mode {:o})", n.mode & 0o7777))
        } else if n.mode & 0o020 != 0 && !sticky && !trusted_group(n.gid) {
            Err(format!("{what}{p} is writable by a group other users can be in"))
        } else {
            Ok(())
        }
    }

    /// The per-component trust walk: every component of the path, and
    /// of every link target met on the way, inspected in turn; a
    /// symlink is trusted only when OWNED by euid/root; a hop cap
    /// bounds link chasing; anything uninspectable is untrusted
    /// (fail-closed). Returns the RESOLVED path — the caller loads
    /// this, never the path it asked about.
    pub fn resolve_trusted(
        vfs: &Vfs,
        path: &str,
        euid: u32,
        trusted_group: &dyn Fn(u32) -> bool,
    ) -> Result<String, String> {
        // The root itself is inspected first (fail-closed from `/` down);
        // the "/" sentinel below re-anchors absolute paths (and absolute
        // link targets) at the root, exactly like the source's Part::Root.
        vfs.inspect("")?;
        let comps: Vec<String> = path
            .split('/')
            .filter(|c| !c.is_empty())
            .map(|c| c.to_string())
            .collect();
        // What is left to walk, next component last — `pop()` takes the
        // FIRST component, so the "/" sentinel sits at the pop end: it
        // is consumed first and re-anchors the walk at the root.
        let mut front: Vec<String> = comps.into_iter().rev().collect();
        front.push(String::from("/"));
        let mut resolved = String::new();
        let mut links = 0usize;
        let mut last: Option<Node> = None;
        while let Some(name) = front.pop() {
            if name == "/" {
                // The root of the path (or of an absolute link target):
                // re-anchor at `/`, which was inspected above.
                vfs.inspect("")?;
                resolved = String::new();
                continue;
            }
            let next = format!("{resolved}/{name}");
            let node = vfs.inspect(&next)?;
            if node.is_symlink {
                // Even in a sticky directory, another user can create a
                // symlink pointing anywhere; only trust links owned by
                // this user or root.
                if node.uid != euid && node.uid != ROOT {
                    return Err(format!(
                        "symbolic link {next} belongs to another user (uid {})",
                        node.uid
                    ));
                }
                links += 1;
                if links > 40 {
                    return Err(format!("too many symbolic links in {path}"));
                }
                let target = node.target.clone().unwrap_or_default();
                let absolute = target.starts_with('/');
                let mut tcomps: Vec<String> = target
                    .split('/')
                    .filter(|c| !c.is_empty())
                    .map(|c| c.to_string())
                    .collect();
                tcomps.reverse();
                if absolute {
                    // An absolute target re-enters the walk at `/`.
                    tcomps.push(String::from("/"));
                }
                // A relative target joins onto the link's own directory,
                // which is what `resolved` still holds here.
                front.extend(tcomps);
                continue;
            }
            check(&next, &node, euid, trusted_group)?;
            if !node.is_dir && !front.is_empty() {
                return Err(format!("{next} is not a directory"));
            }
            resolved = next;
            last = Some(node);
        }
        match last {
            Some(n) if n.is_dir => Err(format!("{resolved} is not a regular file")),
            Some(_) => Ok(resolved),
            None => Err(format!("{path} resolved to nothing")),
        }
    }

    /// The load site: walk first, then load the RESOLVED path — never
    /// the asked path. The override bypasses the refusal ONLY with the
    /// warning; the refusal is the default.
    pub fn load_helper(vfs: &Vfs, asked: &str, euid: u32) -> Result<String, String> {
        match resolve_trusted(vfs, asked, euid, &|gid| gid == ROOT) {
            Ok(checked) => Ok(checked),
            Err(why) => {
                if ALLOW_UNTRUSTED_BACKEND {
                    eprintln!("warning: {why}; loading it because the override is set");
                    Ok(asked.to_string())
                } else {
                    Err(format!("{why}: not loading it (set the override to load it anyway)"))
                }
            }
        }
    }
}

// ── R5 model: the read-side integrity posture on the real fs ───────────
mod r5 {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    /// The digest the store keys blobs by (SHA-256 in the source; a toy
    /// FNV fold stands in — the LAW is verify-before-restore, not the
    /// hash).
    pub fn digest(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        })
    }

    pub struct Store {
        pub root: PathBuf,      // <store>/v1 — blobs/ and quarantine/ live here
        pub build_dir: PathBuf, // target/ — the ONLY destination a restore writes
    }

    pub enum Restore {
        /// The hit: digests match, safe to restore.
        Verified(Vec<u8>),
        /// Absent or truncated — a miss, never an error.
        Miss,
        /// Digest mismatch: MOVED to quarantine, counted as a miss.
        DamagedQuarantined(String),
    }

    impl Store {
        fn blob(&self, key: &str) -> PathBuf {
            self.root.join("blobs").join(key)
        }

        pub fn put_blob(&self, key: &str, bytes: &[u8]) {
            fs::write(self.blob(key), bytes).expect("seed blob");
        }

        /// A hit: check EVERYTHING restored before anything reaches the
        /// build dir. A missing or truncated file is also a miss, never
        /// an error. A damaged entry counts as a miss and MOVES to the
        /// quarantine — never deleted in place.
        pub fn hit(&self, key: &str, expected: u64) -> Restore {
            let bytes = match fs::read(self.blob(key)) {
                Ok(b) => b,
                Err(_) => return Restore::Miss,
            };
            if digest(&bytes) != expected {
                let q = self.root.join("quarantine").join(key);
                match fs::rename(self.blob(key), &q) {
                    Ok(()) => Restore::DamagedQuarantined(q.display().to_string()),
                    Err(e) => Restore::DamagedQuarantined(format!(
                        "quarantine rename failed ({e}); entry left in place"
                    )),
                }
            } else {
                Restore::Verified(bytes)
            }
        }

        /// The restore: the ONLY writer into the build dir, reached
        /// only on the Verified arm — quarantined bytes never get here;
        /// a miss recomputes.
        pub fn restore(&self, key: &str, hit: Restore) -> Result<(), String> {
            match hit {
                Restore::Verified(bytes) => fs::write(self.build_dir.join(key), &bytes)
                    .map_err(|e| format!("cannot restore {key}: {e}")),
                Restore::Miss => Err(format!("{key}: miss — recompute")),
                Restore::DamagedQuarantined(where_) => Err(format!(
                    "{key}: miss — damaged entry quarantined at {where_}; recompute"
                )),
            }
        }

        /// The build reader's ONLY entry into the store: blobs/<key> and
        /// nothing else — no resolution step can land it in quarantine/.
        pub fn build_read(&self, key: &str) -> Option<Vec<u8>> {
            fs::read(self.blob(key)).ok()
        }

        /// gc, real-mtime posture: quarantine drains by age; fresh
        /// entries stay for triage.
        pub fn gc_quarantine(&self, max_age: Duration, now: SystemTime) -> usize {
            self.gc_quarantine_with(max_age, &|p| {
                fs::metadata(p)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|mtime| now.duration_since(mtime).ok())
            })
        }

        /// gc with a scripted age source (the deterministic arm): each
        /// entry's age comes from the closure, never the clock.
        pub fn gc_quarantine_with(
            &self,
            max_age: Duration,
            age_of: &dyn Fn(&Path) -> Option<Duration>,
        ) -> usize {
            let dir = self.root.join("quarantine");
            let mut drained = 0usize;
            let Ok(entries) = fs::read_dir(&dir) else { return 0 };
            for entry in entries.flatten() {
                let path = entry.path();
                let stale = age_of(&path).is_some_and(|age| age > max_age);
                if stale && fs::remove_file(&path).is_ok() {
                    drained += 1;
                }
            }
            drained
        }
    }

    /// A pid-unique, test-name-unique store root under the system temp
    /// dir (never a fixed shared path).
    fn store_root(test: &str) -> PathBuf {
        std::env::temp_dir().join(format!("f483_sec_{}_{}", test, std::process::id()))
    }

    pub fn fresh_store(test: &str) -> Store {
        let root = store_root(test);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("blobs")).expect("blobs dir");
        fs::create_dir_all(root.join("quarantine")).expect("quarantine dir");
        fs::create_dir_all(root.join("build")).expect("build dir");
        let build_dir = root.join("build");
        Store { root, build_dir }
    }
}

// ── f483_r2a — the compliant chain loads the RESOLVED path ─────────────
#[test]
fn f483_r2a_compliant_chain_walks_and_loads_the_resolved_path() {
    use r2::{Node, Vfs, EUID};

    let mut vfs = Vfs::with_trusted_root();
    vfs.put_node("/base", Node::dir(EUID, 0o755));
    vfs.put_node("/base/plugins", Node::dir(EUID, 0o755));
    // The asked path is a symlink — owned by euid, pointing at the real
    // helper elsewhere in the tree.
    vfs.put_node("/base/plugins/helper", Node::link(EUID, "/base/real/helper"));
    vfs.put_node("/base/real", Node::dir(EUID, 0o755));
    vfs.put_node("/base/real/helper", Node::file(EUID, 0o644));
    vfs.put_file("/base/real/helper", "plugin bytes");

    let asked = "/base/plugins/helper";
    let resolved = r2::load_helper(&vfs, asked, EUID).expect("the chain is trusted");
    assert_ne!(
        resolved, asked,
        "the caller loads the RESOLVED path, never the asked path"
    );
    assert_eq!(resolved, "/base/real/helper");
    assert_eq!(
        vfs.files.get(&resolved).map(String::as_str),
        Some("plugin bytes"),
        "the resolved target is what loads"
    );
}

// ── f483_r2b — world-writable non-sticky component refused ─────────────
#[test]
fn f483_r2b_world_writable_non_sticky_component_refused() {
    use r2::{Node, Vfs, EUID};

    let mut vfs = Vfs::with_trusted_root();
    vfs.put_node("/base", Node::dir(EUID, 0o755));
    // An open, non-sticky drop-box directory: any local user can swap
    // what sits in it. The walk refuses the component, and the load
    // site fails closed (the override const is NOT set).
    vfs.put_node("/base/ww", Node::dir(EUID, 0o777));
    vfs.put_node("/base/ww/helper", Node::file(EUID, 0o644));

    let err = r2::load_helper(&vfs, "/base/ww/helper", EUID)
        .expect_err("a world-writable non-sticky component is untrusted");
    assert!(
        err.contains("writable by every user"),
        "the refusal names the defect: {err}"
    );
    assert!(
        err.contains("not loading it"),
        "the load site fails closed — the override const is NOT set: {err}"
    );
}

// ── f483_r2c — foreign-owned symlink inside a sticky dir refused ────────
#[test]
fn f483_r2c_sticky_dir_foreign_symlink_refused() {
    use r2::{Node, Vfs, EUID, OTHER};

    let mut vfs = Vfs::with_trusted_root();
    vfs.put_node("/base", Node::dir(EUID, 0o755));
    // A sticky directory like /tmp: world-writable BUT sticky — the
    // component itself passes (only an entry's owner can rename there).
    vfs.put_node("/base/st", Node::dir(EUID, 0o1777));
    // Another user's symlink inside it, pointing at a perfectly trusted
    // target. The sticky exemption covers the DIR, never the LINK.
    vfs.put_node("/base/st/helper", Node::link(OTHER, "/base/real/helper"));
    vfs.put_node("/base/real", Node::dir(EUID, 0o755));
    vfs.put_node("/base/real/helper", Node::file(EUID, 0o644));

    let err = r2::load_helper(&vfs, "/base/st/helper", EUID)
        .expect_err("a symlink owned by another user is untrusted even in a sticky dir");
    assert!(
        err.contains("symbolic link") && err.contains("belongs to another user"),
        "the refusal is the symlink-OWNER check: {err}"
    );
    assert!(
        !err.contains("writable by every user"),
        "the sticky directory itself passed — the refusal is the link's ownership: {err}"
    );
}

// ── f483_r2d — the hop cap and the uninspectable component fail closed ──
#[test]
fn f483_r2d_hop_cap_and_uninspectable_fail_closed() {
    use r2::{Node, Vfs, EUID};

    let mut vfs = Vfs::with_trusted_root();
    vfs.put_node("/base", Node::dir(EUID, 0o755));
    // 41 owned links chained l0 -> l1 -> ... -> l40 -> final: every
    // link is trusted individually, but the 41st hop trips the
    // 40-link cap.
    for i in 0..=40u32 {
        let target = if i == 40 {
            "/base/final".to_string()
        } else {
            format!("/base/l{}", i + 1)
        };
        vfs.put_node(&format!("/base/l{i}"), Node::link(EUID, &target));
    }
    vfs.put_node("/base/final", Node::file(EUID, 0o644));
    let err = r2::load_helper(&vfs, "/base/l0", EUID)
        .expect_err("41 link hops exceed the 40-link cap");
    assert!(err.contains("too many symbolic links"), "the cap trips: {err}");

    // A component whose metadata read errors (absent from the Vfs — the
    // model's inspection failure) is untrusted: fail-closed, never a
    // best-effort skip.
    vfs.put_node("/base/gone", Node::dir(EUID, 0o755));
    // "/base/gone/helper" deliberately NOT inserted.
    let err = r2::load_helper(&vfs, "/base/gone/helper", EUID)
        .expect_err("an uninspectable component is untrusted");
    assert!(
        err.contains("cannot inspect"),
        "the fail-closed law names the inspection failure: {err}"
    );
    assert!(
        err.contains("not loading it"),
        "the load site refuses — no fallback without the override: {err}"
    );
}

// ── f483_r5a — verify-on-hit: damaged bytes count as a miss ────────────
#[test]
fn f483_r5a_damaged_hit_counts_as_a_miss_and_never_restores() {
    use r5::{digest, fresh_store, Restore};

    let store = fresh_store("r5a");
    // The control: a good hit verifies and restores.
    let good = b"compiled unit A".to_vec();
    store.put_blob("unit-a", &good);
    let hit = store.hit("unit-a", digest(&good));
    assert!(matches!(hit, Restore::Verified(_)), "a good hit verifies");
    store.restore("unit-a", hit).expect("the verified hit restores");
    assert!(
        store.build_dir.join("unit-a").exists(),
        "the good bytes reached the build dir"
    );

    // The damaged entry: its bytes' digest no longer matches the
    // recorded digest. The hit counts as a MISS.
    let original = b"compiled unit B".to_vec();
    let recorded = digest(&original);
    store.put_blob("unit-b", b"compiled unit B - tampered payload");
    let hit = store.hit("unit-b", recorded);
    assert!(
        matches!(hit, Restore::DamagedQuarantined(_)),
        "the damaged entry counts as a miss, never a restore"
    );
    assert!(
        store.restore("unit-b", hit).is_err(),
        "the restore refuses — the unit recomputes"
    );
    assert!(
        !store.build_dir.join("unit-b").exists(),
        "the damaged bytes NEVER reached the output dir"
    );

    // A missing entry is also a miss, never an error:
    assert!(matches!(store.hit("unit-absent", 0), Restore::Miss));

    let _ = fs::remove_dir_all(&store.root);
}

// ── f483_r5b — quarantine-not-delete + the read-path separation ────────
#[test]
fn f483_r5b_damaged_entry_moves_to_quarantine_and_reader_never_sees_it() {
    use r5::{digest, fresh_store, Restore};

    let store = fresh_store("r5b");
    let original = b"compiled unit C".to_vec();
    let recorded = digest(&original);
    store.put_blob("unit-c", b"compiled unit C - tampered payload");

    let hit = store.hit("unit-c", recorded);
    assert!(matches!(hit, Restore::DamagedQuarantined(_)));

    // Moved, not deleted: the entry is PRESENT in quarantine and
    // ABSENT from the store.
    let q = store.root.join("quarantine").join("unit-c");
    assert!(
        q.exists(),
        "the damaged entry survives in quarantine for triage"
    );
    assert!(
        !store.root.join("blobs").join("unit-c").exists(),
        "the store no longer serves it"
    );

    // The separation: the build reader's ONLY entry reads blobs/<key>;
    // the quarantined bytes are unreachable through it — even though
    // the bytes still exist on disk.
    assert!(
        store.build_read("unit-c").is_none(),
        "builds never read from the quarantine"
    );
    assert!(
        fs::read(&q).is_ok(),
        "the quarantined bytes still exist — the separation is the reader's discipline"
    );

    let _ = fs::remove_dir_all(&store.root);
}

// ── f483_r5c — gc drains quarantine by age, fresh entries kept ─────────
#[test]
fn f483_r5c_quarantine_gc_drains_by_age_keeps_fresh() {
    use r5::fresh_store;
    use std::time::Duration;

    let store = fresh_store("r5c");
    fs::write(store.root.join("quarantine").join("stale-entry"), b"old").expect("seed");
    fs::write(store.root.join("quarantine").join("fresh-entry"), b"new").expect("seed");

    // Real-mtime posture: both entries are fresh, nothing drains.
    let drained = store.gc_quarantine(Duration::from_secs(3600), std::time::SystemTime::now());
    assert_eq!(drained, 0, "fresh quarantine entries are kept for triage");
    assert!(store.root.join("quarantine").join("stale-entry").exists());
    assert!(store.root.join("quarantine").join("fresh-entry").exists());

    // Scripted-age posture: the stale entry is past the cutoff, the
    // fresh one is not — exactly one drains.
    let ages: HashMap<String, Duration> = HashMap::from([
        ("stale-entry".to_string(), Duration::from_secs(14 * 24 * 3600)),
        ("fresh-entry".to_string(), Duration::from_secs(5 * 60)),
    ]);
    let cutoff = Duration::from_secs(24 * 3600);
    let drained = store.gc_quarantine_with(cutoff, &|p: &std::path::Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| ages.get(n))
            .copied()
    });
    assert_eq!(drained, 1, "exactly the stale entry drains");
    assert!(
        !store.root.join("quarantine").join("stale-entry").exists(),
        "the stale entry is gone"
    );
    assert!(
        store.root.join("quarantine").join("fresh-entry").exists(),
        "the fresh entry is kept"
    );

    let _ = fs::remove_dir_all(&store.root);
}
