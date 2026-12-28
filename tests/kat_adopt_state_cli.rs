//! riir-kat Issue 003 T4/T6/T8 (the refine half) — the `config
//! adopt-state` + `config get` state-stamp surface, end to end through the
//! real binary. Hermetic exactly like `kat_burn_stack`: own account dir,
//! own `.refine` root, own service URL. The declared ledger is loopback.
//! Only a mismatch can consult the alternate hosted ledger.

#![cfg(all(
    feature = "latent_retrieval",
    feature = "rust_perf",
    feature = "clippy_lints",
    feature = "kat_service",
    feature = "kat_transport"
))]

#[path = "support/hermetic_home.rs"]
mod hermetic_home;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A port nothing serves — the fail-closed oracle posture.
const CLOSED_PORT: &str = "http://127.0.0.1:9";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "riir_refine_kat_adopt_cli_{tag}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// One binary invocation, hermetic (the kat_burn_stack shape).
fn heal(dir: &Path, url: &str, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cargo-refine"))
        .current_dir(dir)
        .env("RIIR_REFINE_KAT_ACCOUNT_DIR", dir)
        .envs(hermetic_home::vars(dir))
        .env("RIIR_AUTH_ACCOUNT_DIR", dir)
        .env("RIIR_REFINE_TRAJ_ROOT", dir)
        .env("RIIR_REFINE_KAT_SERVICE_URL", url)
        .env("RIIR_REFINE_KAT_LEASE", "0")
        .args(args)
        .output()
        .expect("spawn cargo-refine");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

fn write_state(dir: &Path, rel: &str, body: &str) {
    let p = dir.join(".refine").join(rel);
    std::fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    std::fs::write(p, body).expect("write");
}

/// The hermetic local login (zero network — the key-ops-only chain).
fn login(dir: &Path) {
    let (code, text) = heal(dir, CLOSED_PORT, &["login"]);
    assert_eq!(
        code,
        Some(0),
        "hermetic login must succeed. output:\n{text}"
    );
    hermetic_home::assert_minted(&text);
}

fn ack_body(contributed: bool, hex: Option<&str>) -> String {
    format!(
        "{{\"burn_kat_total\": 7, \"contributed\": {contributed}, \"first_commitment_hex\": {}}}",
        hex.map_or("null".to_string(), |h| format!("\"{h}\""))
    )
}

/// Run the real command against a ledger that serves identity before history.
/// Keep listening until the child exits so a missing or extra request fails
/// the route assertion without leaving a blocked accept thread behind.
fn adopt_with_history(dir: &Path, hex: &str) -> (Option<i32>, String) {
    use std::time::Duration;
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let url = format!("http://{addr}");
    listener.set_nonblocking(true).unwrap();
    std::thread::scope(|scope| {
        let command = scope.spawn(|| {
            heal(
                dir,
                &url,
                &["config", "adopt-state", "devnet", "--url", &url],
            )
        });
        let mut requests = 0;
        while !command.is_finished() {
            let (mut stream, _) = match listener.accept() {
                Ok(conn) => conn,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(e) => panic!("accept: {e}"),
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut lines = BufReader::new(&stream).lines();
            let line = lines.next().unwrap().unwrap();
            assert!(lines.any(|l| l.unwrap().is_empty()));
            let body = match requests {
                0 => {
                    assert_eq!(line, "GET / HTTP/1.1");
                    format!(
                        r#"{{"service":"kat","env":"devnet","ledger_id":"{}"}}"#,
                        "ab".repeat(32)
                    )
                }
                1 => {
                    let acct = line
                        .strip_prefix("GET /history?acct=")
                        .and_then(|s| s.strip_suffix("&limit=1 HTTP/1.1"))
                        .expect("one account history row");
                    assert!(acct.len() == 32 && acct.bytes().all(|b| b.is_ascii_hexdigit()));
                    format!(
                        r#"{{"account_id":"{acct}","balance_micro":0,"granted":true,"burn":null,
                        "contributed":true,"first_commitment_hex":"{hex}","events":[],
                        "events_total":0,"events_truncated":false,"receipts":[],
                        "receipts_total":0,"receipts_truncated":false,"receipts_total_matching":0,
                        "purchases":[],"purchases_total":0,"purchases_truncated":false}}"#
                    )
                }
                _ => panic!("unexpected additional oracle request: {line}"),
            };
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            requests += 1;
        }
        let result = command.join().unwrap();
        assert_eq!(requests, 2, "expected identity and history: {}", result.1);
        result
    })
}

/// T6: `config get` names every state file's network stamp — the UNSTAMPED
/// pre-split set with the adopt-state remedy, the stamped per-net set with
/// its host.
#[test]
fn config_get_names_the_state_stamps() {
    let dir = scratch("get");
    write_state(&dir, "kat_charge.json", "{\"charged_kat\": 5}");
    write_state(
        &dir,
        "net/devnet.gist.rs/kat_charge.json",
        "{\"charged_kat\": 1, \"service_host\": \"devnet.gist.rs\", \"ledger_id\": \"0123456789abcdef\"}",
    );
    let (code, text) = heal(&dir, CLOSED_PORT, &["config", "get"]);
    assert_eq!(code, Some(0), "config get is a pure read. output:\n{text}");
    assert!(
        text.contains("UNSTAMPED"),
        "the flat file must flag: {text}"
    );
    assert!(
        text.contains("adopt-state"),
        "the remedy must be named: {text}"
    );
    assert!(
        text.contains("last written against `devnet.gist.rs`"),
        "the stamped net-dir file must name its host: {text}"
    );
    assert!(
        text.contains("01234567…"),
        "the ledger id prefix must show: {text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// T4: a no-oracle file (the charge book) is REFUSED for adoption — never
/// guessed into a net — and stays exactly where it was.
#[test]
fn adopt_state_refuses_no_oracle_files_and_keeps_them() {
    let dir = scratch("refuse");
    write_state(&dir, "kat_charge.json", "{\"charged_kat\": 5}");
    let (code, text) = heal(
        &dir,
        CLOSED_PORT,
        &["config", "adopt-state", "devnet", "--url", CLOSED_PORT],
    );
    assert_eq!(code, Some(2), "a refused file must exit 2. output:\n{text}");
    assert!(
        text.contains("REFUSED kat_charge.json"),
        "the refusal must name the file: {text}"
    );
    assert!(
        text.contains("no server-truth fields"),
        "the reason must be the no-oracle law: {text}"
    );
    assert!(
        dir.join(".refine").join("kat_charge.json").is_file(),
        "the refused file must stay in place"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// T4 `--discard`: the quarantine move — files land under
/// `.refine/quarantine/` with `.bak` copies, nothing deleted, exit 0
/// without any network (the dead URL proves discard never dials).
#[test]
fn adopt_state_discard_quarantines_everything() {
    let dir = scratch("discard");
    write_state(&dir, "kat_burn_ack.json", &ack_body(true, Some("ab12")));
    write_state(&dir, "kat_charge.json", "{\"charged_kat\": 5}");
    let (code, text) = heal(
        &dir,
        CLOSED_PORT,
        &[
            "config",
            "adopt-state",
            "devnet",
            "--discard",
            "--url",
            CLOSED_PORT,
        ],
    );
    assert_eq!(code, Some(0), "discard is a local move. output:\n{text}");
    assert!(text.contains("quarantined 2 file(s)"), "{text}");
    assert!(
        !dir.join(".refine").join("kat_charge.json").exists(),
        "the flat original must be GONE (moved, not copied)"
    );
    let q = dir.join(".refine").join("quarantine");
    assert!(q.join("kat_charge.json").is_file(), "the moved copy");
    assert!(q.join("kat_charge.json.bak").is_file(), "the .bak twin");
    assert!(q.join("kat_burn_ack.json.bak").is_file(), "the ack .bak");
    let _ = std::fs::remove_dir_all(&dir);
}

/// T4's happy path: the mock oracle's contribution row MATCHES the ack's
/// first commitment → the file ADOPTS into the declared net's dir (the
/// loopback `--url` override's port-less net key, the burn-stack law), the
/// charge book in the same run still refuses without its own oracle read.
#[test]
fn adopt_state_oracle_match_adopts_into_the_net_dir() {
    let dir = scratch("adopt");
    login(&dir);
    write_state(&dir, "kat_burn_ack.json", &ack_body(true, Some("ab12cd34")));
    write_state(&dir, "kat_charge.json", "{\"charged_kat\": 5}");
    let (code, text) = adopt_with_history(&dir, "ab12cd34");
    assert!(
        text.contains("adopted kat_burn_ack.json"),
        "the matching ack must adopt. output:\n{text}"
    );
    assert_eq!(
        code,
        Some(2),
        "the refused charge book keeps the run at exit 2. output:\n{text}"
    );
    assert!(
        text.lines()
            .any(|l| l.contains("REFUSED kat_charge.json") && l.contains("--discard")),
        "{text}"
    );
    let dest = dir
        .join(".refine")
        .join("net")
        .join("127.0.0.1")
        .join("kat_burn_ack.json");
    assert!(dest.is_file(), "the adopted file must land in the net dir");
    assert!(
        !dir.join(".refine").join("kat_burn_ack.json").exists(),
        "the flat original must be gone"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The declared ledger answers but its commitment does not match.
#[test]
fn adopt_state_names_the_other_net_on_a_mismatch() {
    let dir = scratch("wrongnet");
    login(&dir);
    write_state(&dir, "kat_burn_ack.json", &ack_body(true, Some("ff99")));
    let (code, text) = adopt_with_history(&dir, "ab12cd34");
    // The other net is the REAL https://mainnet.gist.rs here — the lazy
    // pass checks it. An offline box yields the discard-only refusal
    // (fail-closed); a connected box may yield belongs-to. Both refuse —
    // assert the refusal + the file's survival, not the network's shape.
    assert_eq!(code, Some(2), "a mismatch must refuse. output:\n{text}");
    assert!(
        text.lines().any(|line| {
            line.contains("REFUSED kat_burn_ack.json")
                && line.contains("--discard")
                && (line.contains("devnet answered, no match")
                    || line.contains("belongs to mainnet"))
        }),
        "{text}"
    );
    assert!(
        dir.join(".refine").join("kat_burn_ack.json").is_file(),
        "the refused file must stay in place"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// T11: `--net` is one-invocation sugar — it selects the URL the command
/// resolves (visible through `config get`'s active line) and refuses a
/// non-alias value at parse time. Posture-aware (issue 163): the sugar
/// resolves the HOSTED devnet url, so pinned builds refuse it at the URL
/// seam — the conflict posture names the overlap, a single pin names the
/// pin; only the unpinned (shipped) build shows the selection. The
/// parse-refusal arms are posture-independent.
#[test]
fn net_flag_selects_the_invocation_net() {
    let dir = scratch("netflag");
    let allowed = riir_refine::kat_net_pin::pinned_allowed_hosts();
    let (code, text) = heal(&dir, CLOSED_PORT, &["--net", "devnet", "config", "get"]);
    match allowed.as_deref() {
        Some([]) => {
            assert_eq!(code, Some(2), "output:\n{text}");
            assert!(
                text.contains("at most one pin"),
                "the conflict posture names the overlap: {text}"
            );
        }
        Some([_]) | Some([_, ..]) => {
            assert_eq!(code, Some(2), "output:\n{text}");
            assert!(
                text.contains("net pin"),
                "a single pin refuses the other net: {text}"
            );
        }
        None => {
            assert_eq!(code, Some(0), "output:\n{text}");
            assert!(
                text.contains("net: this invocation targets devnet"),
                "the sugar line must print: {text}"
            );
            assert!(
                text.contains("https://devnet.gist.rs"),
                "config get must show the selected URL as active: {text}"
            );
        }
    }
    let (code, text) = heal(&dir, CLOSED_PORT, &["--net", "bogus", "config", "get"]);
    assert_eq!(code, Some(2), "a non-alias must refuse: {text}");
    let (code, text) = heal(&dir, CLOSED_PORT, &["config", "adopt-state", "testnet"]);
    assert_eq!(
        code,
        Some(2),
        "the torn-down testnet must not be adoptable: {text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
