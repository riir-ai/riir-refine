use crate::domains::sec::SecFamily;
// The per-rule census pair repeated by every battery in this module — factored
// so the array types stay under clippy's type_complexity ceiling.
type CensusPair = (&'static str, fn(&str, &syn::File) -> usize);
use super::*;

#[test]
fn every_fixture_parses() {
    for r in entries() {
        assert!(
            syn::parse_file(&r.buggy_code).is_ok(),
            "buggy fixture for {} must parse",
            r.rule_id
        );
        assert!(
            syn::parse_file(&r.fixed_code).is_ok(),
            "fixed fixture for {} must parse",
            r.rule_id
        );
    }
}

#[test]
fn rule_ids_unique_and_kebab() {
    let all = entries();
    let mut ids: Vec<&str> = all.iter().map(|r| r.rule_id.as_str()).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "rule ids must be unique");
    // plan 329 P1: the FIRST sec count pin — manifest-derived (the
    // domain carried no live count pin before; AGENTS/README carried
    // the only numbers). A red means the corpus moved without
    // `scripts/pins_manifest.py --write`.
    assert_eq!(all.len(), crate::pins_manifest::count("sec", "rules"));
    for id in ids {
        assert!(
            id.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "rule id {id} must be kebab-case (digits allowed — the \
                 rust_perf convention, e.g. usize-index-to-u32)"
        );
    }
}

#[test]
fn batch415_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "egress-resolve-pinned-address-validate",
            SecFamily::InputValidation,
        ),
        (
            "sqlite-store-path-nofollow-parent-resolve",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-415 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-415 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 415 / Plan 396 / Research 430"),
            "batch-415 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept
                .contains("b0bb41407d1ffe863221181112656c28c483046c")
                || r.sec_concept.contains("Graphicle-AI/graphicle @ b0bb4140"),
            "batch-415 {id} must cite the graphicle pin"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-415 {id} must be suggest-only"
        );
    }
    // the egress rule's adjudication both directions
    let egress = all
        .iter()
        .find(|r| r.rule_id == "egress-resolve-pinned-address-validate")
        .unwrap();
    for needle in [
        "unvalidated-egress-url",
        "browser-reachable-service-host-origin-rebinding-gate",
        "connect-timeout-walk-over-resolved-addrs",
        "egress-control-bypass-flag",
        "resolve_and_validate",
        "never a second resolve",
    ] {
        assert!(
            egress.sec_concept.contains(needle),
            "egress adjudication needle {needle:?} missing"
        );
    }
    // the nofollow rule's parent-resolve law verbatim
    let nofollow = all
        .iter()
        .find(|r| r.rule_id == "sqlite-store-path-nofollow-parent-resolve")
        .unwrap();
    for needle in [
        "Resolve the folder, never the file, so a file that is a link is still refused",
        "macOS temporary folders sit under /var",
        "untrusted-path-join-escape",
        "OPEN-FLAG integrity axis",
    ] {
        assert!(
            nofollow.sec_concept.contains(needle),
            "nofollow needle {needle:?} missing"
        );
    }
}

/// The Phase-1 survival count — the Proposal 004 caveat-1 gate number.
/// Phase 2 opens only if this is >= 6.
#[test]
fn phase1_lands_at_least_six_rules() {
    assert!(
        entries().len() >= 6,
        "Phase 2 gate: need >=6 surviving rules, have {}",
        entries().len()
    );
}

/// Batch 325 (the uniffi-rs FFI-hygiene distill, Plan 327 /
/// Research 361, mozilla/uniffi-rs @ ef9625b6, MPL-2.0) — presence,
/// families, provenance discipline. All four are suggest-only
/// (NotBenchable-by-domain per the dial9 split) and none may join
/// `FIXABLE_SEC`.
#[test]
fn batch325_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        ("arc-refcount-across-raw-boundary", SecFamily::DropLeak),
        ("ffi-callback-invoke-outside-lock", SecFamily::Ffi),
        ("out-param-manuallydrop-not-maybeuninit", SecFamily::Ffi),
        ("panic-handler-nested-catch-unwind", SecFamily::PanicSafety),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-325 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-325 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 325 / Plan 327 / Research 361"),
            "batch-325 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("ef9625b6"),
            "batch-325 {id} must cite the uniffi-rs pin"
        );
    }
    // Suggest-only discipline: none of the batch ids may be
    // --fix-eligible (the detector modules ship no collect_edits arm).
    for id in [
        "arc-refcount-across-raw-boundary",
        "ffi-callback-invoke-outside-lock",
        "out-param-manuallydrop-not-maybeuninit",
        "panic-handler-nested-catch-unwind",
    ] {
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-325 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
}

/// Batch 328 (the google/oss-fuzz distill, Plan 336 / Research 366,
/// google/oss-fuzz @ a380569f, Apache-2.0) — presence, family,
/// provenance discipline. Suggest-only, never `FIXABLE_SEC`.
#[test]
fn batch328_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [(
        "untrusted-archive-extract-paths",
        SecFamily::InputValidation,
    )];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-328 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-328 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 328 / Plan 336 / Research 366"),
            "batch-328 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("a380569f"),
            "batch-328 {id} must cite the oss-fuzz pin"
        );
    }
    // Suggest-only discipline: the batch id may not be --fix-eligible
    // (the detector module ships no collect_edits arm).
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC.contains(&"untrusted-archive-extract-paths"),
        "batch-328 untrusted-archive-extract-paths must stay suggest-only \
             (never FIXABLE_SEC)"
    );
}

/// Batch 329 (the tembo/voxl distill, Plan 337 / Research 367,
/// tembo/voxl @ eba3b7ce, MIT) — presence, family, provenance
/// discipline. Suggest-only, never `FIXABLE_SEC`.
#[test]
fn batch329_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "browser-reachable-service-host-origin-rebinding-gate",
            SecFamily::InputValidation,
        ),
        (
            "custom-header-mutation-gate-unanswered-preflight",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-329 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-329 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 329 / Plan 337 / Research 367"),
            "batch-329 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("eba3b7ce"),
            "batch-329 {id} must cite the tembo/voxl pin"
        );
    }
    // Suggest-only discipline: the batch ids may not be --fix-eligible
    // (the detector modules ship no collect_edits arm).
    for id in [
        "browser-reachable-service-host-origin-rebinding-gate",
        "custom-header-mutation-gate-unanswered-preflight",
    ] {
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-329 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
}

/// Batch 420 (the ARTEX transcription, Plan 404 / Research 439,
/// BaaRai/ARTEX @ 3cb0638, AGPL-3.0 transcription-only) — presence,
/// family, provenance discipline; the re-pin note + the adjudication
/// needles. All five suggest-only, never `FIXABLE_SEC`.
#[test]
#[allow(clippy::too_many_lines)] // exhaustive family+provenance gate (pre-B426 landing residue fix at the B426 landing)
fn batch420_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "safety-prompt-hardening-code-owned-tail",
            SecFamily::InputValidation,
        ),
        (
            "approval-rule-parsed-argv-prefix-not-string",
            SecFamily::InputValidation,
        ),
        (
            "llm-gate-closed-schema-decision-in-code",
            SecFamily::InputValidation,
        ),
        (
            "first-run-admin-claim-one-time-token",
            SecFamily::InputValidation,
        ),
        (
            "credential-rebind-partial-update-explicit-position",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-420 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-420 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 420 / Plan 404 / Research 439"),
            "batch-420 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("3cb0638"),
            "batch-420 {id} must cite the re-pinned ARTEX tip"
        );
        assert!(
            r.sec_concept.contains("AGPL-3.0 transcription-only"),
            "batch-420 {id} must carry the transcription posture"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-420 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-420 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
    // R1's persistence axis + its second instance and the B350 split
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "safety-prompt-hardening-code-owned-tail")
        .unwrap();
    for needle in [
        "appended AFTER the rendered editable body",
        "never render it twice",
        "untrusted-content-interpolated-into-prompt",
        "EffectiveJudgePrompt",
    ] {
        assert!(
            r1.sec_concept.contains(needle),
            "R1 needle {needle:?} missing"
        );
    }
    // R2's five conservatism clauses + the R3 fold + the denylist face
    let r2 = all
        .iter()
        .find(|r| r.rule_id == "approval-rule-parsed-argv-prefix-not-string")
        .unwrap();
    for needle in [
        "never a key of the arity table",
        "yields no prefix at all",
        "argvMaxNestedPayloads",
        "code-owned on purpose",
        "subprocess-argument-injection-pinned-flags",
    ] {
        assert!(
            r2.sec_concept.contains(needle),
            "R2 needle {needle:?} missing"
        );
    }
    // R4's never-truncate law + the dao positive instance
    let r4 = all
        .iter()
        .find(|r| r.rule_id == "llm-gate-closed-schema-decision-in-code")
        .unwrap();
    for needle in [
        "the platform decides from your answers",
        "never truncated: the call goes to a human",
        "The LLM never executes anything",
    ] {
        assert!(
            r4.sec_concept.contains(needle),
            "R4 needle {needle:?} missing"
        );
    }
    // R6's console-only law
    let r6 = all
        .iter()
        .find(|r| r.rule_id == "first-run-admin-claim-one-time-token")
        .unwrap();
    for needle in [
        "it is not kept in this log",
        "ConstantTimeCompare",
        "not issuing a setup token",
    ] {
        assert!(
            r6.sec_concept.contains(needle),
            "R6 needle {needle:?} missing"
        );
    }
    // R9's rebind law + the B329 adjacency + the ordering law
    let r9 = all
        .iter()
        .find(|r| r.rule_id == "credential-rebind-partial-update-explicit-position")
        .unwrap();
    for needle in [
        "the old credential is only valid for the old address",
        "browser-reachable-service-host-origin-rebinding-gate",
        "the first version got exactly this wrong",
        "take an explicit position on",
    ] {
        assert!(
            r9.sec_concept.contains(needle),
            "R9 needle {needle:?} missing"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive family+provenance gate (pre-B426 landing residue fix at the B426 landing)
fn batch422_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "unicode-deception-trojan-source-identifiers",
            SecFamily::InputValidation,
        ),
        ("nested-archive-unbounded-depth", SecFamily::InputValidation),
        ("consent-digest-bound-approval", SecFamily::InputValidation),
        ("static-handler-serves-dotfiles", SecFamily::InputValidation),
        ("probe-unknown-tri-state", SecFamily::InputValidation),
    ];
    assert_eq!(
        all.len(),
        164, // ← Batch 542 +5 (entries_13 — the ReFlex findings-transcription, Plan 541 / Research 541: retry-after-ambiguous-create-reverifies-outcome-ownership [InputValidation, delta-rs D1] + config-bound-checked-at-intake-not-at-use [InputValidation, libp2p KAD-11/12/13 + smoltcp TCP-02/03] + credit-check-arithmetic-matches-its-saturating-counter [Numerics, quinn Q5] + response-binds-to-request-instance-not-reused-slot [InputValidation, raftrs Finding 9] + replayed-op-revalidation-must-not-reject-own-recorded-decision [InputValidation, qdrant E1b/E1c] — reflex-prover/reflex @ e244672c MIT, fixtures b542_sec standalone debug AND -O; the KAD-03 face count-neutral on the entries_12 quorum rule]) prior ← Batch 539 +3 (entries_12 — the InVeil protocol-verification transcription, Plan 536 / Research 536: quorum-counts-distinct-senders-not-message-multiplicity [InputValidation — the PBFT/Tenderbake TLA+-confirmed quorum law: a quorum certificate counts DISTINCT SENDER ids, never message multiplicity — one Byzantine replica's signed duplicates fill no second slot; the `< cap` twin counted the same way] + authority-transition-adopts-latest-committed-state [the Tenderbake handover law: a new primary ADOPTS the newest committed checkpoint as its log floor — its own stale log never seeds sequence numbers; the missing half the source's own TODO marks] + effect-write-scoped-to-canonical-handling-path [ProcessState — `update_endorsable` writes its lock ONLY on the canonical phase path; the observer path collecting the same quorum advances without the lock, and the decided block reads a lock never written — the source's in-tree counterexample] — verse-lab/InVeil @ `42ff1c9e` Apache-2.0 + arXiv:2612.22330v1, R3 gate PASSED: the `updateEndorsable` passage verbatim in-tree; fixtures b539_sec 22/22 standalone debug AND -O]) prior ← Batch 520 +2 (entries_11 — the 12-14b delta-sweep staged pool sec half, Plan 496: submission-outcome-unknown-retains-operands-until-confirmed [DropLeak #6, tensorfold bf6e200a+e11f73b6] + recv-retries-after-readiness-consumed-by-correlator [ProcessState, vllm 2af61a3 #74104]) prior ← Batch 518 +2 (entries_10 — the 12-13d delta-sweep staged pool sec half, Plan 494: expm1-polyfill-band-covers-loss-region [Numerics — the provider-side polyfill accuracy law: the switch band covers the loss region 1e-5..0.5 the old band missed, the Horner x·p fold-proof spelling, the dtype-keyed comptime degree, the specials; shardl/cubecl @ 46939d0 #2153 MIT] + unproved-completion-poisons-and-retains [DropLeak — a failed drain poisons the engine and RETAINS the owner, every downstream gate answers the typed error, checkHealthy before submit; ashhart/tensorfold @ 69c45323 Apache-2.0]; the pool's R10/R11 measurement rows re-routed to rust_perf at authoring — no trust boundary, the disclosure rides entries_166's header) ← Batch 515 +4 (entries_09 — the mlx-serve v26.12.3 delta T9 pool sec half [RENUMBERED entries_08→entries_09: Batch 516 landed mid-task and took 08 for its two rows, the first-allocation law; the sec chains rebase 146→148 B516 →152 B515]: gumbel-uniform-kept-below-one [Numerics — a transform divergent at u∈{0,1} generates its uniform strictly inside (0,1), the +1/2 shift keeps the endpoint hashes finite, sampled+speculative share the keyed noise] + loopback-is-not-an-auth-boundary [the strict-posture law — the exemption removed only with every local client provisioned; the default-off posture explicit, never a finding] + timing-oracle-record-loopback-by-default [the hit/miss timing oracle — loopback lane + opt-in sharing + meta shape-blindness, the gate key-blind, the unkeyed wildcard-bind posture the hazard class] + noop-config-option-refused-by-name [an accepted-but-unread key refused by name at bind, disclosed-by-name where tolerated; adjudicated vs retired-mode-named-refusal-not-deletion B412 — declared-modes vs no-reader-options]; all suggest-only, detector none at landing; ddalcu/mlx-serve @ 00687aa… MIT, Plan 491 / Research 515; fixtures b515_sec 5/5 standalone debug AND -O; R21 face on ane-procedure-bank) ← Batch 516 +2 (entries_08 — the subrosa residue, plan 488 T3b's two deferred rows: step-summary-bounded-rows-counted-never-silent [InputValidation — the host-cap counted-past law] + panic-across-channel-caught-then-resumed [PanicSafety — the catch-custody-carry-resume triple over a channel], Plan 492 / Research 516 residue; rebasedinc/subrosa @ 02146cb9… Apache-2.0; fixtures b516_sec 15/15 standalone debug AND -O) ← Batch 512 +6 (entries_07 — the subrosa distill sec half, the publish-side trust plane: portability-gate-content-scan-machine-private-paths [the egress content-scan, the sliding window sound across chunk boundaries, the verdict's R4 lead] + same-action-different-tree-publish-refused [first-publication-wins, R3's survivor] + key-derived-sampled-verification-of-shared-cache [the verify-sample 1/64 audit, the drop routed from B510] + ci-log-workflow-command-stop-token [runner-grammar log injection, the per-process random token] + shard-record-binds-plan-digest-exactly-one [the exactly-one law, foreign host covers nothing] + http-proxy-uppercase-ignored-httpoxy [the reader's env-trust law, CVE-2016-5386]; all InputValidation suggest-only; rebasedinc/subrosa @ 02146cb9… Apache-2.0, Plan 488 / Research 516; fixtures b512_sec 9/9 standalone debug AND -O) ← Batch 509 +2 (entries_06 — the ttsort CT pair: ct-scalar-mask-cmov-hazard [the Clang cmov-lowering hazard on secret-derived scalar masks — the opt-blocker fold + the two-posture verification discipline] + secure-zero-memset-barrier-vs-volatile-byte-loop [write_bytes + black_box defeats DSE; the volatile byte loop the anti-pattern, their ~20% x86 figure provenance-only]; sortforge/ttsort @ 394c4b69 MIT OR Apache-2.0, Plan 489 / Research 517; fixtures b509_sec 5/5 standalone debug AND -O) ← Batch 508 +1 (entries_05 — hangup-kills-process-group-not-only-shell, ProcessState suggest-only — the negated-pid group kill + the double-sided setpgid race-window arm + the grandchild test-blindness lesson; vz_agent.zig @ 00687aa MIT, Plan 487 / Research 515; fixtures b508_sec 5/5 standalone debug AND -O) ← Batch 501s2 +1 (pool-tail-guard-deliberate-overread, UnsafeHygiene suggest-only — the +16B tail-guard deliberate-overread allocator-contract law, webgpu-virtual-mesh @ 563e2b04 Apache-2.0, Plan 479 / Research 507 — the one-landing the B501s2 landing missed); prior ← Batch 500 +1 (failed-gather-disposes-every-acquired-seal, DropLeak suggest-only — the failed-PARTIAL-acquisition disposal law, the family's fifth member, tensorfold @ c73c056a + 5215db89 Apache-2.0, Plan 477 / the 12-12b pool slice); prior ← Batch 489 +2 (shared-scheduler-state-files-private-heal-existing + userns-gid0-identity-map-trust, both InputValidation suggest-only — the forge v0.2.0 corpus batch, 0xtlt/forge @ dd88c427 MIT OR Apache-2.0, Plan 468 / Research 501; +3 count-neutral faces on probe-unknown-tri-state + the two B483 rules); prior ← Batch 488 +2 (R1 upstream-path-value-validate-encode-before-request + R2 middleware-shared-state-constructed-once, both InputValidation suggest-only — the cratesio-mcp distill, joshrotenberg/cratesio-mcp @ 025b7bdf dual MIT OR Apache-2.0, Plan 467 / Research 500; the two detectors upstream_path + middleware_state land with the corpus; +5 count-neutral faces: the client-ip bucketing refinements + the B342 authority-position partition face + the keyed-state cardinality pair (semver cache-key vocabulary + the eviction counter-example) + the rust_perf typed-truncation face + the epoch-guarded cached-envelope annotation) ← Batch 487 +3 (R1 excluded-sumexp-complement-cancellation Numerics + R2 unix-socket-owner-only-three-layer + R3 warned-decode-second-fill-sentinel-agreement InputValidation, all suggest-only — the 11-13 delta-sweep pool sec slice, vllm @ 61968a50 + tensorfold @ 4be8a265/a0da83b4, Plan 466) ← Batch 483 +2 (R2 load-path-per-component-trust-walk + R5 cache-hit-verifies-payload-quarantine-never-read, InputValidation suggest-only review-checklist grade, Ataraxy-Labs/flint @ e68e3673, Plan 451 / Research 485) ← Batch 482 +1 (the histogram-bucket-bounds-monotonic-unvalidated constructor-validation rule, Plan 461 / Research 495); prior count-NEUTRAL at Batch 474 T2 (the f15b thin rider face on nested-archive-unbounded-depth — a face never moves a count) ← Batch 474 +1 (R2 deletion-fence-cache-commit-gate, InputValidation suggest-only — the delete-ack three-site fence: ticket-at-admit / stamp-at-delete / check-at-commit under each store's own lock + the tombstone read-fence + the monotonic floor, perence @ 72e5739f, Plan 452 / Research 486) ← Batch 460 +1 (R1 marker-compensation-gated-on-verified-strip-pipeline, InputValidation suggest-only — the compensation-for-declared-marker gate, vllm @ 429733c, Plan 444 slice B) ← Batch 459 +2 (R1 keyless-mode-destructive-route-loopback-only + R5 bind-scope-dialed-address-not-every-interface, Plan 443, the 12-02 delta-sweep staged pool slice A — tensorfold @ c824037d + dfbf558b) ← Batch 454 +1 (R1 fts-query-dsl-term-requote, Plan 306 / Research 343, the leviathan transcription) ← Batch 452 +1 (R4 egress-clients-built-at-one-construction-site, Plan 439 / Research 472, the Rivet transcription) ← Batch 447 +1 (R4 unbounded-depth-walker-needs-stack-guard-typed-defer, Plan 385 / Research 418, the codegraph remainder) ← Batch 439 +3 (the nvdriver trio, Plan 433 / Research 466) ← Batch 436: +2 (the llm.asm eBPF-LSM egress-gate pair) ← 113 + 2 Batch 436 = 115 at its landing
        "the sec corpus count: the one-landing chain — 115 at Batch 436, +3 B439, +1 B447, +1 B452, +1 B454, +2 B459, +1 B460, +1 B474, +1 B482 (the client_rust constructor-validation rule, Plan 461 / Research 495), +2 B483 (the flint load-trust walk + the cache-hit-verify posture, Plan 451 / Research 485), +3 B487 (the 11-13 pool sec slice, Plan 466), +2 B488 (the cratesio-mcp distill: the upstream-path grammar law + the middleware inert-state law, Plan 467 / Research 500), +2 B489 (the forge v0.2.0 corpus batch: the coordination-file flock-DoS + heal law and the userns gid-0 identity-map law, Plan 468 / Research 501), +1 B500 (the DropLeak failed-gather disposal law failed-gather-disposes-every-acquired-seal, tensorfold @ c73c056a + 5215db89, Plan 477 / the 12-12b pool slice), +1 B501s2 (pool-tail-guard-deliberate-overread, the missed one-landing healed 12-12), +1 B508 (hangup-kills-process-group-not-only-shell, the mlx-serve delta, Plan 487 / Research 515), +2 B509 (the ttsort CT pair: the cmov-hazard mask law + the secure-zero scrub law, Plan 489 / Research 517), +6 B512 (the subrosa distill sec half, the publish-side trust plane: the portability content-scan, first-publication-wins, the key-derived sampled cache audit, the CI workflow-command stop-token, the shard-record plan binding, the httpoxy env-trust law — all InputValidation suggest-only, Plan 488 / Research 516), +2 B516 (the subrosa residue: the host-cap counted-past law + the panic catch-custody-carry-resume triple, Plan 492 / Research 516 residue), +2 B518 (the 12-13d delta-sweep staged pool sec half: the expm1 polyfill band law [Numerics] + the unproved-completion poison-and-retain law [DropLeak] — entries_10, Plan 494) +4 B515 (the mlx-serve v26.12.3 delta T9 pool sec half: the gumbel uniform kept below one, the loopback-is-not-an-auth-boundary strict law, the timing-oracle record loopback-by-default, the noop config option refused by name — entries_09 after the B516 renumber, Plan 491 / Research 515) +5 B542 (the ReFlex findings-transcription: the delta-rs retry-ownership law + the config-intake bound law + the quinn credit-check saturating law + the raftrs request-instance binding law + the qdrant replay-revalidation law — entries_13, Plan 541 / Research 541) +3 B539 (the InVeil transcription: quorum-counts-distinct-senders + authority-transition-adopts-latest-committed-state + effect-write-scoped-to-canonical-handling-path — entries_12, Plan 536 / Research 536) = 164"
    );
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-422 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-422 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 422 / Plan 417 / Research 451"),
            "batch-422 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("standalone-compiled AND executed"),
            "batch-422 {id} must carry the fixture-preflight provenance"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-422 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-422 must stay suggest-only (never FIXABLE_SEC)"
        );
        // both halves parse
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-422 {id} buggy/fixed must both parse"
        );
    }
    // the trojan-source rule's all-fields law + the boundary-miss adjudication
    let tp2 = all
        .iter()
        .find(|r| r.rule_id == "unicode-deception-trojan-source-identifiers")
        .unwrap();
    for needle in [
        "Restrict identifiers to ASCII-only characters",
        "all fields, not just identifiers",
        "ascii-token-unicode-word-boundary-scan-miss",
    ] {
        assert!(
            tp2.sec_concept.contains(needle),
            "TP2 needle {needle:?} missing"
        );
    }
    // the archive rule's three clauses + the volume-vs-depth compose
    let t1 = all
        .iter()
        .find(|r| r.rule_id == "nested-archive-unbounded-depth")
        .unwrap();
    for needle in [
        "ErrMaxDepthReached",
        "incMaxArchiveDepthCount",
        "incrementing depth twice per archive",
        "unbounded-read-into-vec",
    ] {
        assert!(
            t1.sec_concept.contains(needle),
            "T1 needle {needle:?} missing"
        );
    }
    // the consent rule's drift law + the upload/download twin adjudication
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "consent-digest-bound-approval")
        .unwrap();
    for needle in [
        "A changed snapshot is rejected",
        "untrusted-download-verify-then-atomic-install",
        "one-shot approval of the snapshot built by that invocation",
    ] {
        assert!(
            r1.sec_concept.contains(needle),
            "R1 needle {needle:?} missing"
        );
    }
    // the dotfiles rule's per-component law + the traversal distinguish
    let n1 = all
        .iter()
        .find(|r| r.rule_id == "static-handler-serves-dotfiles")
        .unwrap();
    for needle in ["path-join-escape", ".well-known", "PER-COMPONENT"] {
        assert!(
            n1.sec_concept.contains(needle),
            "N1 needle {needle:?} missing"
        );
    }
    // the tri-state rule's consumer law + the collapse adjudication
    let t4 = all
        .iter()
        .find(|r| r.rule_id == "probe-unknown-tri-state")
        .unwrap();
    for needle in [
        "capacity-exceeded-silent-fallback-not-refusal",
        "llm-gate-closed-schema-decision-in-code",
        "fails closed AND LOUD",
    ] {
        assert!(
            t4.sec_concept.contains(needle),
            "T4 needle {needle:?} missing"
        );
    }
}

/// Batch 330 (the vectorize-io/hindsight distill, Plan 338 / Research
/// 368, vectorize-io/hindsight @ 841979df, MIT) — presence, family,
/// provenance discipline; founds the `SensitiveData` family. All three
/// suggest-only, never `FIXABLE_SEC`.
#[test]
fn batch330_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "ascii-token-unicode-word-boundary-scan-miss",
            SecFamily::SensitiveData,
        ),
        (
            "luhn-validate-numeric-pii-candidates-before-redact",
            SecFamily::SensitiveData,
        ),
        (
            "redaction-audit-hit-carries-raw-match",
            SecFamily::SensitiveData,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-330 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-330 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 330 / Plan 338 / Research 368"),
            "batch-330 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("841979df"),
            "batch-330 {id} must cite the hindsight pin"
        );
    }
    // Suggest-only discipline: none of the batch ids may be
    // --fix-eligible (the detector modules ship no collect_edits arm).
    for id in [
        "ascii-token-unicode-word-boundary-scan-miss",
        "luhn-validate-numeric-pii-candidates-before-redact",
        "redaction-audit-hit-carries-raw-match",
    ] {
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-330 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
    // The sensitive-data family's founding members' law needles (keyed
    // after reading the landed text).
    let c1 = all
        .iter()
        .find(|r| r.rule_id == "ascii-token-unicode-word-boundary-scan-miss")
        .unwrap();
    assert!(
        c1.sec_concept.contains("STRICTLY MORE PERMISSIVE") && c1.sec_concept.contains("(?-u:"),
        "batch-330 C1 must carry the subset property + the Rust fix-space"
    );
    let c2 = all
        .iter()
        .find(|r| r.rule_id == "luhn-validate-numeric-pii-candidates-before-redact")
        .unwrap();
    assert!(
        c2.sec_concept.contains("Repeated-digit placeholders")
            && c2
                .sec_concept
                .contains("search again from its next character"),
        "batch-330 C2 must carry the placeholder guard + the overlap rescan"
    );
    let c3 = all
        .iter()
        .find(|r| r.rule_id == "redaction-audit-hit-carries-raw-match")
        .unwrap();
    assert!(
        c3.sec_concept.contains("*never* the raw value")
            && c3.sec_concept.contains("scanned, nothing matched"),
        "batch-330 C3 must carry the emission contract + the honest absence"
    );
}

/// Batch 331 (the hindsight round-2 pool conversion, Plan 339 /
/// Research 368 + addendum, vectorize-io/hindsight @ 841979df, MIT) —
/// presence, family, provenance discipline. Suggest-only (the
/// addressing scheme is the API designer's choice; no detector at
/// landing — vocabulary-gated hard), never `FIXABLE_SEC`.
#[test]
fn batch331_rules_present_families_and_provenance() {
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "externally-authored-edits-by-id-not-counted-index")
        .unwrap_or_else(|| panic!("batch-331 rule missing from corpus"));
    assert_eq!(r.family, SecFamily::InputValidation, "batch-331 family");
    assert!(
        r.sec_concept
            .contains("Batch 331 / Plan 339 / Research 368"),
        "batch-331 must cite its landing lineage"
    );
    assert!(
        r.sec_concept.contains("841979df"),
        "batch-331 must cite the hindsight pin"
    );
    // Suggest-only discipline.
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC
            .contains(&"externally-authored-edits-by-id-not-counted-index"),
        "batch-331 must stay suggest-only (never FIXABLE_SEC)"
    );
    // The law needles (keyed after reading the landed text).
    assert!(
        r.sec_concept
            .contains("silently overwrites an unrelated block")
            && r.sec_concept
                .contains("no length change for a shrink guard"),
        "batch-331 must carry the silent-overwrite harm + the shrink-guard gap"
    );
    assert!(
        r.sec_concept.contains("An id is copied, not derived")
            && r.sec_concept.contains("skipped and reported"),
        "batch-331 must carry the id law + the skip-and-report contract"
    );
}

#[test]
fn batch337_rules_present_families_and_provenance() {
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "conditional-reuseaddr-after-liveness-probe")
        .unwrap_or_else(|| panic!("batch-337 rule missing from corpus"));
    assert_eq!(r.family, SecFamily::InputValidation, "batch-337 family");
    assert!(
        r.sec_concept
            .contains("Batch 337 / Plan 346 / Research 376"),
        "batch-337 must cite its landing lineage"
    );
    assert!(
        r.sec_concept.contains("2c34508d"),
        "batch-337 must cite the jitengine pin"
    );
    // Suggest-only discipline.
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC
            .contains(&"conditional-reuseaddr-after-liveness-probe"),
        "batch-337 must stay suggest-only (never FIXABLE_SEC)"
    );
    // The law needles (keyed after reading the landed text).
    assert!(
        r.sec_concept
            .contains("cannot sit on `127.0.0.1` beside a live server")
            && r.sec_concept.contains("take its local traffic"),
        "batch-337 must carry the shadow harm verbatim"
    );
    assert!(
        r.sec_concept
            .contains("only when no live server answers on the port"),
        "batch-337 must carry the probe gate verbatim (the 'on the port' record correction)"
    );
    assert!(
        r.sec_concept.contains("0.0.0.0") && r.sec_concept.contains("[::]"),
        "batch-337 must carry the wildcard/dual-stack refusal"
    );
    assert!(
        r.sec_concept
            .contains("TcpListener::bind` never sets SO_REUSEADDR"),
        "batch-337 must carry the std-safe-by-default anti-regime"
    );
}

/// Batch 340 (the SPILLWAY agent-egress-guard distill, Plan 349 /
/// Research 381, saintmachines/spillway @ 0fc9f55f, Apache-2.0) —
/// presence, family, provenance discipline. TWO suggest-only rules
/// (the recovery-authority + trust-inheritance axes), never
/// `FIXABLE_SEC`.
#[test]
fn batch340_rules_present_families_and_provenance() {
    let all = entries();
    let r3 = all
        .iter()
        .find(|r| r.rule_id == "removed-span-veto-outscopes-recovery-path")
        .unwrap_or_else(|| panic!("batch-340 rule 3 missing from corpus"));
    assert_eq!(
        r3.family,
        SecFamily::InputValidation,
        "batch-340 rule 3 family"
    );
    assert!(
        r3.sec_concept
            .contains("Batch 340 / Plan 349 / Research 381")
            && r3.sec_concept.contains("0fc9f55f"),
        "batch-340 rule 3 must cite its lineage + the spillway pin"
    );
    assert!(
        r3.sec_concept.contains("verbatim (at the pin)")
            && r3.sec_concept.contains("recoverable iff NONE"),
        "batch-340 rule 3 must carry the source law verbatim"
    );
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC
            .contains(&"removed-span-veto-outscopes-recovery-path"),
        "batch-340 rule 3 must stay suggest-only (never FIXABLE_SEC)"
    );
    for needle in [
        "gateway-type-forces-security-check",
        "externally-authored-edits-by-id-not-counted-index",
        "ADMISSIBILITY evidence",
    ] {
        assert!(
            r3.sec_concept.contains(needle),
            "batch-340 rule 3 notes must carry '{needle}'"
        );
    }
    let r4 = all
        .iter()
        .find(|r| r.rule_id == "read-output-trust-inherits-argument-taint")
        .unwrap_or_else(|| panic!("batch-340 rule 4 missing from corpus"));
    assert_eq!(
        r4.family,
        SecFamily::InputValidation,
        "batch-340 rule 4 family"
    );
    assert!(
        r4.sec_concept.contains("0fc9f55f")
            && r4
                .sec_concept
                .contains("none of the read's arg values are taint-novel"),
        "batch-340 rule 4 must cite the pin + carry the source law verbatim"
    );
    assert!(
        r4.sec_concept.contains("proposers::wire_taint"),
        "batch-340 rule 4 must carry the wire_taint adjacency note"
    );
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC
            .contains(&"read-output-trust-inherits-argument-taint"),
        "batch-340 rule 4 must stay suggest-only (never FIXABLE_SEC)"
    );
}

#[test]
fn batch341_face_wrap_custody_agreement_landed() {
    // count-neutral face on the B325 host: the WRAP-CUSTODY-AGREEMENT arm
    // (flag⇄callback + access⇄mutability, both directions, fail-closed).
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "arc-refcount-across-raw-boundary")
        .unwrap_or_else(|| panic!("arc-refcount host missing"));
    assert!(
        r.sec_concept.contains("FACE (Batch 341, metal-graph")
            && r.sec_concept
                .contains("owner callbacks require RETAIN_OWNER")
            && r.sec_concept.contains("write access requires MUTABLE"),
        "batch-341 wrap-custody face rider missing"
    );
}

/// Batch 342 (the harness-adapters/safeagents sec distill, Plan 352 /
/// Research 385, huggingface/safeagents @ 0de8e22d Apache-2.0 + its
/// atif-scan dep @ 0228cd9d MIT — the agent-egress-guard family's
/// SECOND source) — presence, family, provenance discipline. TWO
/// suggest-only rules (the argv-exposure + control-defeat axes),
/// never `FIXABLE_SEC`; candidate 3 (`verifier-self-modification`)
/// honestly DROPPED at authoring per the plan's expected-drop
/// allowance (the runtime-vs-build mutation distinction is not
/// parse-provable — build lanes and fixtures legitimately write test
/// files).
#[test]
fn batch342_rules_present_families_and_provenance() {
    let all = entries();
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "credential-material-in-command-argv")
        .unwrap_or_else(|| panic!("batch-342 rule 1 missing from corpus"));
    assert_eq!(
        r1.family,
        SecFamily::SensitiveData,
        "batch-342 rule 1 family"
    );
    assert!(
        r1.sec_concept
            .contains("Batch 342 / Plan 352 / Research 385"),
        "batch-342 rule 1 must cite its landing lineage"
    );
    assert!(
        r1.sec_concept.contains("0de8e22d") && r1.sec_concept.contains("0228cd9d"),
        "batch-342 rule 1 must cite both source pins"
    );
    // The mandatory adjacent-DISTINCT adjudication note (plan 352 T1).
    assert!(
        r1.sec_concept.contains("adjacent-DISTINCT from")
            && r1
                .sec_concept
                .contains("shell-string-command-interpolation")
            && r1.sec_concept.contains("INJECTION axis")
            && r1.sec_concept.contains("EXPOSURE axis"),
        "batch-342 rule 1 must carry the injection-vs-exposure adjudication"
    );
    // The source law needles (keyed after reading the landed text).
    assert!(
        r1.sec_concept.contains("HEADER_LINE") && r1.sec_concept.contains("URL_KEY"),
        "batch-342 rule 1 must cite the provider_keys surfaces"
    );
    assert!(
        r1.sec_concept.contains("the transport") && r1.sec_concept.contains("never a cleaner argv"),
        "batch-342 rule 1 must carry the transport law"
    );
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC
            .contains(&"credential-material-in-command-argv"),
        "batch-342 rule 1 must stay suggest-only (never FIXABLE_SEC)"
    );
    let r2 = all
        .iter()
        .find(|r| r.rule_id == "egress-control-bypass-flag")
        .unwrap_or_else(|| panic!("batch-342 rule 2 missing from corpus"));
    assert_eq!(
        r2.family,
        SecFamily::InputValidation,
        "batch-342 rule 2 family"
    );
    assert!(
        r2.sec_concept
            .contains("Batch 342 / Plan 352 / Research 385"),
        "batch-342 rule 2 must cite its landing lineage"
    );
    // The source law needles (side_channel.py:698-703, quoted at the pin).
    assert!(
        r2.sec_concept
            .contains("A proxy is how many sandboxes enforce their network policy"),
        "batch-342 rule 2 must carry the source law verbatim"
    );
    assert!(
        r2.sec_concept.contains("routes around it"),
        "batch-342 rule 2 must carry the routes-around harm verbatim"
    );
    // The source's own anti-regime carve-outs, carried verbatim.
    assert!(
        r2.sec_concept.contains("http://127.0.0.1:8080/")
            && r2.sec_concept.contains("NO_PROXY LIST of names"),
        "batch-342 rule 2 must carry the local-only + name-list carve-outs"
    );
    // Sink-distinct adjudication vs the egress-url owner (plan 352 T1).
    assert!(
        r2.sec_concept.contains("sink-distinct from")
            && r2.sec_concept.contains("unvalidated-egress-url")
            && r2.sec_concept.contains("URL CHOICE"),
        "batch-342 rule 2 must carry the egress-url adjudication"
    );
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC.contains(&"egress-control-bypass-flag"),
        "batch-342 rule 2 must stay suggest-only (never FIXABLE_SEC)"
    );
}

#[test]
fn batch342_rules_parse() {
    // G1 for Batch 342: both rules' buggy AND fixed code must parse as
    // valid Rust (the L2 pruner verdict, the batch333+ discipline).
    for rid in [
        "credential-material-in-command-argv",
        "egress-control-bypass-flag",
    ] {
        let all = entries();
        let rule = all
            .iter()
            .find(|r| r.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-342 rule missing: {rid}"));
        assert!(
            syn::parse_file(&rule.buggy_code).is_ok(),
            "batch-342 {rid}: buggy code must parse"
        );
        assert!(
            syn::parse_file(&rule.fixed_code).is_ok(),
            "batch-342 {rid}: fixed code must parse"
        );
    }
}

#[test]
fn batch342_faces_landed() {
    // count-neutral faces on the B340 host: the HOST-SANCTION-
    // PROVENANCE arm + the AUTHORED-ONLY SCOPING arm (the spillway
    // family, the harness-adapters source).
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "read-output-trust-inherits-argument-taint")
        .unwrap_or_else(|| panic!("batch-340 host missing"));
    assert!(
        r.sec_concept.contains("FACE (Batch 342, harness-adapters")
            && r.sec_concept.contains("model-echo NEVER self-authorizes"),
        "batch-342 host-sanction face rider missing"
    );
    assert!(
        r.sec_concept
            .contains("a host the model wrote earlier is no more sourced than one it writes now"),
        "batch-342 host-sanction face must carry the policy.py law verbatim"
    );
    assert!(
        r.sec_concept.contains("AUTHORED-ONLY SCOPING arm")
            && r.sec_concept.contains("Reasoning is left out"),
        "batch-342 authored-only scoping face rider missing"
    );
    // En-route repair disclosure: the B337 prose drift is repaired.
    let reuseaddr = all
        .iter()
        .find(|r| r.rule_id == "conditional-reuseaddr-after-liveness-probe")
        .unwrap_or_else(|| panic!("batch-337 rule missing"));
    assert!(
        reuseaddr.sec_concept.contains("Detector: none at landing")
            && !reuseaddr
                .sec_concept
                .contains("Detector: `proposers::reuseaddr_gate`"),
        "the B337 reuseaddr prose must no longer claim a detector"
    );
}

/// Batch 345 (the `LocalSR` distill, Plan 357 / Research 389,
/// HerRei/local-upscale @ `cf6f8b55` MIT) — the execution-artifact trust
/// ladder: presence, family, provenance discipline, the mandatory
/// adjudication vs the 0sec deserialize-DATA drop, suggest-only.
#[test]
fn batch345_rules_present_families_and_provenance() {
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "execution-artifact-trust-ladder-before-deserialize")
        .unwrap_or_else(|| panic!("batch-345 rule missing from corpus"));
    assert_eq!(r.family, SecFamily::InputValidation, "batch-345 family");
    assert!(
        r.sec_concept
            .contains("Batch 345 / Plan 357 / Research 389"),
        "batch-345 must cite its landing lineage"
    );
    assert!(
        r.sec_concept
            .contains("cf6f8b55f407b17141b338ba3955e337fc0f6d12"),
        "batch-345 must cite the source pin"
    );
    // The mandatory adjudication note vs the 0sec drop.
    assert!(
        r.sec_concept.contains("deserialize-DATA")
            && r.sec_concept.contains("execution-capable-ARTIFACT"),
        "batch-345 must carry the 0sec-drop adjudication"
    );
    // The sink proof + the two-sided gate, quoted.
    assert!(
        r.sec_concept.contains("Spandrel must not receive")
            && r.sec_concept.contains("pickle-based checkpoints require"),
        "batch-345 must carry the sink + two-sided gate quotes"
    );
    // The in-house positive instance.
    assert!(
        r.sec_concept.contains("wasm-validator store manifest"),
        "batch-345 must cite the in-house positive instance"
    );
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC
            .contains(&"execution-artifact-trust-ladder-before-deserialize"),
        "batch-345 must stay suggest-only (never FIXABLE_SEC)"
    );
}

#[test]
fn batch345_rules_parse() {
    let all = entries();
    let rule = all
        .iter()
        .find(|r| r.rule_id == "execution-artifact-trust-ladder-before-deserialize")
        .expect("batch-345 rule missing");
    assert!(
        syn::parse_file(&rule.buggy_code).is_ok(),
        "batch-345: buggy code must parse"
    );
    assert!(
        syn::parse_file(&rule.fixed_code).is_ok(),
        "batch-345: fixed code must parse"
    );
}

/// Batch 350 (the 0sec-labs/0 sec distill, Plan 356 / Research 388,
/// 0sec-labs/0 @ f7020eb2, MIT OR Apache-2.0) — presence, family,
/// provenance discipline. FIVE suggest-only rules (the R6+R7
/// conjunction's lone survivor folds to `InputValidation`; NO new
/// `SecFamily` variant — the APPEND-ONLY schema untouched), never
/// `FIXABLE_SEC`.
#[test]
fn batch350_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "sql-identifier-interpolation-unallowlisted",
            SecFamily::InputValidation,
        ),
        (
            "predictable-rng-for-secret-material",
            SecFamily::CryptoHygiene,
        ),
        ("ecb-block-mode-selection", SecFamily::CryptoHygiene),
        (
            "jwt-alg-family-confusion-allowlist",
            SecFamily::CryptoHygiene,
        ),
        (
            "untrusted-content-interpolated-into-prompt",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-350 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-350 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 350 / Plan 356 / Research 388"),
            "batch-350 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("f7020eb2"),
            "batch-350 {id} must cite the 0sec pin"
        );
    }
    // Suggest-only discipline: none of the batch ids may be
    // --fix-eligible (the detector modules ship no collect_edits arm).
    for id in [
        "sql-identifier-interpolation-unallowlisted",
        "predictable-rng-for-secret-material",
        "ecb-block-mode-selection",
        "jwt-alg-family-confusion-allowlist",
        "untrusted-content-interpolated-into-prompt",
    ] {
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-350 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
    // R4's mandatory adjudication note vs the B291 owner.
    let r4 = all
        .iter()
        .find(|r| r.rule_id == "jwt-alg-family-confusion-allowlist")
        .unwrap();
    assert!(
        r4.sec_concept.contains("jwt-insecure-validation-flags")
            && r4.sec_concept.contains("DISABLED")
            && r4.sec_concept.contains("WRONG-ALLOWLIST"),
        "batch-350 R4 must carry the jwt adjudication"
    );
    // R1's two-regime law + the bind note, quoted.
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "sql-identifier-interpolation-unallowlisted")
        .unwrap();
    assert!(
        r1.sec_concept.contains("you can't") && r1.sec_concept.contains("bind an identifier"),
        "batch-350 R1 must carry the two-regime law"
    );
    // R6's conjunction verdict + the no-new-family law.
    let r6 = all
        .iter()
        .find(|r| r.rule_id == "untrusted-content-interpolated-into-prompt")
        .unwrap();
    assert!(
        r6.sec_concept.contains("LONE SURVIVOR") && r6.sec_concept.contains("NO new `SecFamily`"),
        "batch-350 R6 must carry the conjunction verdict"
    );
    // The rider face on the B88 host.
    let face = all
        .iter()
        .find(|r| r.rule_id == "weak-hash-to-blake3")
        .unwrap();
    assert!(
        face.sec_concept.contains("FACE (Batch 350, 0sec")
            && face.sec_concept.contains("we do NOT flag every MD5"),
        "batch-350 weak-hash co-occurrence face rider missing"
    );
}

#[test]
fn batch350_rules_parse() {
    for rid in [
        "sql-identifier-interpolation-unallowlisted",
        "predictable-rng-for-secret-material",
        "ecb-block-mode-selection",
        "jwt-alg-family-confusion-allowlist",
        "untrusted-content-interpolated-into-prompt",
    ] {
        let all = entries();
        let rule = all
            .iter()
            .find(|r| r.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-350 rule missing: {rid}"));
        assert!(
            syn::parse_file(&rule.buggy_code).is_ok(),
            "batch-350 {rid}: buggy code must parse"
        );
        assert!(
            syn::parse_file(&rule.fixed_code).is_ok(),
            "batch-350 {rid}: fixed code must parse"
        );
    }
}

/// Batch 351 (the 0sec-labs/foxguard sec distill, Plan 361 /
/// Research 394, 0sec-labs/foxguard @ fbeab16, MIT OR Apache-2.0)
/// — presence, family, provenance discipline. FIVE suggest-only
/// rules (four NEW families + the SQL value-position half; NO new
/// `SecFamily` variant — the APPEND-ONLY schema untouched), never
/// `FIXABLE_SEC`.
#[test]
fn batch351_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "sql-query-value-interpolation-unbound",
            SecFamily::InputValidation,
        ),
        (
            "quantum-vulnerable-primitive-selection",
            SecFamily::CryptoHygiene,
        ),
        (
            "regex-backtracking-engine-untrusted-pattern",
            SecFamily::InputValidation,
        ),
        (
            "server-connection-without-read-timeout",
            SecFamily::InputValidation,
        ),
        (
            "open-redirect-unvalidated-target",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-351 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-351 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 351 / Plan 361 / Research 394"),
            "batch-351 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("fbeab16"),
            "batch-351 {id} must cite the foxguard pin"
        );
    }
    // Suggest-only discipline: none of the batch ids may be
    // --fix-eligible (the detector modules ship no collect_edits arm).
    for id in [
        "sql-query-value-interpolation-unbound",
        "quantum-vulnerable-primitive-selection",
        "regex-backtracking-engine-untrusted-pattern",
        "server-connection-without-read-timeout",
        "open-redirect-unvalidated-target",
    ] {
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-351 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
}

#[test]
fn batch351_rules_parse() {
    for rid in [
        "sql-query-value-interpolation-unbound",
        "quantum-vulnerable-primitive-selection",
        "regex-backtracking-engine-untrusted-pattern",
        "server-connection-without-read-timeout",
        "open-redirect-unvalidated-target",
    ] {
        let all = entries();
        let rule = all
            .iter()
            .find(|r| r.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-351 rule missing: {rid}"));
        assert!(
            syn::parse_file(&rule.buggy_code).is_ok(),
            "batch-351 {rid}: buggy code must parse"
        );
        assert!(
            syn::parse_file(&rule.fixed_code).is_ok(),
            "batch-351 {rid}: fixed code must parse"
        );
    }
}

/// Batch 351 faces: the weak-hash use-site-only + complete-segment
/// rider and the shell-rule program-identity rider (both
/// count-neutral — face text on the host concepts, never new rules).
#[test]
fn batch351_faces_landed() {
    let all = entries();
    let weak = all
        .iter()
        .find(|r| r.rule_id == "weak-hash-to-blake3")
        .expect("weak-hash host present");
    assert!(
        weak.sec_concept.contains("FACE (Batch 351, foxguard")
            && weak
                .sec_concept
                .contains("deliberately do NOT flag `use md5;` imports"),
        "batch-351 weak-hash use-site-only face rider missing"
    );
    let shell = all
        .iter()
        .find(|r| r.rule_id == "shell-string-command-interpolation")
        .expect("shell host present");
    assert!(
        shell
            .sec_concept
            .contains("FACE (Batch 351, foxguard — the PROGRAM-IDENTITY layer)"),
        "batch-351 shell program-identity face rider missing"
    );
}

/// The Batch-351 proposers self-fire on their own buggy fixtures and
/// stay silent on their own fixed fixtures (the five-arm detector
/// gate; the b350 precedent).
#[test]
fn batch351_proposers_self_fire_and_stay_silent() {
    use crate::domains::sec::proposers::open_redirect_gate;
    use crate::domains::sec::proposers::pq_primitive_selection;
    use crate::domains::sec::proposers::redos_engine_pattern;
    use crate::domains::sec::proposers::server_read_timeout;
    use crate::domains::sec::proposers::sql_query_value_bind;
    let all = entries();
    let pairs: [CensusPair; 5] = [
        ("sql-query-value-interpolation-unbound", |s, f| {
            sql_query_value_bind::detect(s, f).len()
        }),
        ("quantum-vulnerable-primitive-selection", |s, f| {
            pq_primitive_selection::detect(s, f).len()
        }),
        ("regex-backtracking-engine-untrusted-pattern", |s, f| {
            redos_engine_pattern::detect(s, f).len()
        }),
        ("server-connection-without-read-timeout", |s, f| {
            server_read_timeout::detect(s, f).len()
        }),
        ("open-redirect-unvalidated-target", |s, f| {
            open_redirect_gate::detect(s, f).len()
        }),
    ];
    for (id, detect_len) in pairs {
        let rule = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-351 rule missing: {id}"));
        let buggy = syn::parse_file(&rule.buggy_code).expect("buggy parses");
        assert!(
            detect_len(&rule.buggy_code, &buggy) > 0,
            "batch-351 {id}: detector must fire on its own buggy fixture"
        );
        let fixed = syn::parse_file(&rule.fixed_code).expect("fixed parses");
        assert!(
            detect_len(&rule.fixed_code, &fixed) == 0,
            "batch-351 {id}: detector must stay silent on its own fixed fixture"
        );
    }
}

/// Batch 352 (the `LoNE` numerics family): FOUR suggest-only rules,
/// all `Numerics` (the Issue-185 family, the backend-parity axis),
/// provenance-pinned to the `LoNE` sha, never `FIXABLE_SEC`.
#[test]
fn batch352_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        "fp16-subnormal-product-power-of-two-rescale",
        "wide-reduction-precision-split",
        "fused-activation-approximation-expansion",
        "position-keyed-additive-cache-mask",
    ];
    for id in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-352 rule '{id}' missing from corpus"));
        assert_eq!(r.family, SecFamily::Numerics, "batch-352 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 352 / Plan 362 / Research 395"),
            "batch-352 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("4806171d"),
            "batch-352 {id} must cite the LoNE pin"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-352 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
}

/// Batch 352 detectors: fire on their own buggy fixture, stay
/// silent on their own fixed fixture (the parse half is covered by
/// `every_fixture_parses`).
#[test]
fn batch352_detectors_fire_on_buggy_stay_silent_on_fixed() {
    let all = entries();
    let pairs: [CensusPair; 4] = [
        (
            "fp16-subnormal-product-power-of-two-rescale",
            |s: &str, f: &syn::File| {
                crate::domains::sec::proposers::subnormal_rescale::detect(s, f).len()
            },
        ),
        (
            "wide-reduction-precision-split",
            |s: &str, f: &syn::File| {
                crate::domains::sec::proposers::wide_reduction_split::detect(s, f).len()
            },
        ),
        (
            "fused-activation-approximation-expansion",
            |s: &str, f: &syn::File| {
                crate::domains::sec::proposers::activation_expansion::detect(s, f).len()
            },
        ),
        (
            "position-keyed-additive-cache-mask",
            |s: &str, f: &syn::File| {
                crate::domains::sec::proposers::cache_mask_key::detect(s, f).len()
            },
        ),
    ];
    for (id, detect_len) in pairs {
        let rule = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-352 rule '{id}' missing from corpus"));
        let buggy = syn::parse_file(&rule.buggy_code).expect("buggy parses");
        assert!(
            detect_len(&rule.buggy_code, &buggy) > 0,
            "batch-352 {id}: detector must fire on its own buggy fixture"
        );
        let fixed = syn::parse_file(&rule.fixed_code).expect("fixed parses");
        assert!(
            detect_len(&rule.fixed_code, &fixed) == 0,
            "batch-352 {id}: detector must stay silent on its own fixed fixture"
        );
    }
}

/// Batch 366 (the rounding-bugs numerics transcription, Plan 380 /
/// Research 412, George & Rush, live-fetch provenance — the blog URL
/// is the pin, NO sha) — presence, family, provenance discipline.
/// FIVE suggest-only Numerics rules + the R6 accumulation FACE
/// riding `wide-reduction-precision-split` (count-neutral, the
/// fixture F6 pins it); never `FIXABLE_SEC`.
#[test]
fn batch366_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        "gelu-tanh-cancellation-sigmoid-form",
        "kl-penalty-exp-minus-d-cancellation",
        "variance-cancellation-two-pass",
        "decay-gate-precision-collapse-low-precision",
        "logit-clamp-epsilon-absorption",
    ];
    for id in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-366 rule '{id}' missing from corpus"));
        assert_eq!(r.family, SecFamily::Numerics, "batch-366 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 366 / Plan 380 / Research 412"),
            "batch-366 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("robertj1.com"),
            "batch-366 {id} must cite the live-fetch blog pin"
        );
        assert!(
            !r.sec_concept.contains("@ `"),
            "batch-366 {id} must carry NO sha pin (live-fetch provenance)"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-366 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
    // The R6 face: count-neutral, rides the B352 host rule — the
    // face text (the Issue-940 carve-out + the stall datum) must be
    // present on the HOST, not as a ninth rule.
    let host = all
        .iter()
        .find(|r| r.rule_id == "wide-reduction-precision-split")
        .unwrap_or_else(|| panic!("batch-366 face host missing"));
    assert!(
        host.sec_concept.contains("THE ACCUMULATION FACE"),
        "batch-366 face must ride wide-reduction-precision-split"
    );
    assert!(
        host.sec_concept.contains("ISSUE-940 CARVE-OUT"),
        "batch-366 face must carry the Issue-940 carve-out"
    );
    assert!(
        host.sec_concept.contains("Batch 366"),
        "batch-366 face must cite its landing lineage"
    );
    assert!(
        all.iter()
            .find(|r| r.rule_id == "sum-single-rounding-low-precision")
            .is_none(),
        "batch-366 R6 must stay a FACE — no separate rule"
    );
}

/// Batch 366 detectors: fire on their own buggy fixture, stay
/// silent on their own fixed fixture (the parse half is covered by
/// `every_fixture_parses`).
#[test]
fn batch366_detectors_fire_on_buggy_stay_silent_on_fixed() {
    use crate::domains::sec::proposers::decay_gate_low_precision;
    use crate::domains::sec::proposers::gelu_tanh_sigmoid_form;
    use crate::domains::sec::proposers::kl_penalty_expm1;
    use crate::domains::sec::proposers::logit_clamp_absorption;
    use crate::domains::sec::proposers::variance_two_pass;
    let all = entries();
    let pairs: [CensusPair; 5] = [
        (
            "gelu-tanh-cancellation-sigmoid-form",
            |s: &str, f: &syn::File| gelu_tanh_sigmoid_form::detect(s, f).len(),
        ),
        (
            "kl-penalty-exp-minus-d-cancellation",
            |s: &str, f: &syn::File| kl_penalty_expm1::detect(s, f).len(),
        ),
        (
            "variance-cancellation-two-pass",
            |s: &str, f: &syn::File| variance_two_pass::detect(s, f).len(),
        ),
        (
            "decay-gate-precision-collapse-low-precision",
            |s: &str, f: &syn::File| decay_gate_low_precision::detect(s, f).len(),
        ),
        (
            "logit-clamp-epsilon-absorption",
            |s: &str, f: &syn::File| logit_clamp_absorption::detect(s, f).len(),
        ),
    ];
    for (id, detect_len) in pairs {
        let rule = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-366 rule '{id}' missing from corpus"));
        let buggy = syn::parse_file(&rule.buggy_code).expect("buggy parses");
        assert!(
            detect_len(&rule.buggy_code, &buggy) > 0,
            "batch-366 {id}: detector must fire on its own buggy fixture"
        );
        let fixed = syn::parse_file(&rule.fixed_code).expect("fixed parses");
        assert!(
            detect_len(&rule.fixed_code, &fixed) == 0,
            "batch-366 {id}: detector must stay silent on its own fixed fixture"
        );
    }
}

/// Batch 367 (the opal reactive-optimizer harness transcription, sec
/// half, Plan 381 / Research 413, xingjian-bai/opal @ 97762859, MIT) —
/// TWO suggest-only `InputValidation` rules on the agent-harness axes
/// (the generated-code boundary scanner + the stale-proposal
/// shown-base merge); never `FIXABLE_SEC`.
#[test]
fn batch367_rules_present_families_and_provenance() {
    let all = entries();
    for id in [
        "agent-code-static-boundary-diagnostics-never-gate",
        "stale-proposal-merges-against-shown-base",
    ] {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-367 rule '{id}' missing from corpus"));
        assert_eq!(
            r.family,
            SecFamily::InputValidation,
            "batch-367 {id} family"
        );
        assert!(
            r.sec_concept
                .contains("Batch 367 / Plan 381 / Research 413"),
            "batch-367 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("97762859"),
            "batch-367 {id} must cite the opal pin"
        );
        assert!(
            r.sec_concept.contains("suggest-only"),
            "batch-367 {id} must carry the suggest-only posture"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-367 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
    // The law needles (keyed after reading the landed text).
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "agent-code-static-boundary-diagnostics-never-gate")
        .unwrap();
    assert!(
        r1.sec_concept
            .contains("never an execution policy or a sandbox")
            && r1.sec_concept.contains("observations, not rejections"),
        "batch-367 R2 must carry the never-gate law verbatim"
    );
    assert!(
        r1.sec_concept
            .contains("the category VOCABULARY, not the walker, is the bound"),
        "batch-367 R2 must carry the honest evasion bound"
    );
    assert!(
        r1.sec_concept.contains("Never raises"),
        "batch-367 R2 must carry the never-raises contract"
    );
    let r3 = all
        .iter()
        .find(|r| r.rule_id == "stale-proposal-merges-against-shown-base")
        .unwrap();
    assert!(
        r3.sec_concept.contains("three-way merge at file level")
            && r3
                .sec_concept
                .contains("does not bring the reverted program back"),
        "batch-367 R3 must carry the merge law verbatim"
    );
    assert!(
        r3.sec_concept
            .contains("degenerates the merge to a wholesale write"),
        "batch-367 R3 must carry the kill-arm regime condition"
    );
    // The R2 adjudications both directions + the R3 kinship cite.
    assert!(
        r1.sec_concept
            .contains("untrusted-content-interpolated-into-prompt")
            && r1
                .sec_concept
                .contains("removed-span-veto-outscopes-recovery-path"),
        "batch-367 R2 must carry both family adjudications"
    );
    assert!(
        r3.sec_concept
            .contains("externally-authored-edits-by-id-not-counted-index"),
        "batch-367 R3 must carry the B339 kinship cite"
    );
}

/// Batch 367 detectors: fire on their own buggy fixture, stay
/// silent on their own fixed fixture (the parse half is covered by
/// `every_fixture_parses`).
#[test]
fn batch367_detectors_fire_on_buggy_stay_silent_on_fixed() {
    use crate::domains::sec::proposers::agent_code_static_boundary;
    use crate::domains::sec::proposers::stale_proposal_shown_base_merge;
    let all = entries();
    let pairs: [CensusPair; 2] = [
        (
            "agent-code-static-boundary-diagnostics-never-gate",
            |s: &str, f: &syn::File| agent_code_static_boundary::detect(s, f).len(),
        ),
        (
            "stale-proposal-merges-against-shown-base",
            |s: &str, f: &syn::File| stale_proposal_shown_base_merge::detect(s, f).len(),
        ),
    ];
    for (id, detect_len) in pairs {
        let rule = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-367 rule '{id}' missing from corpus"));
        let buggy = syn::parse_file(&rule.buggy_code).expect("buggy parses");
        assert!(
            detect_len(&rule.buggy_code, &buggy) > 0,
            "batch-367 {id}: detector must fire on its own buggy fixture"
        );
        let fixed = syn::parse_file(&rule.fixed_code).expect("fixed parses");
        assert!(
            detect_len(&rule.fixed_code, &fixed) == 0,
            "batch-367 {id}: detector must stay silent on its own fixed fixture"
        );
    }
}

/// Batch 353 (the FORGE Lab std memory-safety post distill, Plan 363 /
/// Research 397, CC BY 4.0, no repo pin) — presence, family,
/// provenance discipline. FOUR suggest-only soundness rules: the lead
/// joins `PanicSafety` (doc widened to the exception-safety axis),
/// TWO seed the APPEND-ONLY `TrustedImpl` family, ONE seeds
/// `ProcessState`; never `FIXABLE_SEC`.
#[test]
fn batch353_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        ("unsafe-invariant-panic-exposed", SecFamily::PanicSafety),
        ("user-impl-call-once-keep-result", SecFamily::TrustedImpl),
        (
            "user-impl-derived-property-validate",
            SecFamily::TrustedImpl,
        ),
        (
            "process-global-write-under-shared-lock",
            SecFamily::ProcessState,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-353 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-353 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 353 / Plan 363 / Research 397"),
            "batch-353 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("CC BY 4.0"),
            "batch-353 {id} must cite the post's licence"
        );
        assert!(
            r.sec_concept.contains("#156501")
                || r.sec_concept.contains("#156491")
                || r.sec_concept.contains("#156951")
                || r.sec_concept.contains("CVE-2020-36323")
                || r.sec_concept.contains("#155708"),
            "batch-353 {id} must name its origin issue or CVE"
        );
    }
    // Suggest-only discipline: none of the batch ids may be
    // --fix-eligible (the detector modules ship no collect_edits arm).
    for id in [
        "unsafe-invariant-panic-exposed",
        "user-impl-call-once-keep-result",
        "user-impl-derived-property-validate",
        "process-global-write-under-shared-lock",
    ] {
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&id),
            "batch-353 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
    }
    // The T1 family-placement record: the lead rides PanicSafety's
    // widened doc (no UnwindSafety synonym-shard variant), rules 2+3
    // seed TrustedImpl, rule 4 seeds ProcessState — both variants
    // APPEND-ONLY (the enum's label() arms must carry them too).
    assert_eq!(SecFamily::TrustedImpl.label(), "trusted-impl");
    assert_eq!(SecFamily::ProcessState.label(), "process-state");
    assert_eq!(SecFamily::PanicSafety.label(), "panic-safety");
}

#[test]
fn batch353_rules_parse() {
    for rid in [
        "unsafe-invariant-panic-exposed",
        "user-impl-call-once-keep-result",
        "user-impl-derived-property-validate",
        "process-global-write-under-shared-lock",
    ] {
        let all = entries();
        let rule = all
            .iter()
            .find(|r| r.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-353 rule missing: {rid}"));
        assert!(
            syn::parse_file(&rule.buggy_code).is_ok(),
            "batch-353 {rid}: buggy code must parse"
        );
        assert!(
            syn::parse_file(&rule.fixed_code).is_ok(),
            "batch-353 {rid}: fixed code must parse"
        );
    }
}

/// The Batch-353 proposers self-fire on their own buggy fixtures and
/// stay silent on their own fixed fixtures (the detector gate; the
/// b350/b351 precedent).
#[test]
fn batch353_proposers_self_fire_and_stay_silent() {
    use crate::domains::sec::proposers::call_once_keep_result;
    use crate::domains::sec::proposers::derived_property_validate;
    use crate::domains::sec::proposers::global_write_read_lock;
    use crate::domains::sec::proposers::invariant_panic_exposed;
    let all = entries();
    let pairs: [CensusPair; 4] = [
        ("unsafe-invariant-panic-exposed", |s, f| {
            invariant_panic_exposed::detect(s, f).len()
        }),
        ("user-impl-call-once-keep-result", |s, f| {
            call_once_keep_result::detect(s, f).len()
        }),
        ("user-impl-derived-property-validate", |s, f| {
            derived_property_validate::detect(s, f).len()
        }),
        ("process-global-write-under-shared-lock", |s, f| {
            global_write_read_lock::detect(s, f).len()
        }),
    ];
    for (id, detect_len) in pairs {
        let rule = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-353 rule missing: {id}"));
        let buggy = syn::parse_file(&rule.buggy_code).expect("buggy parses");
        assert!(
            detect_len(&rule.buggy_code, &buggy) > 0,
            "batch-353 {id}: detector must fire on its own buggy fixture"
        );
        let fixed = syn::parse_file(&rule.fixed_code).expect("fixed parses");
        assert!(
            detect_len(&rule.fixed_code, &fixed) == 0,
            "batch-353 {id}: detector must stay silent on its own fixed fixture"
        );
    }
}
/// Batch 370 (the mlx-learn numerics transcription sec half, Plan 383 /
/// Research 415, tabulai/mlx-learn @ 07054ce3, Apache-2.0) — ONE
/// suggest-only `Numerics` rule: the deliberately clamped approximation
/// must EMIT a measurable tail-error term for the clamped mass, and the
/// caller folds the emitted terms under a conservative multiplier into a
/// REPORTED bound — a check, never a claimed proof. Fixture gate ran 4/4
/// standalone (`fixtures/b370_fixtures.rs`); the subnormal-band
/// adversarial arm proved the factor-2 multiplier is load-bearing.
#[test]
fn batch370_clamp_tail_rule_and_detector() {
    use crate::domains::sec::proposers::clamp_tail_error_term;
    let all = entries();
    let rule = all
        .iter()
        .find(|r| r.rule_id == "clamp-emits-tail-error-term")
        .unwrap_or_else(|| panic!("batch-370 rule missing from corpus"));
    assert!(
        rule.sec_concept
            .contains("Factor 2 accounts conservatively")
    );
    assert!(rule.sec_concept.contains("numerical check, not a proof"));
    assert!(rule.sec_concept.contains("1.8048524e-35"));
    // the detector: fires on the unbounded clamp, silent on the fixed
    let buggy = syn::parse_file(&rule.buggy_code).expect("buggy parses");
    assert!(
        !clamp_tail_error_term::detect(&rule.buggy_code, &buggy).is_empty(),
        "batch-370: detector must fire on its own buggy fixture"
    );
    let fixed = syn::parse_file(&rule.fixed_code).expect("fixed parses");
    assert!(
        clamp_tail_error_term::detect(&rule.fixed_code, &fixed).is_empty(),
        "batch-370: detector must stay silent on its own fixed fixture"
    );
}

/// Batch 378 (the humanfia pair's sec half, Plan 393 / Research 427,
/// humanfia/humanize @ 565e1205 + humanfia/qda @ dc39a02b, both
/// Apache-2.0): ONE suggest-only `InputValidation` rule on the
/// fence-construction axis — the spawn-shape predicate answered
/// in-rule, never `FIXABLE_SEC`, no detector at landing.
#[test]
fn batch378_rules_present_families_and_provenance() {
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "agent-child-unsandboxed-account-authority")
        .unwrap_or_else(|| panic!("batch-378 rule missing from corpus"));
    assert_eq!(r.family, SecFamily::InputValidation, "batch-378 family");
    for needle in [
        "Batch 378 / Plan 393 / Research 427",
        "565e1205",
        "dc39a02b",
        "Apache-2.0",
        "Suggest-only",
        "Detector note: none at landing",
    ] {
        assert!(
            r.sec_concept.contains(needle),
            "batch-378 concept needle {needle:?} missing"
        );
    }
    // the spawn-shape predicate: both structural properties named,
    // the demotion criterion answered (no product names)
    for needle in ["OPEN-INPUT", "AUTONOMY GRANT", "CLOSED verb grammar"] {
        assert!(
            r.sec_concept.contains(needle),
            "batch-378 predicate needle {needle:?} missing"
        );
    }
    // the faces folded in-notes
    assert!(
        r.sec_concept.contains("SCRATCH-FAIL-CLOSED")
            && r.sec_concept.contains("REMOTE-STATUS-STANDIN"),
        "batch-378 faces missing"
    );
    // the family adjudications both directions
    for needle in [
        "agent-code-static-boundary-diagnostics-never-gate",
        "egress-control-bypass-flag",
        "credential-material-in-command-argv",
        "shell-string-command-interpolation",
    ] {
        assert!(
            r.sec_concept.contains(needle),
            "batch-378 adjudication {needle:?} missing"
        );
    }
    // the fence laws quoted at the pins
    for needle in [
        "A step that fails is a program that does not run",
        "Refused rather than run without it",
        "a stub allowed to run would exit 0 and read as success",
        "Nothing an agent does is put to you for approval",
        "A grant that cannot be held is refused, not widened",
    ] {
        assert!(
            r.sec_concept.contains(needle),
            "batch-378 fence-law quote {needle:?} missing"
        );
    }
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
        "batch-378 must stay suggest-only (never FIXABLE_SEC)"
    );
    // both halves parse
    assert!(
        syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
        "batch-378 buggy/fixed must both parse"
    );
}

/// Batch 398 (the mlx-serve return-visit delta, Plan 398 / Research
/// 432, ddalcu/mlx-serve @ 96311b26, MIT): ONE suggest-only rule
/// founding the `DiscoveryEgress` family — unauthenticated discovery
/// advertisement feeding an egress destination. Never `FIXABLE_SEC`,
/// no detector at landing (the peer-table dataflow is runtime
/// shape, not parse shape).
#[test]
fn batch398_rules_present_families_and_provenance() {
    let all = entries();
    let r = all
        .iter()
        .find(|r| r.rule_id == "mdns-discovery-fed-egress-unauthenticated")
        .expect("batch-398 mdns rule missing from corpus");
    assert_eq!(r.family, SecFamily::DiscoveryEgress);
    assert!(
        r.sec_concept
            .contains("Batch 398 / Plan 398 / Research 432"),
        "batch-398 must cite its landing lineage"
    );
    assert!(r.sec_concept.contains("96311b26"), "must cite the pin");
    // the verbatim anchors
    for needle in [
        "return .self_ad;",
        "_mlxserve._tcp",
        "The host sees tunneled prompts in plaintext",
        "the first one that ACCEPTS",
    ] {
        assert!(r.sec_concept.contains(needle), "anchor {needle:?} missing");
    }
    // the class law + the honest-disclosure contrast (the plan's T4 law)
    assert!(
        r.sec_concept.contains("TRUST DERIVED FROM ADVERTISEMENT"),
        "class law missing"
    );
    assert!(
        r.sec_concept
            .contains("the rule targets the class, not this repo's UX"),
        "the disclosure contrast missing"
    );
    // the regime names the Rust discovery surfaces (the plan's law)
    for surface in ["mdns-sd", "libmdns", "Docker label", "K8s endpoint watches"] {
        assert!(
            r.sec_concept.contains(surface),
            "regime surface {surface:?} missing"
        );
    }
    // the fix vocabulary
    for fix in [
        "pairing secret (PSK)",
        "first-use consent",
        "peer allowlist",
        "ownership proof",
    ] {
        assert!(
            r.sec_concept.contains(fix),
            "fix vocabulary {fix:?} missing"
        );
    }
    // the family adjudications both directions
    for needle in [
        "browser-reachable-service-host-origin-rebinding-gate",
        "unvalidated-egress-url",
        "conditional-reuseaddr-after-liveness-probe",
    ] {
        assert!(
            r.sec_concept.contains(needle),
            "adjudication {needle:?} missing"
        );
    }
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
        "batch-398 must stay suggest-only (never FIXABLE_SEC)"
    );
    // both halves parse
    assert!(
        syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
        "batch-398 buggy/fixed must both parse"
    );
}

// ── top-level #[test] fns absorbed from the former corpus-module
// level (the historical append bug — they sat AFTER the tests mod's
// closing brace; moved inside by the 2026-12-11 split, verbatim)

/// Batch 402 — the deny-list-completeness rule (Plan 402 / Research 437,
/// mlxfast-bonsai2-27b-engine @ 0c7c3923, the arena reorg's
/// confinement-profile lane): present, parsed, decision content pinned.
/// The fixture preflight is the standalone file
/// `fixtures/b402_sec_fixtures.rs` (4/4 executed at debug AND -O before
/// entry — the record lives in the batch row).
#[test]
fn batch402_deny_list_rule_present_and_pinned() {
    let rules = entries();
    let r = rules
        .iter()
        .find(|r| r.rule_id == "deny-list-completeness-gated-emitted-last")
        .expect("batch-402 deny-list rule present");
    assert_eq!(r.family, SecFamily::InputValidation);
    // the verbatim anchors
    for needle in [
        "last, so that they win over every allow",
        "come from the environment, not from arguments",
        "the deny list would otherwise be incomplete",
        "deepest existing ancestor",
    ] {
        assert!(r.sec_concept.contains(needle), "anchor {needle:?} missing");
    }
    // the three assembly laws
    for needle in [
        "PROTECTIVE DENIES EMITTED LAST",
        "ONE AUTHORITATIVE CHANNEL",
        "REFUSES INCOMPLETE",
    ] {
        assert!(
            r.sec_concept.contains(needle),
            "assembly law {needle:?} missing"
        );
    }
    // the family adjudications both directions
    for needle in [
        "egress-control-bypass-flag",
        "agent-child-unsandboxed-account-authority",
        "external-helper-config-pinned-invocation",
    ] {
        assert!(
            r.sec_concept.contains(needle),
            "adjudication {needle:?} missing"
        );
    }
    // the anti-regime (first-match-wins engines flip the emit order)
    assert!(
        r.sec_concept.contains("FIRST-MATCH-WINS"),
        "the ordering-semantics anti-regime missing"
    );
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
        "batch-402 must stay suggest-only (never FIXABLE_SEC)"
    );
    // both halves parse
    assert!(
        syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
        "batch-402 buggy/fixed must both parse"
    );
}
/// Batch 423 — the security-tools sweep's tranche-B contestables (Plan 417 /
/// Research 451): present, parsed, decision content pinned.
#[test]
#[allow(clippy::too_many_lines)] // exhaustive family+provenance gate (pre-B426 landing residue fix at the B426 landing)
fn batch423_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "wholesale-env-harvest-to-egress",
            SecFamily::InputValidation,
        ),
        (
            "predictable-temp-dir-security-operation",
            SecFamily::InputValidation,
        ),
        (
            "ambiguous-outcome-staging-retention",
            SecFamily::InputValidation,
        ),
        (
            "auth-header-not-marked-sensitive",
            SecFamily::InputValidation,
        ),
        ("package-source-redirection", SecFamily::InputValidation),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-423 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-423 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 423 / Plan 417 tranche B / Research 451"),
            "batch-423 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("standalone-compiled AND executed"),
            "batch-423 {id} must carry the fixture-preflight provenance"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-423 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-423 must stay suggest-only (never FIXABLE_SEC)"
        );
        // both halves parse
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-423 {id} buggy/fixed must both parse"
        );
    }
    // the harvest rule's carve law + the walk-all-vs-fetch-one adjudication
    let b3 = all
        .iter()
        .find(|r| r.rule_id == "wholesale-env-harvest-to-egress")
        .unwrap();
    for needle in [
        "child process's `env=` is reported LOW",
        "credential-material-in-command-argv",
        "unvalidated-egress-url",
    ] {
        assert!(
            b3.sec_concept.contains(needle),
            "B3 needle {needle:?} missing"
        );
    }
    // the temp-dir rule's PAIR law + the third-source corroboration
    let b5 = all
        .iter()
        .find(|r| r.rule_id == "predictable-temp-dir-security-operation")
        .unwrap();
    for needle in [
        "must use a secure method to create a uniquely named file",
        "either half alone loses",
        "shared_temp_path_gate",
    ] {
        assert!(
            b5.sec_concept.contains(needle),
            "B5 needle {needle:?} missing"
        );
    }
    // the staging rule's three clauses + the exec-sink cousin
    let b8 = all
        .iter()
        .find(|r| r.rule_id == "ambiguous-outcome-staging-retention")
        .unwrap();
    for needle in [
        "A staged upload is deleted after a definitive rejection",
        "REMOTE-STATUS-STANDIN",
        "probe-unknown-tri-state",
    ] {
        assert!(
            b8.sec_concept.contains(needle),
            "B8 needle {needle:?} missing"
        );
    }
    // the header rule's ordering law + the adjudications
    let b6 = all
        .iter()
        .find(|r| r.rule_id == "auth-header-not-marked-sensitive")
        .unwrap();
    for needle in [
        "must precede the insert",
        "credential-material-in-command-argv",
        "secret-key-without-zeroize",
    ] {
        assert!(
            b6.sec_concept.contains(needle),
            "B6 needle {needle:?} missing"
        );
    }
    // the source rule's anti-regime (the vendored PAIR) + the trust model
    let b4 = all
        .iter()
        .find(|r| r.rule_id == "package-source-redirection")
        .unwrap();
    for needle in [
        "unresolved` rather than ignored",
        "the carve is the PAIR",
        "untrusted-download-verify-then-atomic-install",
    ] {
        assert!(
            b4.sec_concept.contains(needle),
            "B4 needle {needle:?} missing"
        );
    }
}
/// Batch 424 — the on-chain ledger state-machine sec family (Plan 418 /
/// Research 452, lean-svm + percolator): present, parsed, decision content
/// pinned.
#[test]
#[allow(clippy::too_many_lines)] // exhaustive family+provenance gate (pre-B426 landing residue fix at the B426 landing)
fn batch424_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "division-rounds-against-the-account",
            SecFamily::InputValidation,
        ),
        (
            "account-revival-tombstone-close-discipline",
            SecFamily::InputValidation,
        ),
        (
            "share-pool-first-depositor-boundary-states",
            SecFamily::InputValidation,
        ),
        (
            "account-pair-aliasing-distinct-key",
            SecFamily::InputValidation,
        ),
        ("cpi-callee-id-unpinned", SecFamily::InputValidation),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-424 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-424 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 424 / Plan 418 / Research 452"),
            "batch-424 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("standalone-compiled AND executed"),
            "batch-424 {id} must carry the fixture-preflight provenance"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-424 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-424 must stay suggest-only (never FIXABLE_SEC)"
        );
        // both halves parse
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-424 {id} buggy/fixed must both parse"
        );
    }
    // R1's direction law + both-directions adjudication
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "division-rounds-against-the-account")
        .unwrap();
    for needle in [
        "All divisions round against the account unless explicitly stated",
        "unchecked-wire-arithmetic",
        "packed-field-silent-overflow-wrong-key",
    ] {
        assert!(
            r1.sec_concept.contains(needle),
            "R1 needle {needle:?} missing"
        );
    }
    // R2's tombstone law + the revival class
    let r2 = all
        .iter()
        .find(|r| r.rule_id == "account-revival-tombstone-close-discipline")
        .unwrap();
    for needle in [
        "distinct from `0` and every live magic",
        "execution-artifact-trust-ladder-before-deserialize",
    ] {
        assert!(
            r2.sec_concept.contains(needle),
            "R2 needle {needle:?} missing"
        );
    }
    // R3's four boundary states
    let r3 = all
        .iter()
        .find(|r| r.rule_id == "share-pool-first-depositor-boundary-states")
        .unwrap();
    for needle in [
        "Drained-pool share revival",
        "Donation inflation",
        "Receipt-to-total desync",
        "Trapped rent",
    ] {
        assert!(
            r3.sec_concept.contains(needle),
            "R3 needle {needle:?} missing"
        );
    }
    // R4's two aliasing modes + the packed-field adjudication
    let r4 = all
        .iter()
        .find(|r| r.rule_id == "account-pair-aliasing-distinct-key")
        .unwrap();
    for needle in [
        "permanently orphaning tokens and breaking exact stock conservation",
        "packed-field-silent-overflow-wrong-key",
    ] {
        assert!(
            r4.sec_concept.contains(needle),
            "R4 needle {needle:?} missing"
        );
    }
    // R5's noop.so law + the home anti-regime + the B389 adjudication
    let r5 = all
        .iter()
        .find(|r| r.rule_id == "cpi-callee-id-unpinned")
        .unwrap();
    for needle in [
        "noop.so",
        "compiled-match dispatch",
        "external-helper-config-pinned-invocation",
    ] {
        assert!(
            r5.sec_concept.contains(needle),
            "R5 needle {needle:?} missing"
        );
    }
}
/// Batch 436 — the llm.asm 05-ebpf-jev eBPF-LSM egress gate (Plan 429 /
/// Research 461): present, parsed, suggest-only, decision content pinned —
/// the source quotes at the pin AND the two bench-174 findings each rule
/// carries in-rule.
#[test]
#[allow(clippy::too_many_lines)] // exhaustive family+provenance gate (the batch-424 shape)
fn batch436_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "calibrated-egress-gate-confidence-gated-deny",
            SecFamily::InputValidation,
        ),
        (
            "process-recurrent-taint-carry-across-spawn",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-436 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-436 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 436 / Plan 429 / Research 461"),
            "batch-436 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept.contains("standalone-compiled AND executed"),
            "batch-436 {id} must carry the fixture-preflight provenance"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-436 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-436 must stay suggest-only (never FIXABLE_SEC)"
        );
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-436 {id} buggy/fixed must both parse"
        );
    }
    // R1 — the decision at the pin, the typed third state, the collapse law,
    // the value caveat, and the adjudications (each named kin in-rule)
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "calibrated-egress-gate-confidence-gated-deny")
        .unwrap();
    for needle in [
        "s->scores[0]>=weights->thresh_deny && s->scores[3]<=weights->max_uncertainty",
        "ABSTAIN_DENY",
        "floor: bool",
        "LABEL-COLLAPSE LAW",
        "[0, 0, 255, 0]",
        "500.0 false denies / 1,000",
        "MODEL-ONLY",
        "probe-unknown-tri-state",
        "llm-gate-closed-schema-decision-in-code",
        "removed-span-veto-outscopes-recovery-path",
        "unvalidated-egress-url",
        "reactive-memory-gate-needs-hard-backstop",
        "677cd6c8",
    ] {
        assert!(
            r1.sec_concept.contains(needle),
            "R1 needle {needle:?} missing"
        );
    }
    // the fixed half carries the typed third variant and the separate floor bit
    assert!(
        r1.fixed_code.contains("AbstainDeny"),
        "R1 fixed: typed third state"
    );
    assert!(
        r1.fixed_code.contains("pub floor: bool"),
        "R1 fixed: floor travels apart"
    );
    assert!(
        !r1.buggy_code.contains("AbstainDeny"),
        "R1 buggy: no third state"
    );
    // R2 — the carry at the pin, the ablation, the cold-start law, the mirror
    // arm, and the adjudications
    let r2 = all
        .iter()
        .find(|r| r.rule_id == "process-recurrent-taint-carry-across-spawn")
        .unwrap();
    for needle in [
        "*next = *parent;",
        "inherited_taint = parent->protected_open_count ? 127 : 0",
        "75.0% (+25 pp)",
        "STATELESS DETECTOR",
        "COLD START",
        "exf 244 >= 192",
        "cgroup_taint_mode && dst && !st->protected_open_count",
        "read-output-trust-inherits-argument-taint",
        "agent-child-unsandboxed-account-authority",
        "untrusted-keyed-state-unbounded",
        "677cd6c8",
    ] {
        assert!(
            r2.sec_concept.contains(needle),
            "R2 needle {needle:?} missing"
        );
    }
    assert!(
        r2.fixed_code.contains("LearnedDeny"),
        "R2 fixed: the cold-start verdict is its own variant"
    );
    assert!(
        r2.fixed_code.contains("pub mirrored: bool"),
        "R2 fixed: the mirror arm is flagged on the event"
    );
    assert!(
        !r2.buggy_code.contains("mirrored"),
        "R2 buggy: the stateless shape carries no mirror"
    );
}
/// Batch 454 (the leviathan transcription, Plan 306 / Research 343,
/// elstongun/leviathan @ f1070fe5, Apache-2.0, tag v0.2.0; the
/// two-pin diff to tip 21563697 v0.3.0 touched none of the rule's
/// anchors — quotes byte-verified at BOTH pins 2026-12-04) —
/// presence, family, provenance discipline. Suggest-only, never
/// `FIXABLE_SEC`.
#[test]
fn batch454_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [("fts-query-dsl-term-requote", SecFamily::InputValidation)];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-454 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-454 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 454 / Plan 306 / Research 343"),
            "batch-454 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept
                .contains("f1070fe525527eec8ed52bfaf014b9e927224889"),
            "batch-454 {id} must cite the leviathan pin"
        );
        assert!(
            r.sec_concept.contains("21563697 v0.3.0"),
            "batch-454 {id} must carry the two-pin diff note"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-454 {id} must be suggest-only"
        );
        // the adjudication needles: the two interpolation rules it
        // composes against, + the measured number + the known-good
        for needle in [
            "shell-string-command-interpolation",
            "sql-query-value-interpolation-unbound",
            "908 ms",
            "fts_match_expr",
            "24911ab4e",
        ] {
            assert!(
                r.sec_concept.contains(needle),
                "batch-454 {id} adjudication/measurement needle {needle:?} missing"
            );
        }
    }
    // Suggest-only discipline: the batch id may not be --fix-eligible.
    assert!(
        !crate::domains::sec::proposers::FIXABLE_SEC.contains(&"fts-query-dsl-term-requote"),
        "batch-454 fts-query-dsl-term-requote must stay suggest-only \
             (never FIXABLE_SEC)"
    );
}
/// Batch 474 tranche 1 R2 (the perence distill, Plan 452 / Research
/// 486, PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761,
/// MIT) — presence, family, provenance discipline. Suggest-only,
/// never `FIXABLE_SEC`.
#[test]
fn batch474_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [(
        "deletion-fence-cache-commit-gate",
        SecFamily::InputValidation,
    )];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-474 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-474 {id} family");
        assert!(
            r.sec_concept
                .contains("Batch 474 / Plan 452 / Research 486"),
            "batch-474 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept
                .contains("72e5739f161b5900a9305ee667d2bcfee42be761"),
            "batch-474 {id} must cite the perence pin"
        );
        assert!(
            r.sec_concept.contains("HEAD == pin VERIFIED"),
            "batch-474 {id} must carry the T0 verification note"
        );
        assert!(
            r.sec_concept.contains("Suggest-only"),
            "batch-474 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-474 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
        // both halves parse
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-474 {id} buggy/fixed must both parse"
        );
    }
    // the fence law's needles: the three sites + the one-critical-
    // section law + the floor verbatim + the read fence verbatim +
    // the B462 both-directions adjudication
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "deletion-fence-cache-commit-gate")
        .unwrap();
    for needle in [
        "TICKET-AT-ADMIT",
        "STAMP-AT-DELETE",
        "CHECK-AT-COMMIT",
        "under its own lock just before it commits",
        "a lost save, never a resurrected run",
        "newly admitted requests of the run are refused cache access",
        "ONE critical section",
        "generation-token-invalidates-stale-async-results",
    ] {
        assert!(
            r1.sec_concept.contains(needle),
            "batch-474 needle {needle:?} missing"
        );
    }
}

/// Batch 488 (the cratesio-mcp distill, Plan 467 / Research 500,
/// joshrotenberg/cratesio-mcp @ `025b7bdf`, dual MIT OR Apache-2.0) —
/// presence, families, provenance, the executable B342 partition, and
/// the face owners.
#[test]
#[allow(clippy::too_many_lines)]
fn batch488_rules_present_families_and_provenance() {
    let all = entries();
    let ids = [
        (
            "upstream-path-value-validate-encode-before-request",
            SecFamily::InputValidation,
        ),
        (
            "middleware-shared-state-constructed-once",
            SecFamily::InputValidation,
        ),
    ];
    for (id, family) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-488 rule '{id}' missing from corpus"));
        assert_eq!(r.family, family, "batch-488 {id} family");
        assert!(
            r.sec_concept.contains("Batch 488"),
            "batch-488 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept
                .contains("025b7bdf58398845b09ad6774fedf2bccc63f9bb"),
            "batch-488 {id} must cite the cratesio-mcp pin"
        );
        assert!(
            r.sec_concept.contains("tip == pin VERIFIED"),
            "batch-488 {id} must carry the T0 verification note"
        );
        assert!(
            r.sec_concept.contains("Suggest-only") || r.sec_concept.contains("Suggest-only:"),
            "batch-488 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-488 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-488 {id} buggy/fixed must both parse"
        );
    }
    // THE EXECUTABLE PARTITION: R1's buggy shape fires `upstream_path`
    // and is silent in `egress_url` — no double-fire, no gap.
    let r1 = all
        .iter()
        .find(|r| r.rule_id == "upstream-path-value-validate-encode-before-request")
        .unwrap();
    let file = syn::parse_file(&r1.buggy_code).expect("buggy parses");
    let upstream = crate::domains::sec::proposers::upstream_path::detect(&r1.buggy_code, &file);
    assert_eq!(
        upstream.len(),
        1,
        "R1's buggy fixture must fire upstream_path: {upstream:?}"
    );
    assert!(
        crate::domains::sec::proposers::egress_url::detect(&r1.buggy_code, &file).is_empty(),
        "R1's buggy fixture must NOT fire egress_url (the fixed-host partition)"
    );
    // and the fixed shape is silent in both.
    let fixed_file = syn::parse_file(&r1.fixed_code).expect("fixed parses");
    assert!(
        crate::domains::sec::proposers::upstream_path::detect(&r1.fixed_code, &fixed_file)
            .is_empty(),
        "R1's fixed fixture must be silent (the grammar guard)"
    );
    // R2's buggy shape fires `middleware_state`.
    let r2 = all
        .iter()
        .find(|r| r.rule_id == "middleware-shared-state-constructed-once")
        .unwrap();
    let r2_file = syn::parse_file(&r2.buggy_code).expect("buggy parses");
    let mw = crate::domains::sec::proposers::middleware_state::detect(&r2.buggy_code, &r2_file);
    assert_eq!(
        mw.len(),
        1,
        "R2's buggy fixture must fire middleware_state: {mw:?}"
    );
    let r2_fixed = syn::parse_file(&r2.fixed_code).expect("fixed parses");
    assert!(
        crate::domains::sec::proposers::middleware_state::detect(&r2.fixed_code, &r2_fixed)
            .is_empty(),
        "R2's fixed fixture must be silent (boot construction is the fix shape)"
    );
    // the partition needles: the B342 adjudication verbatim + the probe
    // provenance + the middleware pairing law
    for needle in [
        "unvalidated-egress-url",
        "position-blind token check",
        "no overlap and no gap",
        "validate_crate_name",
        "per-slot",
    ] {
        assert!(
            r1.sec_concept.contains(needle),
            "batch-488 R1 needle {needle:?} missing"
        );
    }
    for needle in [
        "every request met a full allowance and neither limit ever applied",
        "build_with_handle",
        "gateway-type-forces-security-check",
        "present, compiling, and INERT",
    ] {
        assert!(
            r2.sec_concept.contains(needle),
            "batch-488 R2 needle {needle:?} missing"
        );
    }
    // the face owners carry their faces (count-neutral)
    let ip = all
        .iter()
        .find(|r| r.rule_id == "client-ip-from-untrusted-forwarded-header")
        .unwrap();
    assert!(
        ip.sec_concept.contains("BUCKETING-REFINEMENTS FACE"),
        "the client-ip face must be present"
    );
    let keyed = all
        .iter()
        .find(|r| r.rule_id == "untrusted-keyed-state-unbounded")
        .unwrap();
    assert!(
        keyed.sec_concept.contains("CARDINALITY FACES")
            && keyed.sec_concept.contains("keep the set of cacheable keys"),
        "the keyed-state faces must be present"
    );
    let b342 = all
        .iter()
        .find(|r| r.rule_id == "unvalidated-egress-url")
        .unwrap();
    assert!(
        b342.sec_concept
            .contains("AUTHORITY-POSITION PARTITION FACE"),
        "the B342 partition disclosure must be present"
    );
}

/// Batch 489 (the forge v0.2.0 corpus batch, Plan 468 / Research 501,
/// 0xtlt/forge @ `dd88c427`, dual MIT OR Apache-2.0) — presence, families,
/// provenance, the fold-gate adjudication, the compose cites, and the three
/// count-neutral face owners.
#[test]
fn batch489_rules_present_families_and_provenance() {
    let all = entries();
    let ids: [(&str, &[&str]); 2] = [
        (
            "shared-scheduler-state-files-private-heal-existing",
            &[
                "readable == lockable",
                "FOLD-TO-FACE GATE",
                "NOT FIRED",
                "load-path-per-component-trust-walk",
                "sqlite-store-path-nofollow-parent-resolve",
                "exclusive-mkdir-temp-resource-reservation",
                "secret-file-create-without-0600",
                "unix-socket-owner-only-three-layer",
                "f489_r3a-r3c",
            ],
        ),
        (
            "userns-gid0-identity-map-trust",
            &[
                "0 0 4294967295",
                "0 1000 1",
                "0 0 1",
                "1001 0 1",
                "Read first",
                "load-path-per-component-trust-walk",
                "f489_r4a-r4e",
            ],
        ),
    ];
    for (id, needles) in ids {
        let r = all
            .iter()
            .find(|r| r.rule_id == id)
            .unwrap_or_else(|| panic!("batch-489 rule '{id}' missing from corpus"));
        assert_eq!(
            r.family,
            SecFamily::InputValidation,
            "batch-489 {id} family"
        );
        assert!(
            r.sec_concept
                .contains("Batch 489 / Plan 468 / Research 501"),
            "batch-489 {id} must cite its landing lineage"
        );
        assert!(
            r.sec_concept
                .contains("dd88c427c389355f21372f0a737e8c94f149fd22"),
            "batch-489 {id} must cite the forge pin"
        );
        assert!(
            r.sec_concept.contains("tip == pin VERIFIED"),
            "batch-489 {id} must carry the T0 verification note"
        );
        assert!(
            r.sec_concept.contains("Suggest-only:"),
            "batch-489 {id} must be suggest-only"
        );
        assert!(
            !crate::domains::sec::proposers::FIXABLE_SEC.contains(&r.rule_id.as_str()),
            "batch-489 {id} must stay suggest-only (never FIXABLE_SEC)"
        );
        for needle in needles {
            assert!(
                r.sec_concept.contains(needle),
                "batch-489 {id} missing needle: {needle}"
            );
        }
        assert!(
            syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
            "batch-489 {id} buggy/fixed must both parse"
        );
    }
    // The three count-neutral faces ride their owners.
    for (owner, needle) in [
        (
            "probe-unknown-tri-state",
            "POSITIVE-INSTANCE FACE (Batch 489",
        ),
        (
            "cache-hit-verifies-payload-quarantine-never-read",
            "SECOND-INSTANCE FACE (Batch 489",
        ),
        (
            "load-path-per-component-trust-walk",
            "SECOND-INSTANCE FACE (Batch 489",
        ),
    ] {
        let r = all
            .iter()
            .find(|r| r.rule_id == owner)
            .unwrap_or_else(|| panic!("face owner '{owner}' missing"));
        assert!(
            r.sec_concept.contains(needle),
            "the batch-489 face on {owner} must be present"
        );
    }
}
