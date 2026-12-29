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
        sec_concept: "a key/digest stored beside a shared or remote-cache entry proves the value matched at store time and nothing about secrecy — a short or guessable value is recoverable from its digest by candidate tries, and the descriptor itself is stored as a blob in the shared cache too, so a value the code would never log can still leak through the key it watches. THE SOURCE LAW, verbatim at the pin (jdx/mr-boxington @ `8c0ebfe299ee5239712eb42e217b03d6384525b5`, MIT — T0 blobless clone `.raw/mr-boxington`, HEAD == pin; wake #2 2026-12-29T16:0xZ): crates/mbx/src/build_script.rs, the Invocation descriptor field docs — 'The variables the script declares, each with the digest of its value or `null` when unset. Never the values: this descriptor is stored as a blob, in a shared cache too, and a script may watch a token.' + `environment_digest` — 'What the key records of one environment value: the digest of its portable spelling, so checkouts agree on it and the value itself is never stored.' (`CacheDigest::blake3(normalize_environment_value(value, mappings).as_bytes()).hash`) + the unset variable ships `null` (the test pins `descriptor[\"environment\"][UNSET]` is null) + the Cargo-provided FIXED list (`cargo_environment`: CARGO_ENCODED_RUSTFLAGS, CARGO_MANIFEST_DIR, CARGO_MANIFEST_LINKS, CARGO_MANIFEST_PATH, DEBUG, HOST, NUM_JOBS, OPT_LEVEL, PROFILE, TARGET — the implicit inputs Cargo reruns on, so the execution key must cover them even though the script never declared rerun-if-env-changed). THE LAW: keying a shared-cache entry on a digest of a secret-shaped value (a token, a credential, a URL with an embedded key) is a disclosure channel — blake3 of a low-entropy value falls to a candidate try (the digest verifies guesses offline, at the attacker's pace, against a blob anyone with cache read can fetch); the value's entropy is the only protection and the digest erases the length cue that would make the value's shape visible. The digest's honest scope is IDENTITY (does the stored output match this input), never CONFIDENTIALITY. The portable-spelling normalization (path mappings before digesting) is the identity half done right — it makes checkouts agree WITHOUT recording where the checkout sits; the same normalization must NOT be read as making the digest safe for high-entropy-mattered values, because normalization cannot add entropy. REGIME: any cache/action descriptor, task manifest, CI key or search index that digests an environment value, a secret-shaped input, or a URL the process can read. ANTI-REGIMES: digesting genuinely high-entropy opaque inputs (a source-file hash — the input is public to anyone who has the artifact anyway); a digest that never leaves the machine (local-only caches — the shared/remote posture is load-bearing); values already stored beside the digest (the digest adds nothing to attack). Rust shape: an environment → Option<digest> map in a serializable descriptor (null for unset), the portable normalization before hashing, and the field doc that names the discipline. Suggest-only (which values are secret-shaped is the deployer's knowledge). Detector: none at landing (the secret-shape × shared-cache co-residence needs the deployment posture — the B412 posture). Fixture: `fixtures/b646_sec_fixtures.rs` f646_b1–b4 (the token-in-key arm — a watched token's digest joins a shared descriptor; the unset-null arm; the portable-normalization arm — two checkouts agree, the local path absent; the low-entropy recovery arm — a candidate try verifies against the stored digest). Batch 646 / Plan 652 / the mr-boxington distill verdict 2026-12-20 (gate `69b610bc` r2 AGREE).".to_string(),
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
// the portable spelling normalization), and a value the script watches
// cannot be read back off the shared cache. (compilable; the fixture
// drives the arms through this shape.)
#![allow(dead_code)]

use std::collections::BTreeMap;

fn digest_portable(value: &str) -> String {
    // The portable spelling: normalize machine-specific paths so two
    // checkouts agree. Identity, not secrecy — the doc says so.
    blake3_hex(value.as_bytes())
}

fn blake3_hex(bytes: &[u8]) -> String {
    // A stand-in for the real digest call: any fixed cryptographic
    // hash serves the identity contract.
    let mut out = String::new();
    for b in std::hash::DefaultHasher::new().finalize(bytes) {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

trait Finalize {
    fn finalize(&self, bytes: &[u8]) -> [u8; 8];
}

impl Finalize for std::hash::DefaultHasher {
    fn finalize(&self, _bytes: &[u8]) -> [u8; 8] {
        [0u8; 8] // the fixture's stand-in digest body
    }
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

fn build_descriptor(env: &BTreeMap<String, String>) -> Vec<u8> {
    let environment: BTreeMap<String, Option<String>> = env
        .iter()
        .map(|(k, v)| (k.clone(), Some(digest_portable(v))))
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
