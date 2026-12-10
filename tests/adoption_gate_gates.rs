//! Issue 220 / katgpt-rs Plan 633 T1 — the adoption-gate consumer seam's
//! gate battery (required-features = adoption_gate; a default-posture run
//! compiles this to nothing, so the repo-birth `#![cfg]` + the
//! required-features row land in the SAME commit).
//!
//! G1 is the pre-registered bar: a seeded synthetic outcome stream
//! replays through the consumer seam (JSONL rows → replay → the
//! producer's decide) **bit-identically to the producer fixture
//! verdicts** — the exact f64 numbers from
//! `katgpt_core::adoption_gate`'s `degraded_challenger_keeps_incumbent`
//! and `genuine_improvement_adopts_and_ties_keep` fixtures.
//! SYNTHETIC gate-mechanics only — never quotable as serving quality
//! (the 976-corpus lesson).

#![cfg(feature = "adoption_gate")]

use std::path::PathBuf;

use katgpt_core::adoption_gate::{AdoptionDecision, DEFAULT_ADOPTION_ALPHA};

use riir_refine::adoption_gate::{AdoptionWindow, GateVerdict, SEAT_TAG, SeatSwapVerdict};

/// A scratch repo root (a pid-scoped temp dir — the shared-temp-path
/// law: another PROCESS running the same test must never share the path).
fn scratch_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "i220_gates_{}_{}_{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("scratch dir creates");
    dir
}

/// Record a synthetic outcome under `tag` with payload `pN` — the digest
/// seam's identity (the same tag + payload = the same outcome).
fn record(window: &mut AdoptionWindow, tag: &str, accepted: bool, payload: &str) {
    window.record(tag, accepted, payload, None, None, None);
}

/// G1 — the EXACT producer-fixture replay through the seam: the same
/// ingest sequence the producer fixture uses (accepted outcomes in one
/// order, rejected after; stride-5 audit) replayed as window rows, then
/// the DEMOTE challenger over the corresponding slice. The producer
/// fixture's challenger carried one out-of-window novel output, which a
/// minus-tag challenger cannot express (every seam row is window rows) —
/// disclosed; the NUMBERS that are representable are pinned bit-exactly:
/// retained is the producer fixture's own headline `8/12`, repeated is
/// the seam composition's `1/9`, and the score is the producer scorer's
/// own f64 expression (this seam calls the producer's `decide` — the
/// expression tree cannot drift). Decision Keep, same direction as the
/// producer fixture.
#[test]
fn g1_seam_replays_producer_fixture_numbers() {
    let root = scratch_root("g1_exact");
    let mut w = AdoptionWindow::load(&root).expect("empty window loads");
    // Ingest order pins the audit: 9 core accepted (1-9), 5 leaving
    // accepted (10-14) → the 5th (core) and 10th (leaving) accepted
    // outcomes file to audit → T-accepted: core 8, leaving 4 = 12 (the
    // producer fixture's 12). Rejected: 1 core + 1 leaving → 2 T-rejected
    // (the producer fixture's 2).
    for i in 0..9 {
        record(&mut w, "core", true, &format!("acc:{i}"));
    }
    for i in 0..5 {
        record(&mut w, "leaving", true, &format!("lv:{i}"));
    }
    record(&mut w, "core", false, "rej-core");
    record(&mut w, "leaving", false, "rej-leaving");
    // Reload — the replay path the gate actually takes.
    let w2 = AdoptionWindow::load(&root).expect("reload");
    assert_eq!(w2.row_count(), 16);
    // The demote of `leaving`: challenger = window minus leaving = 8
    // accepted + 1 rejected → retained 8/12 (the producer fixture's
    // headline), repeated 1/9, score the scorer's own expression → Keep.
    let verdict = match w2.demote_verdict("leaving", DEFAULT_ADOPTION_ALPHA) {
        GateVerdict::Refuse(v) => v,
        other => panic!("the leaving demote must refuse, got {other:?}"),
    };
    assert_eq!(verdict.retained, 8.0 / 12.0);
    assert_eq!(verdict.repeated, 1.0 / 9.0);
    let expected_score =
        (1.0 - DEFAULT_ADOPTION_ALPHA) * (8.0 / 12.0) + DEFAULT_ADOPTION_ALPHA * (1.0 - 1.0 / 9.0);
    assert_eq!(verdict.score, expected_score);
    assert_eq!(verdict.decision, AdoptionDecision::Keep);
    // The empty-challenger case: a window where ONE tag owns every row —
    // demoting it leaves no rows: retained 0, repeated 0, score
    // (1-α)·0 + α·1 = 0.5 < the incumbent → Keep.
    let root2 = scratch_root("g1_empty_challenger");
    let mut w3 = AdoptionWindow::load(&root2).expect("empty window loads");
    for i in 0..12 {
        record(&mut w3, "r", true, &format!("acc:{i}"));
    }
    record(&mut w3, "r", false, "rej:0");
    let w4 = AdoptionWindow::load(&root2).expect("reload");
    let all = match w4.demote_verdict("r", DEFAULT_ADOPTION_ALPHA) {
        GateVerdict::Refuse(v) => v,
        other => panic!("the core demote must refuse, got {other:?}"),
    };
    assert_eq!(all.retained, 0.0);
    assert_eq!(all.repeated, 0.0);
    assert_eq!(all.score, 0.5);
    std::fs::remove_dir_all(&root2).ok();
    std::fs::remove_dir_all(&root).ok();
}

/// G1 — the producer's `genuine_improvement_adopts` shape through the
/// demote seam: demoting a tag whose rows are PURE REJECTED outputs
/// strictly RAISES the challenger (removing rejects raises the score) —
/// the gate ADOPTS the demote, pins the tie rule's effect, and the
/// numbers must match the producer scorer's arithmetic exactly.
#[test]
fn g1_demoting_a_pure_reject_adopts() {
    let root = scratch_root("g1_adopt");
    let mut w = AdoptionWindow::load(&root).expect("empty window loads");
    // 8 accepted under `core` (audit holds out the 5th), 2 rejected under
    // `bad`.
    for i in 0..8 {
        record(&mut w, "core", true, &format!("acc:{i}"));
    }
    for j in 0..2 {
        record(&mut w, "bad", false, &format!("rej:{j}"));
    }
    // Demote `bad`: the challenger = the window minus the 2 rejected rows
    // → retained = 1.0 (all accepted kept), repeated = 0 → score 1.0;
    // the incumbent scored (1-α)·1 + α·(1 - 2/…T-rejected share)…
    // Producer arithmetic: incumbent retained = 1.0; incumbent outputs =
    // T-accepted + T-rejected; with 8 accepted at stride 5 → 7th rejected?
    // No: accepted 8 → the 5th is audited → 7 T-accepted; 2 T-rejected.
    // incumbent repeated = 2/9. challenger repeated = 0/7. challenger
    // score = 0.5·1 + 0.5·1 = 1.0 > incumbent — Adopt, numbers pinned.
    let verdict = match w.demote_verdict("bad", DEFAULT_ADOPTION_ALPHA) {
        GateVerdict::Proceed(v) => v,
        other => panic!("demoting a pure-reject rule should PROCEED (adopt), got {other:?}"),
    };
    assert_eq!(verdict.retained, 1.0);
    assert_eq!(verdict.repeated, 0.0);
    assert_eq!(verdict.score, 1.0);
    std::fs::remove_dir_all(&root).ok();
}

/// G2's on-posture half + the demote refusal path: demoting a rule that
/// was CARRYING accepted fixes drops `retained` → Keep → REFUSE. Also
/// pins the abstain posture (an empty window never blocks).
#[test]
fn demote_gate_refuses_a_carrying_rule_and_abstains_on_no_evidence() {
    let root = scratch_root("demote_refuse");
    let mut w = AdoptionWindow::load(&root).expect("empty window loads");
    // Abstain first — the empty window.
    assert_eq!(
        w.demote_verdict("anything", DEFAULT_ADOPTION_ALPHA),
        GateVerdict::Abstain
    );
    // The rule under demotion carries 5 accepted fixes; the rest of the
    // window carries 7 accepted + 1 rejected.
    for i in 0..5 {
        record(&mut w, "carrier", true, &format!("c:{i}"));
    }
    for i in 0..7 {
        record(&mut w, "other", true, &format!("o:{i}"));
    }
    record(&mut w, "other", false, "o-rej:0");
    // Reload — the gate's real read path.
    let w2 = AdoptionWindow::load(&root).expect("reload");
    match w2.demote_verdict("carrier", DEFAULT_ADOPTION_ALPHA) {
        GateVerdict::Refuse(v) => {
            // Challenger = window minus the carrier: retained 7/…T, the
            // exact split is the scorer's; assert the DIRECTION + Keep.
            assert_eq!(v.decision, AdoptionDecision::Keep);
            assert!(
                v.retained < 1.0,
                "dropping the carrier must drop retained, got {}",
                v.retained
            );
        }
        other => panic!("demoting a carrying rule must refuse, got {other:?}"),
    }
    // A foreign rule abstains (no rows) even though evidence exists.
    assert_eq!(
        w2.demote_verdict("ghost", DEFAULT_ADOPTION_ALPHA),
        GateVerdict::Abstain
    );
    std::fs::remove_dir_all(&root).ok();
}

/// The readmit gate: a rule whose history repeats a known-rejected output
/// is REFUSED; a clean-history rule PROCEEDS; a rule with no rows
/// abstains. This is the never-double-file law's consumer face: the same
/// (tag, payload) recorded twice files ONCE (the second record is a
/// no-op), so the repeated metric reads the RING, not the file.
#[test]
fn readmit_gate_refuses_repeats_and_abstains_without_rows() {
    let root = scratch_root("readmit");
    let mut w = AdoptionWindow::load(&root).expect("empty window loads");
    assert_eq!(
        w.readmit_verdict("x", DEFAULT_ADOPTION_ALPHA),
        GateVerdict::Abstain
    );
    // The rule's history: 2 accepted, 1 rejected.
    record(&mut w, "x", true, "x-acc:0");
    record(&mut w, "x", true, "x-acc:1");
    record(&mut w, "x", false, "x-rej:0");
    // Never-double-file: the SAME outcome again is a no-op (one row).
    record(&mut w, "x", false, "x-rej:0");
    assert_eq!(w.row_count(), 3, "the duplicate outcome must not append");
    // The demoted-period window ALSO carries other rules' outcomes so the
    // rings are non-empty (the readmit scores against the current window).
    record(&mut w, "y", true, "y-acc:0");
    let w2 = AdoptionWindow::load(&root).expect("reload");
    match w2.readmit_verdict("x", DEFAULT_ADOPTION_ALPHA) {
        GateVerdict::Refuse(v) => {
            assert!(v.repeated > 0.0, "the rejected row must read as a repeat")
        }
        other => panic!("a repeat-history readmit must refuse, got {other:?}"),
    }
    // A clean-history rule proceeds.
    record(&mut w, "z", true, "z-acc:0");
    let w3 = AdoptionWindow::load(&root).expect("reload");
    match w3.readmit_verdict("z", DEFAULT_ADOPTION_ALPHA) {
        GateVerdict::Proceed(_) => {}
        other => panic!("a clean readmit must proceed, got {other:?}"),
    }
    std::fs::remove_dir_all(&root).ok();
}

/// The seat head-swap watch: rows carry the build fingerprint; a build
/// whose rows repeat known-rejected outputs STANDS DOWN; a clean or
/// unseen build proceeds/no-evidence.
#[test]
fn seat_swap_watch_stands_down_on_regression_evidence() {
    let root = scratch_root("seat_swap");
    let mut w = AdoptionWindow::load(&root).expect("empty window loads");
    // Head A produced: 2 accepted, 1 rejected. Head B produced: 1
    // accepted + a REPEAT of head A's rejected payload (the regression
    // class). The repeat must carry head B's tag-build but a DISTINCT
    // payload (a different outcome identity) — otherwise the dedup eats
    // it. The regression signal for the watch is head B's row sitting in
    // the REJECTED ring: record head B's pick as REJECTED (the verifier
    // reverted it) — that row IS the repeat evidence.
    let build_row = |w: &mut AdoptionWindow, build: &str, accepted: bool, payload: &str| {
        w.record(SEAT_TAG, accepted, payload, Some(build), None, None);
    };
    build_row(&mut w, "headA", true, "pickA0");
    build_row(&mut w, "headA", true, "pickA1");
    build_row(&mut w, "headA", false, "pickA2");
    assert_eq!(
        w.seat_swap_verdict("headC"),
        SeatSwapVerdict::NoEvidence,
        "an unseen build abstains"
    );
    // Head B's first life: one accepted pick.
    build_row(&mut w, "headB", true, "pickB0");
    assert_eq!(
        w.seat_swap_verdict("headB"),
        SeatSwapVerdict::Proceed {
            repeated_hits: 0,
            rows: 1
        },
        "a clean build proceeds"
    );
    // Head B later regressed: its pick was reverted (the verifier's
    // verdict lands as a rejected row under head B).
    build_row(&mut w, "headB", false, "pickB1");
    match w.seat_swap_verdict("headB") {
        SeatSwapVerdict::StandDown {
            repeated_hits,
            rows,
        } => {
            assert_eq!(repeated_hits, 1, "the reverted pick is the repeat evidence");
            assert_eq!(rows, 2);
        }
        other => panic!("a regressed build must stand down, got {other:?}"),
    }
    std::fs::remove_dir_all(&root).ok();
}

/// The digest identity: the same (tag, payload) is the SAME outcome
/// regardless of the verdict bit recorded first (the rings keep the first
/// verdict; a later opposite verdict on the same output is a no-op) —
/// pinned so the never-double-file law is explicit about verdict flips.
#[test]
fn digest_identity_and_first_verdict_wins() {
    let root = scratch_root("digest");
    let mut w = AdoptionWindow::load(&root).expect("empty window loads");
    record(&mut w, "r", true, "same");
    record(&mut w, "r", false, "same"); // flip — dedup'd, no row
    assert_eq!(w.row_count(), 1);
    // A different tag with the same payload is a DIFFERENT outcome.
    record(&mut w, "s", true, "same");
    assert_eq!(w.row_count(), 2);
    std::fs::remove_dir_all(&root).ok();
}

/// The G3 instrument's API pins (issue 220 (c), Bench 148):
/// `load_file` is the explicit-path form of `load` (an absent file is the
/// empty window, the NotFound contract), `from_rows` replays a loaded
/// window byte-identically (the perturbation harness's premise — the
/// instrument self-checks this on the real run), and `rows`/`tags` are
/// the file-order / sorted population accessors the consult sweep feeds.
#[test]
fn from_rows_replay_matches_load_and_accessors_pin() {
    let root = scratch_root("g3api");
    let path = root.join(".refine").join("adoption_outcomes.jsonl");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(
        &path,
        concat!(
            "{\"v\":1,\"tag\":\"b\",\"accepted\":false,\"digest_hex\":\"",
            "0e337eff5ba67a01a4a33e6e05c724e6a0d41265cd6fbb3dc0891c31b41a548e\"}\n",
            "{\"v\":1,\"tag\":\"a\",\"accepted\":true,\"digest_hex\":\"",
            "3c383e91e835710839a0ddda22f1836177dd8516dd8a225acffe608d0fc0edfe\"}\n",
        ),
    )
    .expect("write window");
    let loaded = AdoptionWindow::load_file(path.clone()).expect("loads");
    // File-order rows; sorted distinct tags.
    assert_eq!(loaded.row_count(), 2);
    assert_eq!(loaded.tags(), vec!["a", "b"]);
    let rows = loaded.rows();
    assert_eq!(rows[0].tag, "b");
    assert_eq!(rows[1].tag, "a");
    // The replay premise: from_rows(loaded.rows()) consults identically.
    let replay = AdoptionWindow::from_rows(loaded.rows().to_vec());
    for tag in loaded.tags() {
        let l = loaded.demote_verdict(tag, DEFAULT_ADOPTION_ALPHA);
        let r = replay.demote_verdict(tag, DEFAULT_ADOPTION_ALPHA);
        assert_eq!(
            shape_of(&l),
            shape_of(&r),
            "replay diverges on demote {tag}"
        );
        let l = loaded.readmit_verdict(tag, DEFAULT_ADOPTION_ALPHA);
        let r = replay.readmit_verdict(tag, DEFAULT_ADOPTION_ALPHA);
        assert_eq!(
            shape_of(&l),
            shape_of(&r),
            "replay diverges on readmit {tag}"
        );
    }
    // The flip premise: flipping a verdict bit changes the rings. After
    // the flip BOTH rows are rejected: every score is 0, the demote
    // consult ties 0=0 — and since katgpt-rs issue 994 landed (tie →
    // incumbent, decline-first), the tie REFUSES. Correct, not a
    // regression: the challenger also scores 0, so the window shows no
    // improvement and an uninformative window keeps the incumbent — the
    // all-rejected rule stays in place until evidence favors its removal.
    // Demotes where the challenger strictly scores higher remain covered
    // by `g1_demoting_a_pure_reject_adopts` (1.0 > incumbent, no tie).
    // The readmit consult carries no tie: the rule's own row is now
    // rejection evidence → refused.
    let mut flipped = loaded.rows().to_vec();
    flipped[1].accepted = false;
    let w = AdoptionWindow::from_rows(flipped);
    assert!(
        matches!(
            w.demote_verdict("a", DEFAULT_ADOPTION_ALPHA),
            GateVerdict::Refuse(_)
        ),
        "the all-rejected tie now refuses (issue 994: ties keep the incumbent)"
    );
    assert!(
        matches!(
            w.readmit_verdict("a", DEFAULT_ADOPTION_ALPHA),
            GateVerdict::Refuse(_)
        ),
        "a rule whose own row is now rejection evidence must refuse readmit"
    );
    // An absent file is the empty window (the load() contract, explicit
    // path form).
    let absent = AdoptionWindow::load_file(root.join("nope.jsonl")).expect("absent is empty");
    assert_eq!(absent.row_count(), 0);
    assert!(absent.tags().is_empty());
    std::fs::remove_dir_all(&root).ok();
}

fn shape_of(v: &GateVerdict) -> &'static str {
    match v {
        GateVerdict::Proceed(_) => "PROCEED",
        GateVerdict::Refuse(_) => "REFUSE",
        GateVerdict::Abstain => "ABSTAIN",
    }
}

/// Issue 243's arms' self-test — THAT the trinity arms compute at all
/// (the fixture-planting survival clause; the falsifier is the
/// frame-validation pass over the committed Bench-150 windows, never
/// this synthetic fixture). A seeded multi-tag window (accepted +
/// rejected carriers, a 1-row tag) must produce a frame where every
/// consult carries a verdict, a mass row, and a stability number, the
/// LOO attribution names only real row indices, and two computations
/// are byte-identical (the arms are deterministic — the frame-validation
/// pass's premise).
#[test]
fn trinity_arms_compute_and_are_deterministic() {
    use riir_refine::trinity_frame::{TrinityConfig, compute_frame};

    let root = scratch_root("trinity");
    let path = root.join(".refine").join("adoption_outcomes.jsonl");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    // tag "carry": 3 accepted rows (a multi-row accepted carrier);
    // tag "thin": 1 accepted row (a single-row carrier); tag "noise":
    // 2 rejected rows (an all-rejected carrier). Distinct payloads →
    // distinct digests.
    std::fs::write(
        &path,
        concat!(
            "{\"v\":1,\"tag\":\"carry\",\"accepted\":true,\"digest_hex\":\"",
            "aa01000000000000000000000000000000000000000000000000000000000000\"}\n",
            "{\"v\":1,\"tag\":\"carry\",\"accepted\":true,\"digest_hex\":\"",
            "aa02000000000000000000000000000000000000000000000000000000000000\"}\n",
            "{\"v\":1,\"tag\":\"carry\",\"accepted\":true,\"digest_hex\":\"",
            "aa03000000000000000000000000000000000000000000000000000000000000\"}\n",
            "{\"v\":1,\"tag\":\"thin\",\"accepted\":true,\"digest_hex\":\"",
            "bb01000000000000000000000000000000000000000000000000000000000000\"}\n",
            "{\"v\":1,\"tag\":\"noise\",\"accepted\":false,\"digest_hex\":\"",
            "cc01000000000000000000000000000000000000000000000000000000000000\"}\n",
            "{\"v\":1,\"tag\":\"noise\",\"accepted\":false,\"digest_hex\":\"",
            "cc02000000000000000000000000000000000000000000000000000000000000\"}\n",
        ),
    )
    .expect("write window");
    let window = AdoptionWindow::load_file(path).expect("loads");
    let cfg = TrinityConfig::default();
    let frame = compute_frame(&window, &cfg).expect("frame computes");

    // The population: 3 tags × 2 kinds, both arms populated.
    assert_eq!(frame.tags, 3);
    assert_eq!(frame.consults.len(), 6);
    assert_eq!(frame.rows, 6);
    assert_eq!(frame.accepted, 4);
    assert_eq!(frame.rejected, 2);
    for c in &frame.consults {
        assert!(!c.verdict.is_empty(), "every consult carries a verdict");
        assert!(c.mass_rows >= 1, "every consult carries backing mass");
        assert!((0.0..=1.0).contains(&c.min_stability));
        for m in &c.loo_moved_by {
            assert!(m.row_index < frame.rows, "LOO attribution names real rows");
        }
    }
    // Carrier classifications on the mass actually computed.
    let thin = frame
        .consults
        .iter()
        .find(|c| c.id.tag == "thin")
        .expect("thin consult present");
    assert!(thin.single_row_carrier && thin.accepted_carrier);
    let noise = frame
        .consults
        .iter()
        .find(|c| c.id.tag == "noise")
        .expect("noise consult present");
    assert!(noise.all_rejected_carrier && noise.mass_accepted == 0);
    // Determinism: two computations are identical.
    let again = compute_frame(&window, &cfg).expect("frame recomputes");
    assert_eq!(frame.consults.len(), again.consults.len());
    for (a, b) in frame.consults.iter().zip(&again.consults) {
        assert_eq!(a.verdict, b.verdict);
        assert_eq!(a.min_stability, b.min_stability);
        assert_eq!(a.loo_moved_by, b.loo_moved_by);
    }
    std::fs::remove_dir_all(&root).ok();
}
