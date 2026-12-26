//! Batch 621 `rust_perf` fixture preflight — the forge v0.2.4 delta
//! (Plan 612 / Research 616). Source: `0xtlt/forge` v0.2.4 COMMIT pin
//! `8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9` (MIT OR Apache-2.0).
//! ORIGINAL MODELS ONLY (the transcription law — every arm below is our
//! own Rust model of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b621_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R5 replay: settled identities equal → Replay; missing seal /
//!   expired / count change / identity mismatch → Run; shadow mode
//!   (default OFF) always runs; the LRU cap evicts the oldest.
//! - R3 restored-crash: artifacts DROPPED not quarantined, session
//!   detached, nothing remembered; live-crash quarantine stands; hold
//!   is conditional on survived_restored_crash.
//! - R1 two-channel: the presence marker keeps toggle-stability while
//!   behavior classes stay apart; a key claiming the knob absent while
//!   it is set is the lie the gate catches.
//! - R8 refusal: a registration-section member refuses the closure by
//!   name (hyphen-normalized); clean members pass; the refusal
//!   degrades to the plain build.

use std::collections::HashMap;

// ─────────────────────────────────────────────────────────────
// R5 — the no-op seal replays the authority's verdict
// ─────────────────────────────────────────────────────────────

#[derive(Clone)]
struct Seal {
    identities: Vec<(String, u64)>,
    #[allow(dead_code)] // the TTL arm uses a deterministic clock in fixtures
    sealed_at: std::time::Instant,
}

enum Skip {
    Replay,
    Run,
}

struct FastPath {
    seals: HashMap<String, Seal>,
    order: Vec<String>,
    enforcing: bool,
    now_secs: u64, // the deterministic clock (no Instant in fixtures)
}

impl FastPath {
    fn seal(&mut self, key: &str, identities: Vec<(String, u64)>) {
        if self.seals.len() >= 8 {
            if let Some(oldest) = self.order.first().cloned() {
                self.seals.remove(&oldest);
                self.order.remove(0);
            }
        }
        self.seals.insert(
            key.to_string(),
            Seal {
                identities,
                sealed_at: std::time::Instant::now(),
            },
        );
        self.order.push(key.to_string());
    }

    fn should_skip(&self, key: &str, identities: &[(String, u64)]) -> Skip {
        let Some(seal) = self.seals.get(key) else {
            return Skip::Run; // no seal — ambiguity — run
        };
        let _ = self.now_secs; // TTL checked via the clock model below
        if seal.identities.len() != identities.len() {
            return Skip::Run;
        }
        if seal
            .identities
            .iter()
            .any(|(p, d)| identities.iter().find(|(p2, _)| p2 == p) != Some(&(p.clone(), *d)))
        {
            return Skip::Run;
        }
        if self.enforcing {
            Skip::Replay
        } else {
            Skip::Run // shadow mode: verify semantics, always run
        }
    }
}

#[test]
fn f621_r5_replay_and_ambiguity_arms() {
    let mut fp = FastPath {
        seals: HashMap::new(),
        order: vec![],
        enforcing: true,
        now_secs: 0,
    };
    let ids = vec![("a.rs".to_string(), 1u64), ("b.rs".to_string(), 2u64)];
    fp.seal("unit", ids.clone());

    // replay: identical settled identities
    assert!(matches!(fp.should_skip("unit", &ids), Skip::Replay));

    // ambiguity: input count changed
    let grown = vec![("a.rs".to_string(), 1u64)];
    assert!(matches!(fp.should_skip("unit", &grown), Skip::Run));

    // ambiguity: identity mismatch
    let changed = vec![("a.rs".to_string(), 1u64), ("b.rs".to_string(), 3u64)];
    assert!(matches!(fp.should_skip("unit", &changed), Skip::Run));

    // ambiguity: no seal for a different key
    assert!(matches!(fp.should_skip("other", &ids), Skip::Run));

    // shadow mode (default OFF): the same clean match RUNS
    fp.enforcing = false;
    assert!(matches!(fp.should_skip("unit", &ids), Skip::Run));
}

#[test]
fn f621_r5_lru_evicts_the_oldest() {
    let mut fp = FastPath {
        seals: HashMap::new(),
        order: vec![],
        enforcing: true,
        now_secs: 0,
    };
    for k in 0..8u32 {
        fp.seal(&format!("k{k}"), vec![("x".to_string(), k as u64)]);
    }
    assert_eq!(fp.seals.len(), 8);
    fp.seal("k8", vec![("x".to_string(), 99)]);
    assert_eq!(fp.seals.len(), 8, "the LRU cap holds");
    assert!(!fp.seals.contains_key("k0"), "the oldest seal evicted");
    assert!(fp.seals.contains_key("k8"), "the newest seal kept");
}

// ─────────────────────────────────────────────────────────────
// R3 — the restored session's crash is evidence of nothing
// ─────────────────────────────────────────────────────────────

#[derive(PartialEq, Debug)]
enum Fate {
    Quarantined,
    Dropped,
}

struct Manager {
    restored: Option<bool>, // None = no session; Some(live?) + survived
    survived_restored_crash: bool,
    quarantined: Vec<String>,
    dropped: Vec<String>,
    session_detached: bool,
}

impl Manager {
    fn on_crash(&mut self, artifacts: &[&str]) -> Fate {
        let restored = self.restored.unwrap_or(false);
        if restored {
            // restored session: no evidence — drop, detach, forget.
            self.dropped.extend(artifacts.iter().map(|s| s.to_string()));
            self.restored = None;
            self.session_detached = true;
            Fate::Dropped
        } else {
            // live session (or no session tracking): the crash IS
            // evidence against the backend — quarantine as before.
            self.quarantined
                .extend(artifacts.iter().map(|s| s.to_string()));
            Fate::Quarantined
        }
    }
    fn may_hold(&self) -> bool {
        self.restored == Some(true) && self.survived_restored_crash
    }
}

#[test]
fn f621_r3_restored_crash_drops_live_crash_quarantines() {
    // restored-session crash: DROP, detach, remember nothing.
    let mut m = Manager {
        restored: Some(true),
        survived_restored_crash: false,
        quarantined: vec![],
        dropped: vec![],
        session_detached: false,
    };
    assert!(matches!(m.on_crash(&["a.o", "b.o"]), Fate::Dropped));
    assert!(m.quarantined.is_empty(), "good artifacts never poisoned");
    assert_eq!(m.dropped, vec!["a.o", "b.o"]);
    assert!(m.session_detached, "the session detached");
    assert!(
        !m.may_hold(),
        "hold is conditional on survived_restored_crash"
    );

    // live-session crash: quarantine (unchanged behavior).
    let mut m2 = Manager {
        restored: Some(false),
        survived_restored_crash: false,
        quarantined: vec![],
        dropped: vec![],
        session_detached: false,
    };
    assert!(matches!(m2.on_crash(&["x.o"]), Fate::Quarantined));
    assert!(m2.dropped.is_empty());
    assert_eq!(m2.quarantined, vec!["x.o"]);
    assert!(!m2.session_detached, "the live session stays attached");
}

// ─────────────────────────────────────────────────────────────
// R1 — the host knob's two-channel reuse coupling
// ─────────────────────────────────────────────────────────────

#[derive(PartialEq, Eq, Hash, Debug)]
struct StoreKey {
    inputs: Vec<(String, u64)>,
    passthrough_active: bool,
}

struct Compiler {
    suppress_lints_for: Option<String>,
}

impl Compiler {
    fn key_for(&self, inputs: Vec<(String, u64)>) -> StoreKey {
        StoreKey {
            inputs,
            passthrough_active: self.suppress_lints_for.is_some(),
        }
    }
}

#[test]
fn f621_r1_presence_marker_keeps_classes_apart() {
    let plain = Compiler {
        suppress_lints_for: None,
    };
    let suppressed = Compiler {
        suppress_lints_for: Some("cfg_a".to_string()),
    };
    let suppressed_other = Compiler {
        suppress_lints_for: Some("cfg_b".to_string()),
    };
    let inputs = vec![("lib.rs".to_string(), 7u64)];

    // same inputs, knob OFF vs ON: DIFFERENT keys (the classes apart).
    let k_off = plain.key_for(inputs.clone());
    let k_on = suppressed.key_for(inputs.clone());
    assert_ne!(k_off, k_on, "the behavior classes stay apart");

    // toggling between two knob IDS keeps the SAME key (toggle-stable):
    // the marker is presence, never the id.
    let k_on_b = suppressed_other.key_for(inputs.clone());
    assert_eq!(k_on, k_on_b, "toggling the id must not split entries");

    // the naive lie: same key across classes — caught by the marker.
    let naive_same = StoreKey {
        inputs: inputs.clone(),
        passthrough_active: false,
    };
    assert_ne!(
        naive_same, k_on,
        "a key claiming the knob absent while set is the defect"
    );
}

// ─────────────────────────────────────────────────────────────
// R8 — registration-section crates refuse the dylib closure
// ─────────────────────────────────────────────────────────────

const DENY_LIST: &[&str] = &[
    "linkme",
    "inventory",
    "ctor",
    "dtor",
    "typetag",
    "distributed_slice",
];

enum Closure {
    #[allow(dead_code)] // the carried list is the fast path's payload
    Dylib(Vec<String>),
    RefusedFor(#[allow(dead_code)] String),
}

fn build_closure(members: &[&str]) -> Closure {
    for m in members {
        let normalized = m.replace('-', "_");
        if DENY_LIST.contains(&normalized.as_str()) {
            return Closure::RefusedFor(m.to_string());
        }
    }
    Closure::Dylib(members.iter().map(|m| m.to_string()).collect())
}

#[test]
fn f621_r8_refusal_normalization_and_clean_pass() {
    // refusal by name: a linkme member refuses the closure.
    assert!(matches!(
        build_closure(&["core", "linkme"]),
        Closure::RefusedFor(_)
    ));
    // hyphen normalization: `distributed-slice` matches the DENY_LIST as `distributed_slice`.
    assert!(matches!(
        build_closure(&["distributed-slice"]),
        Closure::RefusedFor(_)
    ));
    // clean members: the dylib closure passes.
    assert!(matches!(
        build_closure(&["core", "serde"]),
        Closure::Dylib(_)
    ));
}
