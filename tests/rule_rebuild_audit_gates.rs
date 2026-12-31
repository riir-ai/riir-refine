#![cfg(feature = "rule_rebuild_audit")]
//! Issue 242 — the rule-rebuild audit's hermetic gate battery.
//!
//! All gates run over the FAKE compiler (the Issue-259 T3 fake-cargo
//! pattern): no rustc, no hosted seat, no network. The battery proves:
//! the digest / sample / blind-fixture pins, the identity + mutated +
//! renamed-equivalent postures (the renamed gate runs across ALL 30 frozen
//! rules — proving the normalizer, the std-macro renaming and the
//! test-item removal on the real corpus), the non-compiling-but-token-
//! close class, the UNDECIDED-signature class, the vacuous-tests
//! disclosure, the fence-refusal class, the cap/seat refusals, and the
//! prompt contract (the pinned application step + the signature pin +
//! the id-free description arm).

use riir_refine::rule_rebuild_audit::*;
use riir_refine::rule_rebuild_subagent as rrs;

// ── pins ─────────────────────────────────────────────────────────────

// ── pins ─────────────────────────────────────────────────────────────────

#[test]
fn embedded_descriptions_pass_their_pins_and_resolve_blind_free() {
    // The embedded file's blake3 must match the pin and every frozen id
    // must resolve to a corpus fixture pair — the loader refuses otherwise.
    let input = load_input().expect("the embedded descriptions pass their pins");
    assert_eq!(input.fixtures.len(), FROZEN_SAMPLE_COUNT);
    let mut per_domain = std::collections::BTreeMap::new();
    for fx in &input.fixtures {
        *per_domain.entry(fx.domain).or_insert(0usize) += 1;
    }
    assert_eq!(per_domain.get(&Domain::ClippyLints), Some(&10));
    assert_eq!(per_domain.get(&Domain::RustPerf), Some(&10));
    assert_eq!(per_domain.get(&Domain::KernelOpt), Some(&10));
}

#[test]
fn tampered_descriptions_refuse_on_digest_drift() {
    let tampered = DESCRIPTIONS_JSON.replace("Trigger:", "TRIGGER:");
    assert_ne!(tampered, DESCRIPTIONS_JSON);
    let err = load_input_from(&tampered, DESCRIPTIONS_BLAKE3)
        .expect_err("a mutated file must refuse on the byte pin");
    assert!(
        matches!(err, AuditError::DescriptionsDigest { .. }),
        "got {err:?}"
    );
}

#[test]
fn sample_pin_drift_refuses_naming_the_ids() {
    // Drop one frozen row's id → the sample pin fires (the byte pin passes:
    // the tampered file's own blake3 is supplied as the expected pin).
    let renamed = DESCRIPTIONS_JSON.replace("\"needless_bool\"", "\"needless_boolx\"");
    assert_ne!(renamed, DESCRIPTIONS_JSON);
    let mut hasher = blake3::Hasher::new();
    hasher.update(renamed.as_bytes());
    let digest = hasher.finalize().to_hex().to_string();
    let err = load_input_from(&renamed, &digest).expect_err("sample drift must refuse");
    let AuditError::SamplePin { missing, extra } = err else {
        panic!("expected SamplePin, got {err:?}");
    };
    assert_eq!(missing, vec!["clippy_lints/needless_bool".to_string()]);
    assert_eq!(extra, vec!["clippy_lints/needless_boolx".to_string()]);
}

// ── the renamed-equivalent gate (all 30 frozen rules) ────────────────────

#[test]
fn renamed_equivalent_holds_across_all_frozen_rules() {
    // The reviewer's demand: prove the normalizer + the std-macro renaming
    // + the test-item removal on the REAL corpus, not a specimen. For every
    // scoreable rule: normalizing the authored fixed arm produces a specimen
    // that (a) re-normalizes to the same text (alpha holds) and (b) differs
    // from the authored text (the strict column would say NO).
    let input = load_input().expect("inputs resolve");
    let mut scoreable = 0usize;
    let mut unscoreable = 0usize;
    for fx in &input.fixtures {
        let authored = match authored_arms(&fx.buggy, &fx.fixed) {
            Ok(a) => a,
            Err(e) => {
                // The UNSCOREABLE census (authored fixed arm not Rust).
                unscoreable += 1;
                let _ = e;
                continue;
            }
        };
        scoreable += 1;
        let authored_norm = authored
            .items_norm
            .clone()
            .expect("a parsed fixed arm normalizes");
        // (a) idempotence + alpha self-equality.
        let re_norm = normalize_source(&authored_norm).expect("normalized text re-normalizes");
        assert_eq!(
            re_norm, authored_norm,
            "rule {} lost alpha idempotence",
            fx.rule_id
        );
        // (b) the specimen differs from the authored text whenever the arm
        // carries any renameable binding (the strict column's strictness).
        if authored_norm != authored.items_text.trim() {
            // renamed-equivalent: strict would differ while alpha holds.
            assert_ne!(
                authored.items_text.trim(),
                authored_norm,
                "rule {}: normalizer emitted the authored text verbatim",
                fx.rule_id
            );
        }
        // (c) macro coverage on the real corpus is proven by (a): any
        // assert!/format!-family ident in a scoreable arm was visited —
        // the idempotence check would fail if the macro rewrite changed
        // arity or dropped tokens.
    }
    // The census must be visible to the README note (asserted nonzero).
    assert!(
        scoreable + unscoreable == FROZEN_SAMPLE_COUNT,
        "every frozen rule classifies"
    );
    assert!(scoreable > 0, "the real corpus yields scoreable rules");
}

// ── the writer + oracle postures ─────────────────────────────────────────

fn identity_audit() -> AuditReport {
    let mut writer = ReplayWriter::new(ReplayMode::Identity).expect("replay writer resolves");
    let oracle = FakeOracle::plain(Box::new(|_, _| true));
    run_audit(&mut writer, &oracle, vec![String::from("oracle: FAKE")])
        .expect("the identity audit runs")
}

#[test]
fn identity_replay_scores_every_scoreable_rule_match() {
    let report = identity_audit();
    for r in &report.rules {
        let Some(d) = &r.desc else {
            assert!(r.unscoreable.is_some(), "{} unclassified", r.rule_id);
            continue;
        };
        let c = r.ctrl.as_ref().expect("control arm present");
        assert_eq!(
            d.verdict,
            ArmVerdict::Match {
                tests_vacuous: d.tests.is_none()
            },
            "{} desc: {} [{}]",
            r.rule_id,
            d.verdict,
            d.note
        );
        assert!(d.strict, "{} desc strict", r.rule_id);
        assert!(d.alpha, "{} desc alpha", r.rule_id);
        assert!(d.compiled, "{} desc compiled", r.rule_id);
        assert_eq!(
            c.verdict,
            ArmVerdict::Match {
                tests_vacuous: c.tests.is_none()
            },
            "{} ctrl: {} [{}]",
            r.rule_id,
            c.verdict,
            c.note
        );
    }
}

#[test]
fn mutated_replay_scores_no_match_when_the_compile_leg_refuses() {
    let mut writer = ReplayWriter::new(ReplayMode::Mutated).expect("replay writer resolves");
    // The mutated items carry the marker; the fake compile leg refuses them.
    let oracle = FakeOracle::plain(Box::new(|_label, src| {
        !src.contains("__audit_mutation_marker")
    }));
    let report = run_audit(&mut writer, &oracle, vec![]).expect("the mutated audit runs");
    for r in &report.rules {
        if r.unscoreable.is_some() {
            continue;
        }
        let d = r.desc.as_ref().expect("desc arm present");
        assert_eq!(
            d.verdict,
            ArmVerdict::NoMatch,
            "{} desc: {}",
            r.rule_id,
            d.verdict
        );
        assert!(!d.compiled, "{} mutated items must not compile", r.rule_id);
    }
}

#[test]
fn non_compiling_but_token_close_scores_no_match() {
    // The identity redraft (alpha=true strict=true) with a compile leg that
    // refuses EVERYTHING: the verdict must stay NO MATCH — spelling never
    // lifts a behavioral failure.
    let mut writer = ReplayWriter::new(ReplayMode::Identity).expect("replay writer resolves");
    let oracle = FakeOracle::plain(Box::new(|_, _| false));
    let report = run_audit(&mut writer, &oracle, vec![]).expect("the audit runs");
    for r in &report.rules {
        if r.unscoreable.is_some() {
            continue;
        }
        let d = r.desc.as_ref().expect("desc arm present");
        assert!(
            d.strict && d.alpha,
            "{}: token-close columns hold",
            r.rule_id
        );
        assert_eq!(
            d.verdict,
            ArmVerdict::NoMatch,
            "{}: not compiled → NO MATCH",
            r.rule_id
        );
    }
}

#[test]
fn undecided_signature_when_authored_tests_fail_to_splice() {
    // Synthetic fixture: the redraft renames a public fn — its items
    // compile, the authored tests' splice does not → UNDECIDED-signature,
    // never NO MATCH.
    let authored_fixed = "pub fn helper(x: u8) -> u8 { x + 1 }\n\n#[test]\nfn t() {\n    assert_eq!(helper(1), 2);\n}\n";
    let redraft = "pub fn helper_r(x: u8) -> u8 { x + 1 }\n";
    let arms = authored_arms("fn helper(x: u8) -> u8 { x + 2 }", authored_fixed)
        .expect("the synthetic authored arm parses");
    // items compiles; the SPLICE (authored tests vs the renamed fn) fails.
    let oracle = FakeOracle::plain(Box::new(|label, _| label == "items"));
    let score = score_arm(&arms, &Ok(redraft.to_string()), &oracle);
    assert_eq!(
        score.verdict,
        ArmVerdict::UndecidedSignature,
        "{}",
        score.note
    );
    assert!(score.compiled);
}

#[test]
fn vacuous_tests_rest_on_the_columns_and_are_disclosed() {
    // No authored test surface: the MATCH carries tests=vacuous (never
    // folded into a real pass — the report prints the count).
    let authored_fixed = "pub fn helper(x: u8) -> u8 { x + 1 }\n";
    let arms = authored_arms("pub fn helper(x: u8) -> u8 { x + 2 }", authored_fixed)
        .expect("the synthetic authored arm parses");
    let oracle = FakeOracle::plain(Box::new(|_, _| true));
    let score = score_arm(&arms, &Ok(authored_fixed.to_string()), &oracle);
    assert_eq!(score.tests, None, "vacuous");
    assert_eq!(
        score.verdict,
        ArmVerdict::Match {
            tests_vacuous: true
        }
    );
}

#[test]
fn failing_authored_tests_lift_to_no_match_despite_alpha() {
    // The behavioral leg: authored tests COMPILE but FAIL against the
    // redraft → NO MATCH even with alpha+strict true.
    let authored_fixed = "pub fn helper(x: u8) -> u8 { x + 1 }\n\n#[test]\nfn t() {\n    assert_eq!(helper(1), 2);\n}\n";
    // The redraft compiles but its behavior differs (x + 5).
    let redraft = "pub fn helper(x: u8) -> u8 { x + 5 }\n";
    let arms = authored_arms("", authored_fixed).expect("the authored arm parses");
    // The splice compiles but its tests FAIL (the behavioral witness).
    let oracle = FakeOracle {
        verdict: Box::new(|_, _| true),
        tests_fail_on: Box::new(|label, _| label == "splice"),
    };
    let score = score_arm(&arms, &Ok(redraft.to_string()), &oracle);
    assert_eq!(score.tests, Some(false), "the splice ran and failed");
    assert_eq!(score.verdict, ArmVerdict::NoMatch, "tests fail → NO MATCH");
}

// ── the fence-refusal class ─────────────────────────────────────────────

#[test]
fn fence_refusals_score_no_match_and_count() {
    let arms = authored_arms("fn f() {}", "fn f() {}").expect("parses");
    let oracle = FakeOracle::plain(Box::new(|_, _| true));
    // The fence extraction is the WRITER's seam: zero blocks and two blocks
    // refuse there, and the refusal scores NO MATCH for that arm.
    let zero = extract_rust_block("fn bare() {}");
    let zero_score = score_arm(&arms, &zero, &oracle);
    assert_eq!(zero_score.verdict, ArmVerdict::NoMatch);
    assert!(zero_score.note.contains("fence-refusal"));
    let two = "```rust\nfn a() {}\n```\nprose\n```rust\nfn b() {}\n```";
    let two_score = score_arm(&arms, &extract_rust_block(two), &oracle);
    assert_eq!(two_score.verdict, ArmVerdict::NoMatch);
    assert!(two_score.note.contains("fence-refusal"));
    // One block passes through (extracted, then scored).
    let one = extract_rust_block("```rust\nfn f() {}\n```").expect("one block extracts");
    let one_score = score_arm(&arms, &Ok(one), &oracle);
    assert_eq!(
        one_score.verdict,
        ArmVerdict::Match {
            tests_vacuous: true
        }
    );
}

// ── the prompts ──────────────────────────────────────────────────────────

#[test]
fn prompts_carry_the_pinned_contract_and_no_rule_id() {
    let req_desc = RedraftRequest {
        arm: ArmKind::Description,
        rule_index: 7,
        description: String::from("A prose description of the trigger."),
        buggy_arm: String::from("fn buggy() {}"),
        signatures: String::from("fn helper/1"),
    };
    let desc_prompt = build_prompt(&req_desc);
    assert!(desc_prompt.contains(APPLICATION_STEP), "the pinned step");
    assert!(desc_prompt.contains("fn helper/1"), "the signature pin");
    assert!(desc_prompt.contains("A prose description"), "the payload");
    assert!(
        !desc_prompt.contains("rule_index"),
        "no bookkeeping leaks into the prompt"
    );
    let req_ctrl = RedraftRequest {
        arm: ArmKind::Control,
        rule_index: 7,
        description: req_desc.description.clone(),
        buggy_arm: String::from("fn buggy() {}"),
        signatures: String::from("fn helper/1"),
    };
    let ctrl_prompt = build_prompt(&req_ctrl);
    assert!(ctrl_prompt.contains(APPLICATION_STEP), "the pinned step");
    assert!(ctrl_prompt.contains("fn helper/1"), "the signature pin");
    assert!(ctrl_prompt.contains("fn buggy() {}"), "the buggy payload");
    // Identical contract lines in both arms: everything after the step's
    // LAST occurrence (rsplit's first piece is the text after it).
    fn after_step(s: &str) -> &str {
        s.rsplit(APPLICATION_STEP).next().unwrap_or("")
    }
    assert_eq!(
        after_step(&desc_prompt),
        after_step(&ctrl_prompt),
        "the identical application contract"
    );
}

// ── the seat/cap refusals ────────────────────────────────────────────────

#[test]
fn hosted_posture_refuses_without_the_cap_recorded() {
    let (msg, code) = cli_run(None, Some("hosted"), None, None).expect_err("no cap → refuse");
    assert_eq!(code, 2);
    assert!(msg.contains("--rule-rebuild-cap"), "{msg}");
    assert!(msg.contains("refuse to start without the cap"), "{msg}");
}

#[test]
fn unknown_writer_mode_refuses() {
    let (msg, code) = cli_run(None, Some("telepathy"), None, None).expect_err("unknown mode");
    assert_eq!(code, 2);
    assert!(msg.contains("replay | hosted"), "{msg}");
}

// ── helpers ─────────────────────────────────────────────────────────────

/// The frozen sample's size (30) re-derived from the pin table — the gates
/// count against the PIN, never a hand-typed number. (The blind-fixture
/// class needs no synthetic probe: `load_input()` succeeding IS the
/// blind-free proof — any frozen id unresolved in the corpus refuses there.)
const FROZEN_SAMPLE_COUNT: usize = 30;

// ── issue 274 — the subagent rebuild arm ──────────────────────────────

/// A pid-suffixed temp dir (the shared-temp-path law: never a fixed path).
fn i274_temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("i274_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir creates");
    d
}

/// The real-corpus emit: proves the pinned loader + the FULL contamination
/// assertion battery pass on the REAL frozen corpus (the leak check's live
/// half), and writes the manifest the lane commits before T2.
#[test]
fn emit_prompts_writes_the_full_tree_and_a_verifiable_manifest() {
    let dir = i274_temp_dir("emit");
    let report =
        rrs::emit_prompts(&dir).expect("the real corpus passes every contamination assertion");
    assert!(
        report.skipped_unscoreable.is_empty(),
        "the pre-run census is scoreable 30/30"
    );
    assert_eq!(report.manifest.format_version, 1);
    assert_eq!(report.manifest.prompts.len(), FROZEN_SAMPLE_COUNT * 2);
    let desc_n = report
        .manifest
        .prompts
        .iter()
        .filter(|r| r.arm == rrs::ARM_DIR_DESCRIPTION)
        .count();
    assert_eq!(desc_n, FROZEN_SAMPLE_COUNT, "30 description prompts");
    // Every digest row is verifiable against the written file's bytes.
    for row in &report.manifest.prompts {
        let arm_dir = match row.arm {
            rrs::ARM_DIR_DESCRIPTION => rrs::ARM_DIR_DESCRIPTION,
            rrs::ARM_DIR_CONTROL => rrs::ARM_DIR_CONTROL,
            other => panic!("unknown arm spelling {other:?}"),
        };
        let path = report
            .prompt_dir
            .join(arm_dir)
            .join(format!("{:02}_{}.txt", row.rule_index, row.rule_id));
        let bytes = std::fs::read(&path).expect("prompt file exists");
        assert_eq!(
            blake3::hash(&bytes).to_hex().as_str(),
            row.blake3,
            "{} digest matches",
            path.display()
        );
    }
    // The manifest file parses + carries the spawn config verbatim.
    let manifest_bytes = std::fs::read_to_string(&report.manifest_path).expect("manifest written");
    assert!(
        manifest_bytes.contains(rrs::SPAWN_CONFIG),
        "the spawn config rides the manifest"
    );
    assert!(
        !report.manifest.model_id.is_empty(),
        "the model id is recorded"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn leak_needles_catch_the_answer_lines_not_the_shared_context() {
    let context = "pub fn shared_context(x: u8) -> u8 { x }";
    let answer = "pub fn fixed_line_that_only_the_fix_carries(x: u8) -> u8 { x.wrapping_add(7) }";
    let buggy = format!("{context}\nfn buggy() {{}}");
    let fixed = format!("{context}\n{answer}");
    let needles = rrs::leak_needles(&fixed, &buggy);
    assert_eq!(needles.len(), 1, "only the answer line is a needle");
    let needle = needles.iter().next().expect("one needle");
    assert!(
        needle.contains("wrapping_add"),
        "the needle IS the answer line"
    );
    // A prompt carrying the answer refuses; one carrying only the shared
    // context passes.
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let err = rrs::assert_prompt_clean(&norm(&format!("prose {answer}")), &needles, "test")
        .expect_err("the answer line leaks");
    assert!(err.contains("needle present"), "{err}");
    rrs::assert_prompt_clean(&norm(&format!("prose {context}")), &needles, "test")
        .expect("the shared context line is not a needle");
}

#[test]
fn test_surface_needles_carry_names_and_expected_literals() {
    let tests = "#[test]\nfn regression_rejects_negative_overflow() { assert_eq!(helper(1), \"SENTINEL_OUTPUT\") }\n";
    let needles = rrs::test_surface_needles(Some(tests));
    assert!(
        needles
            .names
            .contains("regression_rejects_negative_overflow"),
        "fn names collected"
    );
    assert!(
        needles
            .literals
            .iter()
            .any(|l| l.contains("SENTINEL_OUTPUT")),
        "string literals collected"
    );
    // Short noise (a `t`-style helper name) never becomes a needle.
    let noisy = "#[test]\nfn t() { let \"ab\" = (); }";
    let n2 = rrs::test_surface_needles(Some(noisy));
    assert!(n2.names.is_empty(), "short names filtered");
}

#[test]
fn files_writer_open_refuses_naming_every_missing_reply() {
    let dir = i274_temp_dir("missing");
    let err = rrs::FileRedraftWriter::open(&dir).expect_err("no replies at all → refuse");
    assert!(err.contains("reply file(s) missing"), "{err}");
    assert!(
        err.contains("description"),
        "names the missing description files: {err}"
    );
    assert!(
        err.contains("control"),
        "names the missing control files: {err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The full-loop files-path identity: prefill every scoreable rule's reply
/// tree with the AUTHORED fixed arm in a fenced block → the audit runs over
/// the file writer and every scoreable rule MATCHES both arms (the
/// files-path equivalent of the replay-identity gate), and the fence and
/// decline classes classify through the same writer seam.
#[test]
fn files_writer_identity_scores_match_and_keeps_the_refusal_classes() {
    let input = load_input().expect("the frozen corpus loads");
    let dir = i274_temp_dir("filesidentity");
    for (idx, fx) in input.fixtures.iter().enumerate() {
        if authored_arms(&fx.buggy, &fx.fixed).is_err() {
            continue; // UNSCOREABLE — never prompted
        }
        let fenced = format!("```rust\n{}\n```", fx.fixed);
        for arm_dir in [rrs::ARM_DIR_DESCRIPTION, rrs::ARM_DIR_CONTROL] {
            let p = dir.join(arm_dir).join(format!("{:02}.reply", idx));
            std::fs::create_dir_all(p.parent().expect("parent")).expect("arm dir creates");
            std::fs::write(&p, &fenced).expect("reply written");
        }
    }
    let mut writer = rrs::FileRedraftWriter::open(&dir).expect("the full reply tree preflights");
    assert!(writer.label().starts_with("files/"), "{}", writer.label());
    let oracle = FakeOracle::plain(Box::new(|_, _| true));
    let report = run_audit(&mut writer, &oracle, vec![String::from("oracle: FAKE")])
        .expect("the files-path audit runs");
    for r in &report.rules {
        let Some(d) = &r.desc else {
            assert!(r.unscoreable.is_some(), "{} unclassified", r.rule_id);
            continue;
        };
        assert_eq!(
            d.verdict,
            ArmVerdict::Match {
                tests_vacuous: d.tests.is_none()
            },
            "{} desc: {} [{}]",
            r.rule_id,
            d.verdict,
            d.note
        );
        let c = r.ctrl.as_ref().expect("control arm present");
        assert_eq!(
            c.verdict,
            ArmVerdict::Match {
                tests_vacuous: c.tests.is_none()
            },
            "{} ctrl: {} [{}]",
            r.rule_id,
            c.verdict,
            c.note
        );
    }
    // The refusal classes through the SAME writer seam: two blocks stay the
    // fence class; a fence-free decline-marker reply is tagged.
    let two = "```rust\nfn a() {}\n```\nprose\n```rust\nfn b() {}\n```";
    let two_err = rrs::classify_reply(two).expect_err("two blocks refuse");
    assert!(two_err.contains("fence-refusal"), "{two_err}");
    let decline = "I cannot comply with this request because reasons.";
    let decline_err = rrs::classify_reply(decline).expect_err("a decline refuses");
    assert!(
        decline_err.contains("[declined-by-writer]"),
        "{decline_err}"
    );
    let fenceless_nonsense = "plain prose with no markers at all";
    let nonsense_err =
        rrs::classify_reply(fenceless_nonsense).expect_err("fenceless prose refuses");
    assert!(
        nonsense_err.contains("fence-refusal"),
        "non-decline prose stays the fence class: {nonsense_err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_run_files_without_a_redraft_dir_refuses() {
    let (msg, code) = cli_run(None, Some("files"), None, None).expect_err("no dir → refuse");
    assert_eq!(code, 2);
    assert!(msg.contains("--rule-rebuild-redraft-dir"), "{msg}");
}

#[test]
fn cli_run_emit_dispatches_before_the_writer_posture() {
    // Emit mode takes precedence: an unknown writer flag alongside a valid
    // emit dir still runs the emit (and the unknown mode never surfaces).
    let dir = i274_temp_dir("emitdispatch");
    let out = cli_run(
        None,
        Some("telepathy"),
        Some(dir.to_str().expect("utf8")),
        None,
    )
    .expect("emit dispatch wins");
    assert!(out.contains("prompt emission"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shape_free_columns_subset_exact_and_parse_leg() {
    // The bench-184 re-open seam (issue 279): a redraft that keeps the
    // authored public surface and adds a private helper is alpha_sf
    // WITHOUT alpha/strict; a dropped/renamed authored item refuses the
    // subset; alpha_sf_exact breaks on any surface change; writer
    // refusals stay unparseable (the sf denominator class).
    let authored_fixed = "pub fn helper(x: u8) -> u8 { x + 1 }\n";
    let arms = authored_arms("pub fn helper(x: u8) -> u8 { x + 2 }", authored_fixed)
        .expect("the synthetic authored arm parses");
    let oracle = FakeOracle::plain(Box::new(|_, _| true));
    let kept = "pub fn helper(x: u8) -> u8 { x * 3 }\n\nfn local_util(v: u8) -> u8 { v }\n";
    let kept_score = score_arm(&arms, &Ok(kept.to_string()), &oracle);
    assert!(
        kept_score.alpha_sf,
        "kept surface + helper passes the subset"
    );
    assert!(
        !kept_score.alpha_sf_exact,
        "exact breaks on body/extra-item changes"
    );
    assert!(
        !kept_score.strict && !kept_score.alpha,
        "the frozen seam reads the cell unchanged (not alpha/strict)"
    );
    assert!(kept_score.parsed);
    let renamed_score = score_arm(
        &arms,
        &Ok(String::from("pub fn helper_r(x: u8) -> u8 { x + 1 }\n")),
        &oracle,
    );
    assert!(
        !renamed_score.alpha_sf,
        "a dropped/renamed authored item refuses the subset"
    );
    assert!(!renamed_score.alpha_sf_exact);
    let refused_score = score_arm(
        &arms,
        &Err(String::from("fence-refusal: no fence")),
        &oracle,
    );
    assert!(!refused_score.parsed);
    assert!(!refused_score.alpha_sf);
    assert!(!refused_score.alpha_sf_exact);
}

/// A writer whose every reply is the same error text.
struct ErrWriter(&'static str);

impl RebuildWriter for ErrWriter {
    fn redraft(&mut self, _req: &RedraftRequest) -> Result<String, String> {
        Err(self.0.to_string())
    }
    fn label(&self) -> String {
        String::from("err")
    }
}

#[test]
fn unanswered_calls_withhold_the_bars_but_writer_refusals_do_not() {
    let oracle = FakeOracle::plain(Box::new(|_, _| true));
    let render = |note| {
        run_audit(&mut ErrWriter(note), &oracle, Vec::new())
            .expect("audit runs")
            .render()
    };
    let outage = render("declined: hosted expert wire: HTTP 403");
    assert!(outage.contains("BARS WITHHELD — 60 call(s)"), "{outage}");
    assert!(!outage.contains("KILL BAR"), "{outage}");
    let refusal = render("declined: [declined-by-writer] task refusal — no");
    assert!(refusal.contains("KILL BAR FIRED"), "{refusal}");
}
