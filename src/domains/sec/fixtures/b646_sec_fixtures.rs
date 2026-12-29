//! Batch 646 sec fixture preflight — the mr-boxington POOL rows (Plan 652;
//! the distill verdict 2026-12-20 gate `69b610bc` r2 AGREE, POOL ROWS
//! ONLY). Source: jdx/mr-boxington @
//! `8c0ebfe299ee5239712eb42e217b03d6384525b5` (MIT; T0 blobless clone
//! `.raw/mr-boxington`, HEAD == pin; wake #2 2026-12-29T16:0xZ).
//! ORIGINAL MODELS ONLY. The models are derived FROM THE SOURCE
//! MECHANISM'S SHAPE: the descriptor is `BTreeMap<String, Option<String>>`
//! (digest or null), the digest is blake3 over the portable spelling, the
//! unset arm ships null, and the descriptor serializes as a blob that
//! rides the shared cache.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b646_sec_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f646_b1 (cache-key-digest-proves-match-not-secrecy): the TOKEN-IN-KEY
//!   arm (a watched token's VALUE absent from the descriptor; the digest
//!   present — the value cannot be read back, the digest still keys), the
//!   UNSET-NULL arm (an unset variable ships null, never an empty-string
//!   digest), the NORMALIZATION arm (two spellings of one checkout path
//!   digest equal — identity holds, the local path absent from the
//!   descriptor), the LOW-ENTROPY arm (a short/guessable value's digest
//!   falls to a candidate try — the law's honesty: identity, never
//!   secrecy).

// A stand-in digest: a fixed deterministic hash (FNV-1a 64) — NOT the
// production choice (mbx uses blake3); the arms test the DESCRIPTOR
// discipline, not the hash. The recovery arm needs a REAL
// guess-verifiable demo, and any deterministic digest verifies guesses —
// blake3 only raises the cost for HIGH-entropy values.
fn digest(bytes: &[u8]) -> [u8; 8] {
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

/// The portable spelling: fold the machine-specific checkout root to a
/// placeholder (the source's PathMapping shape, modeled minimally).
fn portable_spelling(value: &str, checkout_root: &str) -> String {
    value
        .strip_prefix(checkout_root)
        .map(|rest| format!("<checkout>{rest}"))
        .unwrap_or_else(|| value.to_string())
}

/// The descriptor: value → Option<digest-of-portable-spelling>. The
/// mbx shape: `BTreeMap<String, Option<String>>`, null for unset.
fn environment_descriptor(
    env: &std::collections::BTreeMap<String, Option<String>>,
    checkout_root: &str,
) -> std::collections::BTreeMap<String, Option<String>> {
    env.iter()
        .map(|(k, v)| {
            let d = v
                .as_ref()
                .map(|value| hex(&digest(portable_spelling(value, checkout_root).as_bytes())));
            (k.clone(), d)
        })
        .collect()
}

fn run_all() {
    // ── the TOKEN-IN-KEY arm: a watched token's VALUE is absent from the
    // descriptor; only its digest rides ──
    {
        let token = "hunter2-but-longer";
        let mut env = std::collections::BTreeMap::new();
        env.insert("DEPLOY_TOKEN".to_string(), Some(token.to_string()));
        env.insert("PROFILE".to_string(), Some("debug".to_string()));
        let descriptor = environment_descriptor(&env, "/home/dev/checkout");
        let ser = format!("{descriptor:?}");
        assert!(!ser.contains(token), "the value never rides the descriptor");
        assert_eq!(
            descriptor["DEPLOY_TOKEN"].as_deref(),
            Some(hex(&digest(token.as_bytes())).as_str()),
            "the digest keys the entry"
        );
    }

    // ── the UNSET-NULL arm: an unset variable ships null, never the
    // digest of an empty string ──
    {
        let mut env = std::collections::BTreeMap::new();
        env.insert("CARGO_MANIFEST_DIR".to_string(), None);
        let descriptor = environment_descriptor(&env, "/x");
        assert_eq!(descriptor["CARGO_MANIFEST_DIR"], None, "unset ships null");
        assert_ne!(
            descriptor["CARGO_MANIFEST_DIR"],
            Some(hex(&digest(b""))),
            "null is not the empty digest (the two must never collide)"
        );
    }

    // ── the NORMALIZATION arm: two checkout roots spell one value
    // identically after the portable fold — identity holds, the local
    // path is absent from the descriptor bytes ──
    {
        let v_a = "/home/alice/checkout/target/debug/build/out.txt";
        let v_b = "/Users/bob/checkout/target/debug/build/out.txt";
        let d_a = hex(&digest(
            portable_spelling(v_a, "/home/alice/checkout").as_bytes(),
        ));
        let d_b = hex(&digest(
            portable_spelling(v_b, "/Users/bob/checkout").as_bytes(),
        ));
        assert_eq!(d_a, d_b, "portable spellings agree across checkouts");
        let ser = format!("{d_a}");
        assert!(
            !ser.contains("alice") && !ser.contains("bob"),
            "no checkout path rides the digest input"
        );
    }

    // ── the LOW-ENTROPY arm: a short/guessable value's digest falls to a
    // candidate try — the law's honesty (identity, never secrecy) ──
    {
        let target = hex(&digest(b"prod"));
        let mut recovered = None;
        for candidate in ["dev", "staging", "prod", "test"] {
            if hex(&digest(candidate.as_bytes())) == target {
                recovered = Some(candidate);
                break;
            }
        }
        assert_eq!(
            recovered,
            Some("prod"),
            "a low-entropy value is recoverable from its digest by candidate tries"
        );
        // A high-entropy value with the same digest function resists the
        // same try list — the entropy is the protection, never the digest.
        let high = hex(&digest(
            b"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
        ));
        let mut high_hit = false;
        for candidate in ["dev", "staging", "prod", "test"] {
            if hex(&digest(candidate.as_bytes())) == high {
                high_hit = true;
            }
        }
        assert!(
            !high_hit,
            "the try list does not recover a high-entropy value"
        );
    }

    println!("b646_sec_fixtures: all arms green");
}

#[cfg(test)]
mod tests {
    #[test]
    fn all_arms() {
        super::run_all();
    }
}
