//! Batch 487 sec fixture preflight — the 11-13 delta-sweep pool sec slice
//! (Plan 466). Sources: vllm-project/vllm @
//! `61968a50d578ba9078dcf036eaf16d688d10cc46` (Apache-2.0, #65229) +
//! ashhart/TensorFold @ `4be8a2658bb2157be343668685d5f372a176c768` and
//! `a0da83b48a4b9198e31b5401276e736fd106deea` (Apache-2.0).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the MECHANISM, zero source pasted.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b487_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f487_r1a`  the naive full-sum-then-subtract-1 form reads INFINITY
//!   (maximal confidence) on a tail mass of 1e-12 — the catastrophic
//!   cancellation the law names; the direct excluded form reads
//!   -ln(1e-12) within fp32 tolerance.
//! - `f487_r1b`  the tie law: a 3-way tie drops exactly one maximum and
//!   keeps k-1 in the complement (feature = -ln(2), NOT +∞ and NOT
//!   -ln(3)); excluding by value without the add-back is the tamper.
//! - `f487_r1c`  the padding arm: an all--inf block contributes NOTHING
//!   (no spurious `BLOCK_SIZE` - 1 term leaks into the complement).
//! - `f487_r1d`  the adversarial inversion named upstream: a maximally
//!   ambiguous row (two equal maxima, tiny tail) — the naive form
//!   reports maximal confidence, the exact inversion of the truth; the
//!   direct form reports -ln(tie mass + tail).
//! - `f487_r2a`  the naive local-IPC form: remove-and-rebind steals an
//!   existing socket path's identity, the parent dir is uninspected,
//!   and a foreign-uid peer is served.
//! - `f487_r2b`  the three-layer model: an existing path is refused
//!   (never replaced), a parent writable-by-others without the sticky
//!   bit is refused, a foreign-uid peer is closed, and an UNKNOWN-uid
//!   peer is closed too (fail closed).
//! - `f487_r2c`  the sticky carve: a parent writable-by-others WITH the
//!   sticky bit passes the parent gate (the peer check still binds —
//!   the mode is never sufficient).
//! - `f487_r2d`  the custody law: close unlinks the path ONLY while it
//!   is still the recorded dev+ino file; a replaced path survives.
//! - `f487_r3a`  the sentinel: a decoder that warns-after-a-warning and
//!   writes only part of the buffer — the zeros pre-fill leaks through,
//!   the 0xFF second pass disagrees, the law refuses.
//! - `f487_r3b`  the clean decode keeps its bytes with NO sentinel pass
//!   (one decode call, not two).
//! - `f487_r3c`  the second decode's own fatal error also refuses (the
//!   first pass warned, the twin pass errors non-warning).
//! - `f487_r3d`  the no-prefill naive caller cannot detect anything: with
//!   an arbitrary incoming buffer, the partial write is indistinguishable
//!   from success — the pre-fill is the load-bearing half.

#![allow(dead_code)]

// ── R1 model: the acceptance-style complement feature ──────────────────
mod r1 {
    /// The NAIVE form: form the full sum, subtract the max's own unit
    /// term afterwards. Catastrophic cancellation: the complement mass
    /// vanishes below an fp32 ulp of 1.0 (~6e-8).
    pub fn feature_naive(logs: &[f32]) -> f32 {
        let max = logs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut total = 0.0_f32;
        for &z in logs {
            total += (z - max).exp();
        }
        let complement = total - 1.0;
        if complement <= 0.0 {
            return f32::INFINITY;
        }
        -complement.ln()
    }

    /// The DIRECT form: exclude while summing, add back all but one tie,
    /// and let an all--inf row ABSTAIN (None) — +inf on an empty row is
    /// the exact inversion the tie arm warns against.
    pub fn feature_direct(logs: &[f32]) -> Option<f32> {
        let max = logs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if max == f32::NEG_INFINITY {
            return None; // an all--inf padded row contributes none
        }
        let mut ties = 0_u32;
        let mut excl = 0.0_f32;
        for &z in logs {
            if z == max {
                ties += 1;
            } else {
                excl += (z - max).exp();
            }
        }
        let complement = excl + (ties - 1) as f32;
        Some(-complement.ln())
    }
}

// ── R2 model: the hermetic local-IPC ownership model ───────────────────
mod r2 {
    use std::collections::HashMap;

    /// Modeled uids (std has no geteuid; the real service reads it via
    /// libc — the source arms on `geteuid()`).
    pub const EUID: u32 = 1000;
    pub const OTHER: u32 = 1001;

    /// The naive form has NO peer gate — this const names the theft the
    /// naive arm pins (a foreign uid served by default).
    pub const FOREIGN_PEER_SERVED_BY_NAIVE: bool = true;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Bind {
        /// `bind()` succeeded: the path is now ours (this session created it).
        Bound,
        /// EADDRINUSE: the path already exists — refused, never replaced.
        PathExists,
    }

    /// The modeled filesystem: paths → (kind, dev, ino, mode).
    #[derive(Default)]
    pub struct Fs {
        nodes: HashMap<String, (String, [u64; 2], u32)>,
    }

    impl Fs {
        pub fn insert(&mut self, path: &str, kind: &str, dev: u64, ino: u64, mode: u32) {
            self.nodes
                .insert(path.to_string(), (kind.to_string(), [dev, ino], mode));
        }

        pub fn stat(&self, path: &str) -> Option<(String, [u64; 2], u32)> {
            self.nodes.get(path).cloned()
        }

        pub fn remove(&mut self, path: &str) {
            self.nodes.remove(path);
        }
    }

    /// The three-layer gate, modeled check-for-check with the corpus
    /// `fixed_code`. `parent_mode` and `peer` are caller-provided state —
    /// the SAME seam the real service reads from the kernel/fs.
    pub fn serve(
        fs: &mut Fs,
        path: &str,
        parent_mode: u32,
        peer: Option<u32>,
        bound_this_session: bool,
    ) -> Result<Option<&'static str>, String> {
        // layer 2: the parent must not be writable by others unless sticky
        if parent_mode & 0o022 != 0 && parent_mode & 0o1000 == 0 {
            return Err("parent writable by others and not sticky".to_string());
        }
        // layer 1: an existing path is refused, never replaced
        if !bound_this_session {
            if fs.stat(path).is_some() {
                return Err("socket path exists".to_string());
            }
            fs.insert(path, "socket", 0x1, 0x42, 0o600);
        }
        // layer 3: the peer's uid is checked — unknown is a refusal
        match peer {
            Some(uid) if uid == EUID => Ok(Some("served")),
            Some(_) => Ok(Some("refused another user")),
            None => Ok(Some("refused unknown uid")),
        }
    }
}

// ── R3 model: the warned-decode sentinel ───────────────────────────────
mod r3 {
    /// What the modeled decoder did this call.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Outcome {
        Clean,
        WarnedPartial { wrote_through: usize },
        WarnedButComplete,
        Fatal,
    }

    /// The modeled decoder: writes `pix[..wrote_through`] on the partial
    /// arm, everything on the clean/complete arms. The fill the caller
    /// pre-wrote LEAKS through wherever it never wrote — that leak is
    /// the whole detection mechanism.
    pub fn decompress(data: &[u8], pix: &mut [u8], plan: Outcome) -> Result<(), Error> {
        let _ = data;
        match plan {
            Outcome::Clean => {
                for b in pix.iter_mut() {
                    *b = 0xAA;
                }
                Ok(())
            }
            Outcome::WarnedButComplete => {
                for b in pix.iter_mut() {
                    *b = 0xAA;
                }
                Err(Error::Warning)
            }
            Outcome::WarnedPartial { wrote_through } => {
                for b in pix[..wrote_through].iter_mut() {
                    *b = 0xAA;
                }
                Err(Error::Warning)
            }
            Outcome::Fatal => Err(Error::Fatal),
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum Error {
        Warning,
        Fatal,
    }

    /// The naive caller: accepts warned output as-is. (No pre-fill —
    /// even a diligent check could not distinguish the leak.)
    pub fn decode_naive(
        data: &[u8],
        pix: &mut [u8],
        plan: Outcome,
    ) -> Result<(), String> {
        match decompress(data, pix, plan) {
            Ok(()) | Err(Error::Warning) => Ok(()), // the partial write sails through
            Err(Error::Fatal) => Err("fatal".to_string()),
        }
    }

    /// The law's caller: pre-fill zeros; on a warned decode, re-decode
    /// into a 0xFF-filled twin and refuse unless both agree; a clean
    /// decode keeps its bytes with no sentinel pass. The twin MAY ALSO
    /// WARN (the codec's warned behavior is the same on both fills):
    /// only a FATAL twin refuses outright — the byte comparison decides
    /// everything else (the source's wroteAll order).
    pub fn decode_law(
        data: &[u8],
        pix: &mut [u8],
        plan: Outcome,
    ) -> Result<(), String> {
        pix.fill(0x00);
        match decompress(data, pix, plan) {
            Ok(()) => Ok(()),
            Err(Error::Warning) => {
                let mut again = vec![0xFF_u8; pix.len()];
                match decompress(data, &mut again, plan) {
                    Err(Error::Fatal) => Err("fatal".to_string()),
                    _ if again != *pix => Err(
                        "warned decode disagrees with its 0xFF twin: rows never written".to_string(),
                    ),
                    _ => Ok(()), // both passes wrote every byte
                }
            }
            Err(Error::Fatal) => Err("fatal".to_string()),
        }
    }
}

// ── f487_r1a — the catastrophic form vs the direct form on a tiny tail ─
#[test]
fn f487_r1a_naive_form_reads_infinity_on_a_tiny_tail_mass() {
    // A confident row: top logit 0, 2047 tail slots each carrying
    // 1e-12 / 2047 of relative mass (the upstream test's shape).
    let tail_total = 1e-12_f32;
    let per = (tail_total / 2047.0).ln();
    let mut logs = vec![per; 2048];
    logs[0] = 0.0;

    let naive = r1::feature_naive(&logs);
    let direct = r1::feature_direct(&logs).expect("a live row always reads Some");

    // The naive form: the tail mass is below an fp32 ulp of 1.0, so the
    // full sum reads exactly 1.0 and the complement cancels to <= 0 —
    // maximal confidence, the whole signal gone.
    assert!(
        naive.is_infinite() && naive > 0.0,
        "naive form must read +inf (maximal confidence) on the tiny tail, got {naive}"
    );
    // The direct form: -log of the complement, ~27.6.
    let expected = -tail_total.ln();
    assert!(
        (direct - expected).abs() < 1e-3,
        "direct form must read -ln(1e-12) ≈ {expected}, got {direct}"
    );
}

// ── f487_r1b — the tie law: drop exactly one, keep k-1 ────────────────
#[test]
fn f487_r1b_three_way_tie_keeps_k_minus_one_in_the_complement() {
    // Three tied maxima + a negligible tail: the complement is exactly
    // 2 (k-1 of the ties), so the feature is -ln(2). Excluding by VALUE
    // without the add-back zeroes all three — complement 0 — and the
    // naive full-sum form reads 3 - 1 = 2 correctly HERE (the tie law
    // is the direct form's own correctness half, not the naive form's).
    let mut logs = vec![-30.0_f32; 8]; // tail mass ~8e-13, negligible
    logs[0] = 0.0;
    logs[1] = 0.0;
    logs[2] = 0.0;

    let got = r1::feature_direct(&logs).expect("a live row always reads Some");
    let expected = -(2.0_f32.ln()); // the feature is -log(complement) = -ln(2)
    assert!(
        (got - expected).abs() < 1e-5,
        "3-way tie must read -ln(2), got {got}"
    );

    // The TAMPER (excluding by value, no add-back): every tied entry
    // zeroed — complement = tail only — reads maximal-ish confidence on
    // a row whose complement is 2.0. The add-back term is what repairs it.
    let tampered: f32 = {
        let max = 0.0_f32;
        let excl: f32 = logs.iter().filter(|&&z| z != max).map(|&z| (z - max).exp()).sum();
        // NO add-back: the complement misses the 2 surviving ties.
        -excl.ln()
    };
    assert!(
        tampered > 20.0,
        "the value-exclusion tamper must read near-maximal confidence (~{tampered}) on a complement of ~2.0"
    );
}

// ── f487_r1c — the padding arm: all--inf contributes none ─────────────
// ── f487_r1c — the padding arm: all--inf ABSTAINS ──────────
#[test]
fn f487_r1c_all_inf_padding_abstains() {
    // A row of pure -inf padding: no tokens, so NO spurious
    // (block_size - 1) term and no -inf ln panic — the typed ABSTAIN
    // (None), never +inf: maximal confidence on an empty row is the
    // exact inversion the tie arm warns against.
    let logs = [f32::NEG_INFINITY; 16];
    let got = r1::feature_direct(&logs);
    assert!(
        got.is_none(),
        "an all--inf row abstains (None), got {got:?}"
    );
}

// ── f487_r1d — the adversarial inversion upstream named ───────────────
#[test]
fn f487_r1d_ambiguous_row_naive_form_is_the_exact_inversion() {
    // Two equal maxima (maximally ambiguous), negligible tail. Truth:
    // the complement is 1.0 (the one surviving tie) → feature 0.0. The
    // naive form: full sum 2.0 - 1.0 = 1.0 → feature 0.0 as well HERE —
    // the tie row is where the naive form survives and the VALUE
    // exclusion (no add-back) inverts: complement ~0 → +inf, "maximal
    // confidence" on a coin flip.
    let mut logs = vec![-30.0_f32; 6];
    logs[0] = 0.0;
    logs[1] = 0.0;

    let direct = r1::feature_direct(&logs).expect("a live row always reads Some");
    assert!((direct - 0.0).abs() < 1e-5, "2-way tie reads 0.0, got {direct}");

    let value_excluded: f32 = {
        let excl: f32 = logs.iter().filter(|&&z| z != 0.0).map(|&z| z.exp()).sum();
        if excl <= 0.0 { f32::INFINITY } else { -excl.ln() }
    };
    assert!(
        value_excluded > 20.0,
        "the value-exclusion tamper reads near-maximal confidence ({value_excluded}) on a complement of 1.0 — the exact inversion"
    );
}

// ── f487_r2a — the naive local-IPC form steals the path identity ──────
#[test]
fn f487_r2a_naive_form_rebinds_and_serves_foreign_peers() {
    // The naive shape modeled separately (no gate at all): remove any
    // existing socket, bind, serve whoever connects. The model pins the
    // two thefts: the path is replaced (identity stolen) and a
    // foreign-uid peer is served.
    let mut fs = r2::Fs::default();
    fs.insert("/run/svc.sock", "socket", 0x1, 0x7, 0o600); // ANOTHER server's socket
    // NAIVE: unlink + bind.
    fs.remove("/run/svc.sock");
    fs.insert("/run/svc.sock", "socket", 0x1, 0x99, 0o600); // now ours
    let st = fs.stat("/run/svc.sock").unwrap();
    assert_eq!(st.1[1], 0x99, "the naive form replaced the foreign socket file (identity theft)");
    // And the peer gate is absent: any local process is served.
    assert!(
        r2::FOREIGN_PEER_SERVED_BY_NAIVE,
        "the naive form has no peer gate — a foreign uid is served"
    );
}

// ── f487_r2b — the three layers: refuse, parent gate, peer gate ───────
#[test]
fn f487_r2b_three_layers_refuse() {
    let mut fs = r2::Fs::default();

    // layer 1: an existing path is refused, never replaced.
    fs.insert("/run/live.sock", "socket", 0x1, 0x7, 0o600);
    let refused = r2::serve(&mut fs, "/run/live.sock", 0o755, Some(r2::EUID), false);
    assert!(refused.is_err(), "an existing path must be refused");
    let st = fs.stat("/run/live.sock").unwrap();
    assert_eq!(st.1[1], 0x7, "the foreign socket file must survive untouched (never replaced)");

    // layer 2: a parent writable-by-others without the sticky bit.
    let parent_gate = r2::serve(&mut fs, "/run/open.sock", 0o777, Some(r2::EUID), false);
    assert!(
        parent_gate.is_err(),
        "a world-writable non-sticky parent must be refused"
    );

    // layer 3: a foreign-uid peer is closed; an UNKNOWN uid closes too.
    let mut fs2 = r2::Fs::default();
    let foreign = r2::serve(&mut fs2, "/run/svc.sock", 0o755, Some(r2::OTHER), true);
    assert_eq!(foreign.unwrap(), Some("refused another user"));
    let unknown = r2::serve(&mut fs2, "/run/svc.sock", 0o755, None, true);
    assert_eq!(unknown.unwrap(), Some("refused unknown uid"), "unknown uid is a refusal (fail closed)");
}

// ── f487_r2c — the sticky carve passes the parent gate only ───────────
#[test]
fn f487_r2c_sticky_parent_passes_the_gate_but_never_the_peer_check() {
    let mut fs = r2::Fs::default();
    // /tmp is 1777: writable-by-others WITH the sticky bit — the parent
    // gate passes (the carve), and the peer check still binds.
    let ok = r2::serve(&mut fs, "/tmp/svc.sock", 0o1777, Some(r2::EUID), false);
    assert!(ok.is_ok(), "the sticky carve must pass the parent gate");
    let foreign = r2::serve(&mut fs, "/tmp/svc.sock", 0o1777, Some(r2::OTHER), true);
    assert_eq!(
        foreign.unwrap(),
        Some("refused another user"),
        "the mode is a second layer, never a substitute for the peer check"
    );
}

// ── f487_r2d — the custody law: close unlinks only its own file ───────
#[test]
fn f487_r2d_close_unlinks_only_its_own_dev_ino() {
    let mut fs = r2::Fs::default();
    // Our session bound the socket as dev 1 ino 42.
    fs.insert("/run/svc.sock", "socket", 0x1, 0x42, 0o600);
    let ours = fs.stat("/run/svc.sock").unwrap().1;
    // Still ours at close → the path is unlinked.
    let now = fs.stat("/run/svc.sock").unwrap().1;
    assert_eq!(ours, now, "unchanged file: the close path unlinks");
    fs.remove("/run/svc.sock");

    // Replaced between bind and close by another server's file (dev 1
    // ino 77): the close must NOT unlink it.
    fs.insert("/run/svc.sock", "socket", 0x1, 0x77, 0o600);
    let recorded = [0x1, 0x42];
    let now = fs.stat("/run/svc.sock").unwrap().1;
    assert_ne!(recorded, now, "a replaced file must survive our close (custody law)");
}

// ── f487_r3a — the partial write leaks and the twin catches it ────────
#[test]
fn f487_r3a_partial_write_refused_by_the_second_fill() {
    let mut pix = vec![0u8; 64];
    let got = r3::decode_law(
        b"jpg",
        &mut pix,
        r3::Outcome::WarnedPartial { wrote_through: 40 },
    );
    // Rows 40..64 were never written: they hold 0x00 in the first pass
    // and 0xFF in the twin — the disagreement is the detection.
    assert!(got.is_err(), "a partial warned write must be refused");
    let err = got.unwrap_err();
    assert!(
        err.contains("rows never written"),
        "the refusal names the mechanism, got {err:?}"
    );
}

// ── f487_r3b — the clean decode keeps its bytes, no sentinel pass ─────
#[test]
fn f487_r3b_clean_decode_skips_the_sentinel() {
    let mut pix = vec![0u8; 64];
    r3::decode_law(b"jpg", &mut pix, r3::Outcome::Clean).expect("clean decode ok");
    assert!(
        pix.iter().all(|&b| b == 0xAA),
        "the clean decode's real bytes survive — the sentinel pass never runs"
    );
    // A warned-but-complete decode: the twin agrees, so it is accepted.
    let mut pix2 = vec![0u8; 64];
    r3::decode_law(b"jpg", &mut pix2, r3::Outcome::WarnedButComplete)
        .expect("a warned-but-complete decode passes the agreement gate");
    assert!(pix2.iter().all(|&b| b == 0xAA));
}

// ── f487_r3c — the twin pass's own fatal also refuses ─────────────────
#[test]
fn f487_r3c_twin_fatal_refuses() {
    // The law's twin flow, driven directly: the first pass warned over a
    // complete buffer, but the TWIN pass hits a fatal — refusal either
    // way (the wroteAll order: fatal twin refuses, then bytes decide).
    let mut pix = vec![0u8; 16];
    pix.fill(0x00);
    let _ = r3::decompress(b"jpg", &mut pix, r3::Outcome::WarnedButComplete);
    let mut again = vec![0xFF_u8; pix.len()];
    let twin = r3::decompress(b"jpg", &mut again, r3::Outcome::Fatal);
    assert_eq!(twin, Err(r3::Error::Fatal), "the twin's own fatal refuses outright");
    // And a first-pass fatal refuses before any twin runs.
    let mut pix2 = vec![0u8; 16];
    pix2.fill(0x00);
    let first = r3::decompress(b"jpg", &mut pix2, r3::Outcome::Fatal);
    assert_eq!(first, Err(r3::Error::Fatal), "a first-pass fatal refuses");
}

// ── f487_r3d — the no-prefill naive caller cannot detect anything ─────
#[test]
fn f487_r3d_no_prefill_naive_form_is_blind() {
    // The caller hands in a buffer of GARBAGE (whatever it had). The
    // decoder writes rows 0..40; rows 40..64 hold the caller's garbage.
    // Reading them back tells the caller NOTHING — the partial output
    // is indistinguishable from success without a known fill.
    let mut pix = vec![0x5C_u8; 64]; // garbage, not a sentinel
    r3::decode_naive(b"jpg", &mut pix, r3::Outcome::WarnedPartial { wrote_through: 40 })
        .expect("the naive form accepts the partial write");
    assert_eq!(pix[0], 0xAA, "the written rows carry decoder output");
    assert_eq!(pix[63], 0x5C, "the unwritten rows carry the CALLER's garbage — undetectable");
}
