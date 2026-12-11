//! riir-refine Issue 276 (seal-sprints sprint!462 T3, owner call): the
//! riir.ai identity gate at the REAL binary's process boundary.
//!
//! Account-plane commands (`login` — both arms, `account`, `totp`) refuse a
//! foreign hosted service URL with exit 2 BEFORE any account load, prompt,
//! or network call; the refusal names the dapps-isolation reason and the
//! dev escape. The owner-key plane (`admin call`) proves its T3 exemption:
//! the gate does not sit on its path — it fails on its OWN terms (the
//! missing bearer), never with the identity refusal. And the escape env
//! opens a staging host, loudly passing the gate.
//!
//! Feature row: the gate acts only under `kat_service` (where the command
//! URL seam compiles), so the `[[test]]` row pins it. Arms are offline: the
//! hermetic home isolates the key/record plane, and every refusal fires
//! before any dial.

#[path = "support/hermetic_home.rs"]
mod hermetic_home;

use std::path::{Path, PathBuf};
use std::process::Command;

/// The measured incident URL — the sealmax ledger (riir-dapps 462): hosted,
/// outside the riir.ai family, non-loopback. The exact shape the gate
/// exists for.
const FOREIGN_URL: &str = "https://mainnet.sealmax.online";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "riir_refine_identity_gate_{tag}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// One binary invocation, hermetic: its own account dir, its own HOME (the
/// key plane never touches the box's SSH identity), the foreign service
/// URL, and the lease kill switch so nothing but the gate under test
/// decides the run's fate.
fn run(dir: &Path, extra_env: &[(&str, &str)], args: &[&str]) -> (Option<i32>, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-refine"));
    cmd.current_dir(dir)
        .env("RIIR_REFINE_KAT_ACCOUNT_DIR", dir)
        .envs(hermetic_home::vars(dir))
        .env("RIIR_AUTH_ACCOUNT_DIR", dir)
        .env("RIIR_REFINE_TRAJ_ROOT", dir)
        .env("RIIR_REFINE_KAT_SERVICE_URL", FOREIGN_URL)
        .env("RIIR_REFINE_KAT_LEASE", "0")
        .env("RIIR_REFINE_UPDATE_CHECK", "0")
        // Plan 342's run-start corpus refresh dials BEFORE the command
        // dispatch (its own lane, not the identity plane) — demote it so
        // the run's only URL use is the gate under test.
        .env("RIIR_REFINE_AUTO_CORPUS", "0")
        .args(args);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("spawn cargo-refine");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

fn assert_identity_refusal(code: Option<i32>, text: &str) {
    assert_eq!(
        code,
        Some(2),
        "the identity refusal exits 2. output:\n{text}"
    );
    // T2: the reason verbatim — dapps never share an identity.
    assert!(
        text.contains("signs in to riir.ai only"),
        "the refusal must name the isolation reason. output:\n{text}"
    );
    assert!(
        text.contains("mainnet.sealmax.online"),
        "the refusal names the refused URL. output:\n{text}"
    );
    assert!(
        text.contains("RIIR_REFINE_KAT_IDENTITY_HOSTS_ALLOW"),
        "the refusal names the dev escape. output:\n{text}"
    );
}

#[test]
fn login_refuses_a_foreign_host_before_any_local_or_network_work() {
    let dir = scratch("login");
    let (code, text) = run(&dir, &[], &["kat", "login"]);
    assert_identity_refusal(code, &text);
    // The gate fired at ENTRY: no key was minted or adopted, no summary
    // printed — the local identity plane was never touched.
    assert!(
        !text.contains("account key generated"),
        "login must refuse before minting. output:\n{text}"
    );
    assert!(
        !text.contains("adopted IN PLACE"),
        "login must refuse before adopting. output:\n{text}"
    );
}

#[test]
fn login_provider_arm_refuses_a_foreign_host_before_the_device_flow() {
    let dir = scratch("login_provider");
    // Non-tty: without the gate, the provider arm would fail LATER on the
    // device flow's client id (after reading the service info at the
    // foreign host — the exact early dial the gate must precede). With the
    // gate it refuses at entry.
    let (code, text) = run(&dir, &[], &["kat", "login", "--provider", "github"]);
    assert_identity_refusal(code, &text);
    assert!(
        !text.contains("client id"),
        "the gate must fire before the provider flow's own refusals. output:\n{text}"
    );
}

#[test]
fn account_refuses_a_foreign_host_before_the_account_load() {
    let dir = scratch("account");
    let (code, text) = run(&dir, &[], &["kat", "account"]);
    assert_identity_refusal(code, &text);
    // The gate precedes the account load — the hermetic dir holds no
    // account, and the refusal must not depend on (or leak) that state.
    assert!(
        !text.contains("run `cargo refine login` first"),
        "the identity refusal must not be an account-load error. output:\n{text}"
    );
}

#[test]
fn totp_refuses_a_foreign_host() {
    let dir = scratch("totp");
    let (code, text) = run(&dir, &[], &["kat", "totp", "enroll"]);
    assert_identity_refusal(code, &text);
    assert!(
        !text.contains("run `cargo refine login` first"),
        "the gate precedes the account load. output:\n{text}"
    );
}

#[test]
fn the_admin_owner_plane_is_exempt_by_construction() {
    // T3: `admin call` against an instance host is NOT the identity gate's
    // business — the owner administers instances. Hermetic proof: without
    // any bearer secret the admin lane fails on its OWN terms, and the
    // identity refusal never appears.
    let dir = scratch("admin");
    // `admin` is a TOP-LEVEL verb (`cargo refine admin call …`), never a
    // `kat` subcommand — `kat admin …` parses as the balance verb with
    // stray paths (which the gate refuses, correctly).
    let (code, text) = run(&dir, &[], &["admin", "call", "GET", "/admin/crank/daily"]);
    assert!(
        !text.contains("signs in to riir.ai only"),
        "the admin plane must not pass the identity gate. output:\n{text}"
    );
    assert_ne!(code, Some(0), "no secret, no network — it cannot succeed");
    assert!(
        text.contains("admin call"),
        "the failure is the admin lane's own. output:\n{text}"
    );
}

#[test]
fn the_dev_escape_opens_a_staging_host_and_passes_the_gate() {
    let dir = scratch("escape");
    // With the escape naming the foreign host, the gate passes: `account`
    // proceeds past the gate and fails on its own terms (no account in the
    // hermetic home — exit 1, the no-account line), never with the identity
    // refusal, and with no dial (the account load exits first).
    let (code, text) = run(
        &dir,
        &[(
            "RIIR_REFINE_KAT_IDENTITY_HOSTS_ALLOW",
            "mainnet.sealmax.online",
        )],
        &["kat", "account"],
    );
    assert!(
        !text.contains("signs in to riir.ai only"),
        "the escape must open the gate. output:\n{text}"
    );
    assert_eq!(
        code,
        Some(1),
        "past the gate, the run continues to the account load. output:\n{text}"
    );
    assert!(
        text.contains("run `cargo refine login` first"),
        "the flow reached the account plane. output:\n{text}"
    );
}
