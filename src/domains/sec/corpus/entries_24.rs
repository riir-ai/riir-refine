//! Entries slice 24 — Batch 646 (Plan 652): the mr-boxington POOL rows
//! (the staged snapshot rows at `.distill/001` §"BUILD-LANE INTEL / POOL
//! ROWS — mr-boxington", distill verdict 2026-12-20, gate `69b610bc`
//! r2 AGREE — POOL ROWS ONLY, the MARGINAL protocol: "re-clone + re-pin
//! at T0 if a batch wants them"). One suggest-only `InputValidation`
//! rule; the `rust_perf` half is `entries_227`. Lease: plan 652,
//! zed-6f69495c@m3 epoch 1798560307.
//! SOURCE: jdx/mr-boxington @ `8c0ebfe299ee5239712eb42e217b03d6384525b5`
//! (MIT + NOTICE — vendored cargo-pretty/norimel MIT; T0 blobless clone
//! `.raw/mr-boxington` at wake #2 2026-12-29T16:0xZ, HEAD == pin EXACT;
//! the verdict's pin resolves, re-verified). Dedup greps at landing HEAD
//! (`c8aab00ac`): zero owner of the digest-proves-match-not-secrecy law
//! (the constant-time `entries_01` rows own the token-COMPARISON axis —
//! cited never re-owned; no sec rule owns the shared-cache descriptor
//! digest discipline).

use crate::domains::sec::{SecFamily, SecRule};

pub(super) fn entries() -> Vec<SecRule> {
    vec![cache_key_digest_proves_match_not_secrecy()]
}

/// R(b) — the shared-cache descriptor digest law
/// (mbx `build_script.rs` `environment_digest` + the Invocation field docs).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn cache_key_digest_proves_match_not_secrecy() -> SecRule {
    SecRule {
        rule_id: "cache-key-digest-proves-match-not-secrecy".to_string(),
        family: SecFamily::InputValidation,
        sec_concept: "a key/digest stored beside a shared or remote-cache entry proves the value matched at store time and nothing about secrecy — a short or guessable value is recoverable from its digest by candidate tries (OUR INFERENCE, the rule's own reading; the source says only that values are never stored), and the descriptor itself is stored as a blob in the shared cache too, so a value the code would never log can still leak through the key it watches. THE SOURCE LAW, verbatim at the pin (jdx/mr-boxington @ `8c0ebfe299ee5239712eb42e217b03d6384525b5`, MIT — T0 blobless clone `.raw/mr-boxington`, HEAD == pin; wake #2 2026-12-29T16:0xZ): crates/mbx/src/build_script.rs, the Invocation descriptor field docs — 'The variables the script declares, each with the digest of its value or `null` when unset. Never the values: this descriptor is stored as a blob, in a shared cache too, and a script may watch a token.' + `environment_digest` — 'What the key records of one environment value: the digest of its portable spelling, so checkouts agree on it and the value itself is never stored.' (`CacheDigest::blake3(normalize_environment_value(value, mappings).as_bytes()).hash`) + the unset variable ships `null` (the test pins `descriptor[\"environment\"][UNSET]` is null) + the Cargo-provided FIXED list (`cargo_environment`: CARGO_ENCODED_RUSTFLAGS, CARGO_MANIFEST_DIR, CARGO_MANIFEST_LINKS, CARGO_MANIFEST_PATH, DEBUG, HOST, NUM_JOBS, OPT_LEVEL, PROFILE, TARGET — the implicit inputs Cargo reruns on, so the execution key must cover them even though the script never declared rerun-if-env-changed). THE LAW: keying a shared-cache entry on a digest of a secret-shaped value (a token, a credential, a URL with an embedded key) is a disclosure channel — ANY deterministic digest verifies guesses offline, at the attacker's pace, against a blob anyone with cache read can fetch; for a HIGH-entropy value the entropy is the protection and the digest only erases the length cue, but for a LOW-entropy secret the digest is a guess-checker, so the remedy is the mbx shape itself: digest for IDENTITY, and keep low-entropy secrets OUT of shared descriptors entirely (the deployer must never declare rerun-if-env-changed on one — the source's own discipline is to record only values whose exposure is acceptable). The digest's honest scope is IDENTITY (does the stored output match this input), never CONFIDENTIALITY. The portable-spelling normalization (path mappings before digesting) is the identity half done right — it makes checkouts agree WITHOUT recording where the checkout sits; the same normalization must NOT be read as making the digest safe for secret-shaped values, because normalization cannot add entropy; a deployment that must key on a secret uses a KEYED digest (a MAC with a key that never rides the shared store) — the mbx shape neither needs nor shows one, so the MAC is this rule's inference, never a source quote. REGIME: any cache/action descriptor, task manifest, CI key or search index that digests an environment value, a secret-shaped input, or a URL the process can read into a SHARED or REMOTE store. ANTI-REGIMES: digesting genuinely high-entropy opaque inputs (a source-file hash — the input is public to anyone who has the artifact anyway); a digest that never leaves the machine (local-only caches — the shared/remote posture is load-bearing); values already stored beside the digest (the digest adds nothing to attack). Rust shape: an environment → Option<digest> map in a serializable descriptor (null for unset), the portable normalization before hashing, and the field doc that names the discipline. Suggest-only (which values are secret-shaped is the deployer's knowledge). Detector: none at landing (the secret-shape × shared-cache co-residence needs the deployment posture — the B412 posture). Fixture: `fixtures/b646_sec_fixtures.rs` f646_b1–b4 (the token-in-key arm — the value absent from the descriptor, the digest present and VALUE-SENSITIVE; the unset-null arm; the portable-normalization agreement arm — two checkouts agree, the local path absent; the low-entropy recovery arm — a candidate try recovers the value, the high-entropy control does not). Batch 646 / Plan 652 / the mr-boxington distill verdict 2026-12-20 (gate `69b610bc` r2 AGREE).".to_string(),
        buggy_code: r#"// BUGGY: the build descriptor records the environment values a script
// declared with rerun-if-env-changed — VERBATIM, and the descriptor
// ships in the shared cache next to the outputs. A script that watches
// a deploy token (or a URL with a key in it) puts that value into
// every cache reader's hands.
#![allow(dead_code)]

use std::collections::BTreeMap;

#[derive(serde::Serialize)]
struct Invocation<'a> {
    kind: &'static str,
    /// The declared env vars and their values — the cache needs them to
    /// key the entry, so they ride the descriptor.
    environment: &'a BTreeMap<String, String>,
    inputs: &'a BTreeMap<String, String>,
}

fn build_descriptor(
    env: &BTreeMap<String, String>,
    inputs: &BTreeMap<String, String>,
) -> Vec<u8> {
    serde_json::to_vec(&Invocation {
        kind: "build_script",
        environment: env,
        inputs,
    })
    .expect("descriptor serializes")
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the descriptor records the DIGEST of each declared value, or
// null when unset — never the value. The digest keys the entry (the
// same value → the same digest → the same key across checkouts, after
// the portable spelling normalization), and the digest is SENSITIVE to
// the value (change the watched variable, the key changes, the cache
// misses — the identity half). The honesty the rule carries: the
// digest makes a HIGH-entropy value unreadable off the shared cache;
// it does NOT make a LOW-entropy secret safe (any deterministic digest
// verifies guesses offline) — that class stays out of shared
// descriptors entirely, or keys through a MAC whose key never rides
// the store. (compilable; the fixture drives the arms through this
// shape.)
#![allow(dead_code)]

use std::collections::BTreeMap;

/// The machine-specific checkout roots this descriptor folds away, so
/// two checkouts agree on one digest (the portable spelling).
const CHECKOUT_ROOTS: &[&str] = &["/home/dev/checkout", "/Users/dev/checkout"];

fn portable_spelling(value: &str) -> String {
    let mut owned = value.to_string();
    for root in CHECKOUT_ROOTS {
        if let Some(rest) = owned.strip_prefix(root) {
            owned = format!("<checkout>{rest}");
        }
    }
    owned
}

fn digest(bytes: &[u8]) -> [u8; 8] {
    // The fixture-grade stand-in for blake3: FNV-1a 64 — deterministic
    // and VALUE-SENSITIVE (the identity contract); the production shape
    // swaps the body for blake3, the descriptor discipline is the law.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h.to_be_bytes()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(serde::Serialize)]
struct Invocation {
    kind: String,
    /// The variables the script declares, each with the digest of its
    /// value or null when unset. Never the values: this descriptor is
    /// stored as a blob, in a shared cache too, and a script may watch
    /// a token.
    environment: BTreeMap<String, Option<String>>,
    inputs: BTreeMap<String, Option<String>>,
}

fn build_descriptor(
    env: &BTreeMap<String, Option<String>>,
) -> Vec<u8> {
    let environment: BTreeMap<String, Option<String>> = env
        .iter()
        .map(|(k, v)| {
            let d = v
                .as_deref()
                .map(|value| hex(&digest(portable_spelling(value).as_bytes())));
            (k.clone(), d)
        })
        .collect();
    serde_json::to_vec(&Invocation {
        kind: "build_script".to_string(),
        environment,
        inputs: BTreeMap::new(),
    })
    .expect("descriptor serializes")
}
"#
        .to_string(),
    }
}
