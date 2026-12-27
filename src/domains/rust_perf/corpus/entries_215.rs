//! Entries slice — Batch 621 (2026-12-26): the `0xtlt/forge` `v0.2.4`
//! delta batch (Plan 612 / Research 616 — verdict YES B−, gate session
//! `f6aaa36a` r1 REVISE (R2 caught as a LANDED DUPLICATE of Batch 617's
//! `entries_214`; the T1b lesson: grep BOTH vocabularies AND read the
//! family's newest landed entries directly) → r2 AGREE with four
//! citation fixes folded at filing). FOUR rules:
//!
//! - `noop-fastlane-replays-authority-verdict` (caching, FLAGSHIP B) —
//!   a no-op build seal stores an authority verdict (Cargo's own
//!   "nothing to do"), replays it under settled identity equality,
//!   fails closed on ambiguity, TTL 24 h LRU 8, OFF by default with a
//!   shadow mode that verifies and logs disagreements.
//! - `restored-session-crash-is-no-evidence` (caching, B−) — a restored
//!   session proves the session is the one stored, never that rustc can
//!   use it: a crash under it is remembered of nothing, the artifacts
//!   are DROPPED (not quarantined), and hold/retry are both conditional
//!   on the session surviving a restored crash.
//! - `host-knob-two-channel-reuse-coupling` (caching, B−) — a
//!   backend-read host knob feeds a lint passthrough channel
//!   (`-Aclippy::forge_config_{id}`) that is tracked-EXCLUDED from the
//!   store key, so the knob changes behavior while the key and SVH stay
//!   unchanged — the complement channel must be key-excluded with it.
//! - `registration-section-crates-never-cross-dylib-boundary` (build,
//!   C+) — crates whose link/init-section registration semantics
//!   (`linkme`/`inventory`/`ctor`/`dtor`/`typetag`/`distributed_slice`) refuse a
//!   dev-dylib closure BY NAME at membership, never silently lose
//!   entries across the boundary.
//!
//! Source: `0xtlt/forge` v0.2.4 COMMIT pin
//! `8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9` (tag object `c1e37760` is
//! NOT a checkout target; MIT OR Apache-2.0, dual LICENSE in-tree;
//! read-only clone `.raw/forge`, checkout verified at the pin this
//! batch). Every quote byte-verified at the pin; every fix-shaped row
//! is PRESENT at the pin — decision content, never an outbound-PR
//! lead. All rules suggestion-only NotBenchable-by-platform (build-
//! cache behavior on a real toolchain, no CPU validator host — the
//! Batch-136 annotation class). Fixtures:
//! `corpus/fixtures/b621_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O. Dedup re-run at authoring HEAD `83260ab9f`
//! (both vocabularies + `entries_171`/`entries_214` read directly);
//! results recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── caching: the no-op seal replays the authority's own verdict ──
        PerfRule {
            rule_id: "noop-fastlane-replays-authority-verdict".to_string(),
            name: "a fast-path build skip stores the build tool's own no-op verdict, replays it under settled identity equality, and fails closed on ambiguity".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: skip the build when your OWN model says nothing changed —
// a hand-rolled freshness model (mtimes, your own digest list, your
// own notion of "inputs"). Two failure modes: your model says FRESH
// but the build tool would have rebuilt (a stale artifact served);
// your model says STALE and you pay the full build for nothing. And
// there is no record of which model was wrong.
#![allow(dead_code)]

struct FastPath {
    entries: std::collections::HashMap<String, u64>,
}

impl FastPath {
    /// OUR freshness model — trust it blindly.
    fn should_skip(&self, key: &str, input_digest: u64) -> bool {
        self.entries.get(key) == Some(&input_digest)
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the fast path stores the BUILD TOOL's own verdict — after a
// real no-op run ("nothing to do"), seal the identities the tool
// itself settled (inputs it proved unchanged). Replay the seal ONLY
// when every identity matches exactly; ANY ambiguity (missing entry,
// changed count, unreadable input) fails closed to the real build.
// Default OFF with a shadow mode that verifies and logs disagreements
// so the seal earns trust before it gates anything.
#![allow(dead_code)]

use std::collections::HashMap;

const SEAL_TTL_SECS: u64 = 24 * 60 * 60;
const SEAL_LRU_LIMIT: usize = 8;

#[derive(Clone)]
struct Seal {
    identities: Vec<(String, u64)>,
    sealed_at: std::time::Instant,
}

struct FastPath {
    seals: HashMap<String, Seal>,
    order: Vec<String>, // LRU order, oldest first
    /// Shadow mode: verify + log disagreements, never skip (default OFF).
    enforcing: bool,
}

enum Skip {
    /// The seal replayed: skip the build.
    Replay,
    /// No seal / ambiguity / expired — run the real build.
    Run,
}

impl FastPath {
    /// Seal after the build tool itself answered "nothing to do".
    fn seal(&mut self, key: &str, identities: Vec<(String, u64)>) {
        if self.seals.len() >= SEAL_LRU_LIMIT {
            if let Some(oldest) = self.order.first().cloned() {
                self.seals.remove(&oldest);
                self.order.remove(0);
            }
        }
        self.seals.insert(key.to_string(), Seal { identities, sealed_at: std::time::Instant::now() });
        self.order.push(key.to_string());
    }

    fn should_skip(&mut self, key: &str, identities: &[(String, u64)]) -> Skip {
        let Some(seal) = self.seals.get(key) else {
            return Skip::Run; // no seal — ambiguity — run
        };
        if seal.sealed_at.elapsed().as_secs() > SEAL_TTL_SECS {
            return Skip::Run; // expired — run
        }
        if seal.identities.len() != identities.len() {
            return Skip::Run; // input-count changed — run
        }
        if seal.identities.iter().any(|(p, d)| {
            identities.iter().find(|(p2, _)| p2 == p) != Some(&(p.clone(), *d))
        }) {
            return Skip::Run; // any identity mismatch — run
        }
        if self.enforcing {
            Skip::Replay
        } else {
            Skip::Run // default OFF: shadow mode always runs
        }
    }
}
"#.to_string(),
            context_notes: Some("Grade B FLAGSHIP decision content, suggestion-only NotBenchable-by-platform — the win metric is eliminated no-op Cargo spawns under warm repeat builds (source-reported, a build-cache behavior axis no CPU validator prices; bench_spec None; the fixture arms are the counted G1). SOURCE: 0xtlt/forge v0.2.4 COMMIT pin 8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — crates/forge-tool/src/noop_seal.rs: the env doc verbatim 'unset / `0`: off (default)' / '`shadow`: verify seal, still run Cargo, log any false-fresh disagreement to `$FORGE_HOME/noop-shadow.log` (surfaced by `forge doctor`)' / '`1`: enforcing fast path (skip spawning Cargo when seal verifies cleanly)'; FORGE_FAST_NOOP 'Excluded from `front::compilation_config` and stripped from Cargo's child environment so toggling it never invalidates Cargo fingerprints or Forge store keys'; SEAL_TTL = 24h, SEAL_LRU_LIMIT = 8, SEAL_MAGIC `FNOOPSL1`, schema versioned; the sealing commit 92f66c7d #1519 'add direct no-op seal (FORGE_FAST_NOOP)' + the MARGIN=8 speculative-encode prerefusal law c773a913 #1769 (folded to the entries_93 face per the pre-registered clause). THE LAW: the fast path stores the AUTHORITY's verdict (the build tool's own 'nothing to do' — Cargo already proved the inputs unchanged), replays it ONLY under settled identity equality (every input identity the authority settled matches exactly), fails CLOSED on ambiguity (no seal, expired TTL, input-count change, any identity mismatch, unreadable input — all fall to the real build), is bounded (TTL + LRU so the seal table cannot grow unbounded), and is OFF BY DEFAULT with a shadow mode (verify + log disagreements, never skip) so the seal earns measured trust before gating. REGIME: build wrappers / test runners / codegen drivers that sit in front of a real build tool and want a warm no-op short-circuit. ANTI-REGIMES: tools whose build tool has no observable no-op verdict (nothing authoritative to seal — your own model is exactly the naive form); always-fresh inputs (no warm repeats to win); unbounded seal tables (the TTL+LRU bounds are part of the law). ⛔ KINSHIP (adjudicated in-rule): entries_93 `prefix-commit-priced-worthiness-typed-outcome` (a cache COMMIT priced by worthiness with a typed outcome — compose: the seal's worthiness is the authority's verdict, the replay is the typed outcome's fast arm); entries_99 `cache-restore-adopt-or-drop-whole-entry` (restore-side all-or-nothing adoption — the seal's replay is the same all-or-nothing shape on the skip side); entries_162 `stat-settled-re-verification` (the stat-tuple as the change DETECTOR — the seal's identities are the settled stat class, cite); B483 `cache-hit-verifies-payload-quarantine-never-read` (verify-on-hit of payload bytes — the seal verifies AUTHORITY VERDICTS, not payloads, cite). DEDUP (re-run at authoring HEAD 83260ab9f, both vocabularies): grep `noop.*seal|fastlane|no-op seal` → ZERO owners; grep `fast.path.*build|skip.*cargo` → ZERO owners. UPSTREAM: PRESENT at the pin — decision content, never a PR. Fixture: corpus/fixtures/b621_perf_fixtures.rs f621_r5 (the replay arm: settled identities equal → Replay; the ambiguity arms: missing seal / expired / count change / identity mismatch → Run; the shadow arm: default OFF always runs; the LRU arm: the 9th seal evicts the oldest). Batch 621 / Plan 612 / Research 616.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the restored session's crash is evidence of nothing ──
        PerfRule {
            rule_id: "restored-session-crash-is-no-evidence".to_string(),
            name: "a cache-restored session proves storage, never usability: a crash under it is remembered of nothing and its artifacts are dropped".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: restore a cached session and trust it like a live one — a
// crash while it is attached proves the BACKEND is broken, so
// quarantine the artifacts and back off the cache. Two defects: the
// crash may be the RESTORATION's fault (a stale or replaced session),
// not the backend's — the quarantine poisons good artifacts; and the
// session itself stays attached, so the next compile inherits the
// same broken state.
#![allow(dead_code)]

struct SessionCache {
    quarantine: Vec<String>,
}

impl SessionCache {
    fn on_crash_under_restored_session(&mut self, artifacts: &[String], session: &str) {
        // blame the backend, quarantine everything, keep the session:
        for a in artifacts {
            self.quarantine.push(a.clone()); // good artifacts poisoned
        }
        let _ = session; // the restored session stays attached — the
                         // next compile inherits the same state
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: a restored session carries a different evidentiary standard
// than a live one. The store proves the session is the one that was
// STORED — not that the toolchain can use it. So a crash under a
// restored session is remembered of NOTHING: the restored artifacts
// are DROPPED (never quarantined — they may be perfectly good), the
// session is detached, and the unit's next compile WITHOUT the
// session tells. Hold-after-failure and retry-after-crash are both
// CONDITIONAL on the session having survived a restored crash.
#![allow(dead_code)]

struct SessionState {
    restored: bool,
    survived_restored_crash: bool,
}

struct Artifacts(Vec<String>);

struct Manager {
    attached: Option<SessionState>,
    dropped: Vec<String>,
    quarantined: Vec<String>,
}

impl Manager {
    /// What a crash under the CURRENT session is evidence of.
    fn on_crash(&mut self, artifacts: Artifacts, stderr_hint: Option<&str>) {
        match self.attached.as_ref() {
            // A LIVE session crash IS evidence against the backend:
            // quarantine the artifacts as before.
            Some(s) if !s.restored => {
                self.quarantined.extend(artifacts.0);
            }
            // A RESTORED session crash is no evidence: drop the
            // artifacts (never quarantine), detach, remember nothing.
            Some(s) if s.restored => {
                self.dropped.extend(artifacts.0);
                self.attached = None; // the next compile runs without it
                let _ = stderr_hint; // digest-bound hints voided: a
                                     // concurrent replacement means the
                                     // digest no longer names this build
            }
            None => {
                self.dropped.extend(artifacts.0);
            }
        }
    }

    /// Hold-after-failure and retry are CONDITIONAL: only a session
    /// that already survived a restored crash earns them.
    fn may_hold(&self) -> bool {
        self.attached.as_ref()
            .is_some_and(|s| s.restored && s.survived_restored_crash)
    }
}
"#.to_string(),
            context_notes: Some("Grade B− decision content, suggestion-only NotBenchable-by-platform — the win metric is correct cache-evidence attribution (good artifacts not poisoned, bad sessions not re-attached) on a real toolchain, no CPU validator host; bench_spec None; the fixture arms are the counted G1. SOURCE: 0xtlt/forge v0.2.4 COMMIT pin 8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — commit #1770, crates/forge-tool/src/wrapper.rs:7041-7045 doc verbatim 'The store proves that a session is the one that was stored, not that rustc can use it, so the crash is no evidence against the backend or a proc-macro: nothing is remembered of it, and the unit's next compile, without the session, tells. That is a later build's, or the same call's ([`Unit::runs_again_without_session`]).'; the handoff conditional at :9423 verbatim `hold_metadata: restored.is_some() && self.survives_restored_crash()` (hold is CONDITIONAL on the session having survived a restored crash); digest-bound hints are VOIDED under a restored session (a concurrent replacement means the digest no longer names this build — a hint computed for one session must not steer another); restored artifacts are DROPPED, never quarantined. THE LAW: cache-evidence attribution keys on the session's PROVENANCE — live-session crashes are evidence against the backend (quarantine as before); restored-session crashes are evidence of nothing (drop the artifacts, detach, remember nothing, let the session-less compile tell); hold and retry are both conditional on survival under restoration. REGIME: any compiler/test cache whose sessions can be persisted and restored across process runs (sccache-class, forge-class, session-scripting caches). ANTI-REGIMES: caches whose sessions are always process-live (no restoration — the live-crash rule is the whole law); stores where restored-session usability IS proven at restore time (a verify-at-restore makes the provenance distinction vacuous — both crashes are then live evidence). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): B483 `cache-hit-verifies-payload-quarantine-never-read` — THAT owns the READ side (verify what you fetch, quarantine on damage); THIS owns the EVIDENCE side (what a crash under fetched state proves — NOTHING, drop not quarantine); compose on the same store (verify on hit per that rule; drop-not-quarantine on restored-crash per this). entries_99 `cache-restore-adopt-or-drop-whole-entry` — THAT owns restore-side adoption (all members verified or the whole entry dropped); THIS owns post-restore crash semantics (the session detached, nothing remembered); different phases of the same restore family, cite. DEDUP (re-run at authoring HEAD 83260ab9f, both vocabularies): grep `crash is no evidence|restored.*crash|digest.*hint.*void` → ZERO owners; grep `quarantine` → B483's payload axis only (the drop-not-quarantine contrast recorded in-rule). UPSTREAM: PRESENT at the pin — decision content, never a PR. Fixture: corpus/fixtures/b621_perf_fixtures.rs f621_r3 (the restored-crash arm: artifacts DROPPED not quarantined, session detached, nothing remembered; the live-crash arm: quarantine as before; the hold-conditional arm: hold only after survived_restored_crash). Batch 621 / Plan 612 / Research 616.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the host knob's two-channel reuse coupling ──
        PerfRule {
            rule_id: "host-knob-two-channel-reuse-coupling".to_string(),
            name: "a host knob that feeds a tracked-EXCLUDED channel (a lint passthrough) still changes behavior — the complement channel must be key-excluded with it".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: exclude a noisy knob from the cache key so toggling it does
// not split store entries — but forget that the knob also feeds a
// SECOND channel that changes compiled behavior. The store key and
// the SVH stay unchanged while the output silently differs: a hit
// serves artifacts built under the other knob's setting.
#![allow(dead_code)]

struct StoreKey {
    inputs: Vec<(String, u64)>,
    // the knob is deliberately NOT in the key (the toggle law)
}

struct Compiler {
    /// the knob: read at compile time, changes the output…
    suppress_lints_for: Option<String>,
}

impl Compiler {
    fn compile(&self, key: &StoreKey, source: &str) -> Vec<u8> {
        // …but the exclusion means a hit can serve the OTHER setting's
        // artifacts: key unchanged, behavior changed, nobody noticed.
        let _ = (key, self.suppress_lints_for);
        source.as_bytes().to_vec()
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the knob's TWO channels must agree. The behavior channel
// (the lint passthrough `-Aclippy::<id>` it feeds) is
// tracked-EXCLUDED from the store key — so the KEY channel (what the
// key hashes) must exclude the knob too, or the two disagree. The
// complement's exclusion is asserted where the key is built: if the
// knob is set, the key records that the passthrough is active
// WITHOUT hashing the id (identity-preserving, toggle-stable).
#![allow(dead_code)]

#[derive(PartialEq, Eq, Hash)]
struct StoreKey {
    inputs: Vec<(String, u64)>,
    /// The knob's PRESENCE as a passthrough-active marker — the id is
    /// NOT hashed (the toggle law: toggling must not split entries),
    /// but the marker keeps the key honest about which behavior class
    /// the artifacts belong to.
    passthrough_active: bool,
}

struct Compiler {
    suppress_lints_for: Option<String>,
}

impl Compiler {
    fn key_for(&self, inputs: Vec<(String, u64)>) -> StoreKey {
        StoreKey {
            inputs,
            // the two channels coupled: the key knows the passthrough
            // is active, never which id — toggle-stable, behavior-true
            passthrough_active: self.suppress_lints_for.is_some(),
        }
    }
}
"#.to_string(),
            context_notes: Some("Grade B− decision content, suggestion-only NotBenchable-by-platform — the win metric is eliminated wrong-setting cache hits (a correctness-bearing cache-key axis no CPU validator prices); bench_spec None; the fixture arms are the counted G1. SOURCE: 0xtlt/forge v0.2.4 COMMIT pin 8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — commit #1518 + #1550 + #1520, crates/forge-tool/src/wrapper.rs:11426-11438 `forge_config_lint_flag`: the knob (FORGE_CONFIG_<SCOPE>) is read at compile time and feeds the lint passthrough channel verbatim `Some(format!('-Aclippy::forge_config_{id}'))` (id length-capped 16 alnum); the complement doc docs/cli.md:682 byte-exact '`FORGE_TURBO` is excluded from store keys and Cargo compilation-config digests (and stripped from child `cargo` / `rustc` environments), so toggling it does not split unrelated store entries' — the DELIBERATE exclusion is the law's first half; the second half: the lint passthrough changes clippy behavior while the store key and SVH stay unchanged, so the exclusion must cover BOTH channels or a hit serves the other setting's verdicts. THE LAW: when a host knob feeds TWO channels (one keyed, one excluded), the key-exclusion must span both — either exclude the knob from the key TOGETHER WITH its passthrough channel recorded as a presence marker (identity-preserving, toggle-stable), or include the knob in the key (splitting entries on every toggle) — never leave the behavior channel active while the key claims the knob absent. REGIME: build caches / incremental stores whose host tools accept meta-knobs that alter lint/check behavior without altering compilation inputs. ANTI-REGIMES: knobs that alter only the key-hashed inputs (one channel — ordinary keying); knobs with no behavior channel (pure scheduling hints — excluding them is free and total). ⛔ KINSHIP (adjudicated in-rule): entries_171 `transform-settings-in-content-cache-key` — THAT owns the content-key half (decode settings that alter the decoded VALUE join the cache key); THIS owns the EXCLUSION half (a knob deliberately excluded must carry its behavior channel as a presence marker or the exclusion lies) — the include/exclude pair on the same family, compose. entries_214 `install-content-identity-only-for-path-independent-outputs` — the identity-scope discipline (path-sensitive artifacts kept apart), cite. DEDUP (re-run at authoring HEAD 83260ab9f, both vocabularies per the T1b lesson): grep `two.channel|lint.*passthrough|knob.*invalidat` → the 'knob' hits are entries_02/175 unrelated contexts (examined); grep `forge_config|FORGE_TURBO` → ZERO owners; entries_171 + entries_214 read DIRECTLY (the newest family members) — the exclusion-with-marker axis unowned. UPSTREAM: PRESENT at the pin — decision content, never a PR. PRE-REGISTERED fold-or-keep (T1b): KEPT — the two-channel split passes adjudication (the exclusion lies without the presence marker; entries_171 owns include-side only). Fixture: corpus/fixtures/b621_perf_fixtures.rs f621_r1 (the lie arm: knob set + key claims absent → a wrong-setting hit; the honest arm: the presence marker keeps toggle-stability while behavior classes stay apart; the toggle arm: flipping the knob moves the marker, not the inputs hash). Batch 621 / Plan 612 / Research 616.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── build: registration-section crates never cross a dylib boundary ──
        PerfRule {
            rule_id: "registration-section-crates-never-cross-dylib-boundary".to_string(),
            name: "link/init-section registration crates (linkme, inventory, ctor, dtor, typetag, distributed_slice) refuse a dev-dylib closure by name — they silently lose entries across the boundary".to_string(),
            category: "build".to_string(),
            buggy_code: r#"// NAIVE: build a dev dylib out of whatever crates the workspace
// holds and link the test harness against it. It links, it loads —
// and then a linkme/inventory/ctor registration that the tests
// expect is simply MISSING: link-section registrations are emitted
// into the dylib's own sections and the parent process never sees
// them. Silent loss, no error anywhere.
#![allow(dead_code)]

/// Decide the dylib closure from the workspace members.
fn build_closure(members: &[&str]) -> Vec<String> {
    members.iter().map(|m| m.to_string()).collect() // every crate in
    // the dylib — including the linkme/ctor users whose registrations
    // will silently vanish across the boundary
}
"#.to_string(),
            fixed_code: r#"// FIXED: the registration-section families are known — refuse the
// closure BY NAME when any member carries one. The dylib fallback
// path (plain test build) is the typed alternative, so the refusal
// never blocks the build; it only refuses the lossy fast path.
#![allow(dead_code)]

/// Crates whose link-section or init-section registration semantics
/// can break or silently lose entries across a dynamic library boundary.
const DENY_LIST: &[&str] = &[
    "linkme",
    "inventory",
    "ctor",
    "dtor",
    "typetag",
    "distributed_slice",
];

enum Closure {
    Dylib(Vec<String>),
    /// The typed alternative: build the tests the plain way.
    RefusedFor(String),
}

fn build_closure(members: &[&str]) -> Closure {
    for m in members {
        let normalized = m.replace('-', "_");
        if DENY_LIST.contains(&normalized.as_str()) {
            return Closure::RefusedFor(m.to_string()); // by name
        }
    }
    Closure::Dylib(members.iter().map(|m| m.to_string()).collect())
}
"#.to_string(),
            context_notes: Some("Grade C+ decision content, suggestion-only NotBenchable-by-platform — the win metric is eliminated silent registration loss in dev-dylib test loops (a correctness-bearing build-config axis no CPU validator prices); bench_spec None; the fixture arms are the counted G1. SOURCE: 0xtlt/forge v0.2.4 COMMIT pin 8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9 (MIT OR Apache-2.0; clone `.raw/forge`, checkout verified at the pin THIS batch) — commit ccad1491 #1547 'perf(forge-tool): add opt-in FORGE_DEV_DYLIB=1 automatic dev dylib for third-party deps', the DENY_LIST verbatim with the doc 'Crates whose link-section or init-section registration semantics can break or silently lose entries across a dynamic library boundary': linkme / inventory / ctor / dtor / typetag / distributed_slice; the closure check normalizes crate-name hyphens to underscores before membership (`member.crate_name.replace('-', '_')`) — the hyphen/underscore normalization IS part of the law (Cargo crate names use hyphens, symbol namespaces use underscores); the refusal is a typed variant (ClosureResult::DenyListed naming the crate) that falls back to the plain build path (the dev-dylib is an opt-in fast path; the refusal never blocks, it degrades). THE LAW: a dev-dylib closure is screened against the known registration-section families BY NAME (hyphen-normalized) and refuses to the plain-build fallback when a member matches — the fast path is never taken at the cost of silently lost registrations, and the refusal names the crate so the workspace can decide (drop the dep from the dylib, or accept the slower path). REGIME: dev-dylib / dynamic-linking fast loops (bevy pilot_dylib-class, test-harness dylibs) in workspaces that may pull registration-section crates transitively. ANTI-REGIMES: static builds (no boundary — the law is vacuous); dylibs whose members are fully controlled and known-clean (screen once at setup); registration crates used ONLY within the dylib (both sides of the boundary inside — the loss needs a cross-boundary consumer). ⛔ KINSHIP (adjudicated in-rule): entries_gpu_178's 'kernel inventory does not transfer across a mode generation' (the transfer-loss axis in kernel-mode space, cite); the FORGE_DEV_DYLIB deny list is ALSO recorded as build-tricks lane intel per research 616 (the pilot_dylib/bevy dynamic-linking dev loop is the named consumer — the next build-tricks touch carries it as a note, never a corpus row there). DEDUP (re-run at authoring HEAD 83260ab9f): grep `linkme|inventory.*ctor|init.section.*dylib` → the hits are gpu_178's kernel-mode inventory + sec entries_01/02's unrelated ctor prose — ZERO owners of the dylib-registration-refusal axis. UPSTREAM: PRESENT at the pin — decision content, never a PR. Fixture: corpus/fixtures/b621_perf_fixtures.rs f621_r8 (the refusal arm: a linkme member refuses the closure naming it; the normalization arm: the hyphen form matches the underscore DENY_LIST form; the clean arm: no member matches → Dylib; the fallback arm: RefusedFor degrades to the plain build, never blocks). Batch 621 / Plan 612 / Research 616. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the PROPERTY-NOT-CATEGORY refinement, same dev-dylib area one commit later, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1578 c299615, quotes byte-verified at the pin by the research reader lanes): the blanket proc-macro EXCLUSION was REMOVED because the real uncacheable condition is the HAZARD PROPERTY (debug-info enabled + is-link + apple target), not the correlating category — a STRIPPED proc-macro keeps the old cache-key shape and is safe to share (upstream test-pinned). LAW: an exclusion predicate must test the property that creates the hazard; a category name is a proxy that both over-refuses (safe members banned) and under-refuses (unsafe non-members admitted). Compose: the host's DENY_LIST is the pragmatic by-name v1 for KNOWN registration families (their loss is silent and untestable at the call site); the property test is the shape any future extension must take. Plan 612 / Research 616 / Batch 621.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
