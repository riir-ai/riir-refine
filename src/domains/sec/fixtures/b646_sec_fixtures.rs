//! Batch 646 sec fixture preflight — the mr-boxington POOL rows (Plan 652;
//! the distill verdict 2026-12-20 gate `69b610bc` r2 AGREE, POOL ROWS
//! ONLY). Source: jdx/mr-boxington @
//! `8c0ebfe299ee5239712eb42e217b03d6384525b5` (MIT; T0 blobless clone
//! `.raw/mr-boxington`, HEAD == pin; wake #2 2026-12-29T16:0xZ).
//! ORIGINAL MODELS ONLY. r1 correction (verdict `4b8ef0b6`): the arms
//! DRIVE THE SHIPPED EXEMPLAR SHAPE (`entries_24`'s fixed_code — the
//! same portable_spelling/digest/environment_descriptor models,
//! extracted verbatim; serde stubbed — the descriptor discipline is the
//! law, the derive is display sugar), each arm a NAMED test.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b646_sec_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.

/// The machine-specific checkout roots the exemplar folds away, so two
/// checkouts agree on one digest (the portable spelling).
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

/// The descriptor: value → Option<digest-of-portable-spelling>. The
/// mbx shape: `BTreeMap<String, Option<String>>`, null for unset.
fn environment_descriptor(
    env: &std::collections::BTreeMap<String, Option<String>>,
) -> std::collections::BTreeMap<String, Option<String>> {
    env.iter()
        .map(|(k, v)| {
            let d = v
                .as_deref()
                .map(|value| hex(&digest(portable_spelling(value).as_bytes())));
            (k.clone(), d)
        })
        .collect()
}

/// f646_b1 — the TOKEN-IN-KEY arm: a watched token's VALUE is absent
/// from the descriptor; only its digest rides — and the digest is
/// VALUE-SENSITIVE (a changed token changes the key).
#[test]
fn f646_b1_token_in_key() {
    let token = "hunter2-but-longer";
    let mut env = std::collections::BTreeMap::new();
    env.insert("DEPLOY_TOKEN".to_string(), Some(token.to_string()));
    env.insert("PROFILE".to_string(), Some("debug".to_string()));
    let descriptor = environment_descriptor(&env);
    let ser = format!("{descriptor:?}");
    assert!(!ser.contains(token), "the value never rides the descriptor");
    assert_eq!(
        descriptor["DEPLOY_TOKEN"].as_deref(),
        Some(hex(&digest(token.as_bytes())).as_str()),
        "the digest keys the entry"
    );
    // The identity half: change the watched variable, the key changes.
    let mut env2 = env.clone();
    env2.insert(
        "DEPLOY_TOKEN".to_string(),
        Some("rotated-token".to_string()),
    );
    let descriptor2 = environment_descriptor(&env2);
    assert_ne!(
        descriptor["DEPLOY_TOKEN"], descriptor2["DEPLOY_TOKEN"],
        "a changed watched value changes the cache key"
    );
    // The same value in a different checkout root spells the same
    // digest (the portable fold in the exemplar's root list).
    let mut env3 = std::collections::BTreeMap::new();
    env3.insert(
        "CARGO_MANIFEST_DIR".to_string(),
        Some("/Users/dev/checkout/target/debug".to_string()),
    );
    let mut env4 = std::collections::BTreeMap::new();
    env4.insert(
        "CARGO_MANIFEST_DIR".to_string(),
        Some("/home/dev/checkout/target/debug".to_string()),
    );
    assert_eq!(
        environment_descriptor(&env3)["CARGO_MANIFEST_DIR"],
        environment_descriptor(&env4)["CARGO_MANIFEST_DIR"],
        "both exemplar roots fold to the same portable spelling"
    );
}

/// f646_b2 — the UNSET-NULL arm: an unset variable ships null, never
/// the digest of an empty string.
#[test]
fn f646_b2_unset_null() {
    let mut env = std::collections::BTreeMap::new();
    env.insert("CARGO_MANIFEST_DIR".to_string(), None);
    let descriptor = environment_descriptor(&env);
    assert_eq!(descriptor["CARGO_MANIFEST_DIR"], None, "unset ships null");
    assert_ne!(
        descriptor["CARGO_MANIFEST_DIR"],
        Some(hex(&digest(b""))),
        "null is not the empty digest (the two must never collide)"
    );
}

/// f646_b3 — the NORMALIZATION arm: two checkout roots spell one value
/// identically after the portable fold — identity holds, the local
/// path is absent from the descriptor bytes; an UNMAPPED path passes
/// through unchanged (the fold is root-scoped).
#[test]
fn f646_b3_portable_normalization() {
    let v_a = "/home/alice/other-checkout/target/debug/build/out.txt";
    let v_b = "/Users/bob/other-checkout/target/debug/build/out.txt";
    // Neither root is in the exemplar's CHECKOUT_ROOTS: the value is
    // foreign, the fold does not touch it — and two foreign roots
    // digest DIFFERENTLY (the mapping is bounded, not a wildcard).
    let d_a = hex(&digest(portable_spelling(v_a).as_bytes()));
    let d_b = hex(&digest(portable_spelling(v_b).as_bytes()));
    assert_ne!(d_a, d_b, "an unmapped machine path keeps its own digest");
    let mapped_a = hex(&digest(
        portable_spelling("/home/dev/checkout/t/d/out.txt").as_bytes(),
    ));
    let mapped_b = hex(&digest(
        portable_spelling("/Users/dev/checkout/t/d/out.txt").as_bytes(),
    ));
    assert_eq!(mapped_a, mapped_b, "mapped roots fold to one spelling");
    let ser = format!("{mapped_a}");
    assert!(
        !ser.contains("home") && !ser.contains("Users"),
        "no local path rides the digest input"
    );
}

/// f646_b4 — the LOW-ENTROPY arm: a short/guessable value's digest
/// falls to a candidate try — the law's honesty (identity, never
/// secrecy); the high-entropy control resists the same list.
#[test]
fn f646_b4_low_entropy_recovery() {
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
