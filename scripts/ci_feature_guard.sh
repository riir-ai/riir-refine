#!/usr/bin/env bash
# riir-refine feature isolation guard.
#
# Runs five cargo layers to catch feature-combo regressions:
#   1. --no-default-features  → zero-dep baseline (only katgpt-core cross-repo)
#   2. default features       → the production path
#   3. --each-feature         → every single-feature combo, ~30 of them as of
#                               2026-09-02 (--keep-going, so
#                               one run enumerates every failure — the
#                               riir-chain Issue 034 lesson)
#   4. --all-features         → every feature at once (catches combo-only bugs
#                               like the new_spectral/merkle_root regression
#                               documented in riir-neuron-db AGENTS.md)
#   5a. clippy               → lint under both feature extremes
#   5b. lib tests            → default features (all-features is 5c's job)
#   5b2. retrieval gate      → the regression gates compiled OUT of 5b (the
#                              whole `draft` tree is latent_retrieval-only);
#                              named run at the posture its floors pin
#                              (Issue 170)
#   5c. integration + bins   → EVERY tests/*.rs and bin, all-features, no
#                              allowlist (an allowlist rots silently)
#   5d. zero-test detector   → a cfg-gated test file that compiles empty
#                              is a pass that proves nothing
#   6. deploy-token guard    → the local dev-lane credential law (runbook
#                              ../riir-deployer/.docs/02_runbooks/deploy_tokens.md):
#                              only CLOUDFLARE_DEPLOY_API_TOKEN in local env
#                              files; prod-name tracked refs carry the local
#                              name or a comment (skips loud without the
#                              deployer checkout — a deferral, never a pass)
#   7. corpus-pins manifest  → the committed count manifest matches the
#                              compiled corpus + the live prose rows
#                              (plan 329 P1, issue 197; --write is the
#                              count-pin landing pass, never run-to-pass)
#   8. fmt gate              → rustfmt-clean per scripts/fmt_gate.py (issue
#                              223 T4): map-driven exclusions + tripwires
#                              (scripts/fmt_exclusions.txt), batched
#                              per-chunk rustfmt at the toml's edition+style,
#                              drain list fmt_pending_expected.txt (empty,
#                              only shrinks). Zero cargo; missing rustfmt =
#                              loud NO VERDICT, never a silent skip.
#   9. bin-target combos     → clippy --bins at the pinned PAIR/trio matrix
#                              (scripts/bin_target_combo_gate.sh, issue
#                              231): the cfg-union blind spot Layers 3–5
#                              share — a union consumer (any(A,B)) whose
#                              producer stayed on one arm breaks only at a
#                              posture with the widened side ON and the
#                              producer's arm OFF; --all-features masks it
#                              through the extra arm, singles compile the
#                              consumer out. The fix(230) break
#                              (points+score_bench in bin/heal.rs) sat six
#                              days across green gates; the gate's first
#                              run caught its second instance live (the
#                              adoption decls, 2026-11-12). Refuses a
#                              required-features-hidden no-op combo (the
#                              green-zero defence).
#
# `--layers <ids>` narrows the run to those layers (plan 663 / issue 264) —
# scripts/guard_parallel.sh drives lanes of selected layers concurrently; a
# narrowed run ends SELECTED PASS COMPLETE, never a whole-gate verdict.
#
# No Lean proof gate (this repo has no `.proofs/`).
# No wasm32 gate (the `wasm_pruner` feature is deferred on rubrc maturity).
#
# Requires cargo-hack for layer 3: `cargo install cargo-hack --locked`.
set -euo pipefail

# ── layer selection + per-layer timing (plan 663 / issue 264 — the
# parallel-driver port of mmorpg-remake's sprint!023_guard_serial shape) ────
# SELECTED_LAYERS empty = every layer runs (the whole-gate serial run — the
# pre-port posture, byte-identical). `--layers <ids>` narrows the run to those
# ids (comma list); scripts/guard_parallel.sh drives lanes of selected ids
# concurrently and reads back this file's VALID_LAYERS line, the `if
# want_layer` wrappers, the ⏱ lines, SELECTED PASS COMPLETE and GUARD REDS.
# The fail-fast law is UNCHANGED: a red aborts the run; the EXIT trap names
# the layer that aborted (a lane log names its red without keep-going —
# keep-going is plan 663's filed follow-up).
#
# GROUPING LAW (the driver's lane pairing rests on this): Layer 5d parses
# Layer 5c's RUNLOG tee — the two always share a lane; splitting them reds
# 5d's instrument check against an empty log.
VALID_LAYERS="1 2 3 4 5a 5b 5b2 5c 5d 5t 6 7 8 9"
SELECTED_LAYERS=""
CUR_LAYER=""
GUARD_COMPLETED=0
GUARD_REFUSED=0
RUNLOG=""
GATELOG=""
refuse_usage() {
    GUARD_REFUSED=1
    echo "$1" >&2
    exit 2
}
while [ $# -gt 0 ]; do
    case "$1" in
        --layers)
            [ $# -ge 2 ] || refuse_usage "✗ --layers needs an id list (valid: $VALID_LAYERS)"
            SELECTED_LAYERS="$2"
            shift ;;
        --layers=*) SELECTED_LAYERS="${1#--layers=}" ;;
        *) refuse_usage "✗ unknown argument: $1 (supported: --layers <ids>)" ;;
    esac
    shift
done
selected() {
    # pure predicate (if-condition context: set -e safe)
    if [ -z "$SELECTED_LAYERS" ]; then return 0; fi
    local id
    for id in $(printf '%s' "$SELECTED_LAYERS" | tr ',' ' '); do
        [ "$id" = "$1" ] && return 0
    done
    return 1
}
want_layer() {
    # the block gate: also marks $1 as the RUNNING layer, so the EXIT trap
    # can name it when the run aborts inside it
    selected "$1" || return 1
    CUR_LAYER="$1"
    return 0
}
validate_selection() {
    [ -z "$SELECTED_LAYERS" ] && return 0
    local id
    for id in $(printf '%s' "$SELECTED_LAYERS" | tr ',' ' '); do
        case " $VALID_LAYERS " in
            *" $id "*) ;;
            *) refuse_usage "✗ --layers: unknown layer id '$id' (valid: $VALID_LAYERS)" ;;
        esac
    done
}
validate_selection
LAYER_T0=0
# ── the unified completion sentinel (katgpt-rs Issues 734/735) ───────────
# macOS /bin/bash 3.2 enters the EXIT trap with $? ALREADY 0 on an unbound
# expansion (`set -u`) or an `eval` syntax error, so a cleanup trap whose
# last command succeeds makes the abort exit 0 — the layers past the error
# ran NOTHING while the caller reads a PASS. `trap 'rc=$?; cleanup; exit
# $rc'` does not help: the rc it saves is itself 0. Only "did the script
# reach its own verdict lines?" catches it. Deliberate refusals
# (GUARD_REFUSED) pass through untouched; an abort never reads as a pass,
# and the GUARD REDS line names the layer even without keep-going (the
# driver's per-lane red readback). This trap replaces the 5c-local Issue-734
# sentinel, which armed only from Layer 5c down — one trap, whole-run, and
# it carries the RUNLOG/GATELOG cleanup the old one did.
guard_exit_trap() {
    gt_st=$?
    rm -f "${RUNLOG:-}" "${GATELOG:-}" 2>/dev/null || true
    if [ "$GUARD_REFUSED" = "1" ]; then
        exit "$gt_st"
    fi
    if [ "$GUARD_COMPLETED" != "1" ]; then
        if [ "$gt_st" = "0" ]; then
            echo "✗ guard aborted while reporting success — it did not reach its" >&2
            echo "  own verdict lines, so the layers past the error above ran NOTHING." >&2
            echo "  A premature death must never read as a pass; forcing exit 1." >&2
            gt_st=1
        fi
        echo "GUARD REDS: ${CUR_LAYER:-<before the first layer>} (ABORTED — fail-fast: layers after it in block order did not run)"
    fi
    exit "$gt_st"
}
trap guard_exit_trap EXIT

echo
if want_layer "1"; then
LAYER_T0=$SECONDS
echo "=== Layer 1: zero-dep baseline (--no-default-features) ==="
cargo check --no-default-features
echo "✓ --no-default-features passes"
echo "⏱ layer 1: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 1"
fi

echo
if want_layer "2"; then
LAYER_T0=$SECONDS
echo "=== Layer 2: default features (the production path) ==="
cargo check
echo "✓ default features compile"
echo "⏱ layer 2: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 2"
fi

echo
if want_layer "3"; then
LAYER_T0=$SECONDS
echo "=== Layer 3: per-feature check (--each-feature) ==="
if command -v cargo-hack &>/dev/null; then
    # `--keep-going`: without it the run aborts on the first broken feature, so
    # it reports *a* failure rather than *the* failures (riir-chain Issue 034).
    cargo hack check --each-feature --keep-going
    echo "✓ all single-feature combos pass"
else
    echo "⚠ cargo-hack not installed, skipping per-feature check"
    echo "  install with: cargo install cargo-hack --locked"
fi
echo "⏱ layer 3: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 3"
fi

echo
if want_layer "4"; then
LAYER_T0=$SECONDS
echo "=== Layer 4: all-features combination check ==="
# Catches combo-only bugs — the class where no single feature turns on both
# sides of a regression simultaneously (the merkle_root/can_freeze lesson,
# riir-neuron-db AGENTS.md). The feature set is ~30 (2026-09-02) and mostly
# independent, but `self_evolve` + `ruliology_search` both touch the
# drafter/pruner surface.
cargo check --all-features
echo "✓ --all-features compiles"
echo "⏱ layer 4: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 4"
fi

echo
if want_layer "5a"; then
LAYER_T0=$SECONDS
echo "=== Layer 5a: clippy (no-default-features + all-features) ==="
cargo clippy --all-targets --no-default-features -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
echo "✓ clippy clean (both feature extremes)"
echo "⏱ layer 5a: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 5a"
fi

echo
if want_layer "5b"; then
LAYER_T0=$SECONDS
echo "=== Layer 5b: lib tests (default features) ==="
# All-features lib tests are NOT run here: Layer 5c's `--tests` selects every
# target with `test = true`, which includes the lib unittest binary, so
# `cargo test --lib --all-features` here would run the identical binary twice.
# Measured 2026-08-28: that binary is 1505 tests / **894.78 s** — by far the
# guard's dominant cost, and it was being paid twice. Layer 5c runs lib
# unittests FIRST (cargo's target order), so the fail-fast property this layer
# provided is preserved. Default features are still exercised here because
# Layer 5c is all-features only.
cargo test --lib
echo "✓ lib tests pass (default features)"
echo "⏱ layer 5b: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 5b"
fi

echo
if want_layer "5b2"; then
LAYER_T0=$SECONDS
echo "=== Layer 5b2: retrieval regression gate (the latent_retrieval posture) ==="
# Issue 170: the whole `draft` tree — the retrieval-precision regression gate
# included — compiles ONLY under `latent_retrieval`, so Layer 5b (default
# features) never sees it. The corpus batches that move its floors land
# through lanes that run clippy gates, so the router-annotation floor sat RED
# (85/141 vs the 102/141 pin) across Batches 248–271 with every standing lane
# green. Corpus growth is exactly what this gate exists to catch, so it runs
# HERE, named, at the posture its floors are pinned at (default features +
# latent_retrieval: clippy_lints + rust_perf + docker + dist).
#
# The PASS line is asserted by name: a name filter that matches nothing
# prints `test result: ok` with 0 tests — the green-zero trap. The grep
# below refuses that shape (Layer 5d's law, one layer up).
GATELOG="$(mktemp "${TMPDIR:-/tmp}/ci_feature_guard_5b2.XXXXXX")"
set +e
cargo test --lib --features latent_retrieval retrieval_ 2>&1 | tee "$GATELOG"
_5B2_RC=${PIPESTATUS[0]}
set -e
if [ "$_5B2_RC" != 0 ]; then
    echo "✗ Layer 5b2: the retrieval gate suite FAILED (rc=$_5B2_RC) — see the panic above."
    echo "  Corpus batches shift the router vocab + centroids; the Issue-020"
    echo "  contract is re-measure + re-pin with the delta recorded, never silently."
    exit "$_5B2_RC"
fi
if ! grep -q "draft::retrieval_eval::tests::retrieval_precision_regression_gate ... ok" "$GATELOG"; then
    echo "✗ Layer 5b2: the named gate never RAN — its filter matched nothing or"
    echo "  the test compiled out (the green-zero shape: 'ok' with 0 tests)."
    echo "  Check the latent_retrieval posture and the test's name."
    exit 1
fi
grep -q "^test draft::retrieval_eval::tests::eval_report_is_deterministic ... ok" "$GATELOG" \
    || { echo "✗ Layer 5b2: eval_report_is_deterministic did not run — the filter drifted"; exit 1; }
rm -f "$GATELOG"
echo "✓ retrieval regression gate ran + passed at the latent_retrieval posture"
echo "⏱ layer 5b2: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 5b2"
fi

echo
if want_layer "5c"; then
LAYER_T0=$SECONDS
echo "=== Layer 5c: every integration test + bin (all features minus the exclusive net pins, no allowlist) ==="
# This layer used to name each test binary explicitly. That allowlist was an
# omission-SILENT design, and it had already rotted: 39 of 51 test binaries
# sat outside it, including `kat_redact_t32_external` (the Proposal 005 T3.2
# leak-posture suite) and `sec_boundary_gate` (Proposal 004's
# do-not-reimplement non-negotiable). Both fell out with no signal at all —
# adding a test file simply never joined CI, and nothing said so.
#
# The allowlist was also buying nothing. There is no `[[test]]` block in
# Cargo.toml: every test target is auto-discovered and self-gates via an
# inner `#![cfg(feature = "...")]`, and Layer 5a already type-checks all of
# them via `--all-targets --all-features`. So `--tests` costs the RUN of the
# extra binaries, not their compile. Selecting a subset saved little and hid
# a lot.
#
# What stays out of CI is now decided by `#[ignore]` — in the test file, next
# to the reason (network, model weights, GPU, hours-long) — which is the
# mechanism that should carry that decision. An allowlist in a shell script
# is not.
#
# `--tests` is not just `tests/*.rs`: cargo selects EVERY target with
# `test = true`, so this one invocation also covers the lib unittests and the
# bin unit-test module of the root `cargo-refine` bin that Layer 5b's `--lib`
# scope never reached. No `--bins` needed. (The migrated tier bins' unit
# tests — `kat_drain`'s 25 — are Layer 5t's coverage since issue 200 C2;
# `fixer_regate` carries none, measured.)
#
# Deliberately NOT stating per-bin test counts here: they drift with every
# added test and a stale number in a comment reads as a spec. Nothing in this
# script enforces them — Layer 5d's pin is derived from `tests/*.rs` on disk.
RUNLOG="$(mktemp "${TMPDIR:-/tmp}/ci_feature_guard_5c.XXXXXX")"
# (the Issue-734 completion sentinel + its cleanup trap moved to the script
# top as the unified plan-663 exit trap — whole-run coverage, and it carries
# this layer's RUNLOG + 5b2's GATELOG cleanup. Layer 5d parses RUNLOG below:
# the GROUPING LAW — 5c and 5d always share a lane in the parallel driver.)

# Layer 5c was the one UNBOUNDED step in this guard, and unbounded is exactly
# how it failed. `--all-features` is a SUPERSET switch: it turns on every
# feature gate, including ones guarding tests that load model weights or run
# for hours. One such binary (`bonsai_retrieval_probe`: 6.7 GB GGUF, ~50 min in
# RELEASE, run here in DEBUG with both tests loading the model concurrently at
# 15.5 GB RSS) consumed the ENTIRE run, so Layer 5c had never once completed
# since it landed. It was misdiagnosed three separate times as an environment
# problem — a killed process, nohup vs a process-group SIGKILL — because a run
# that simply never returns names no cause. Measured: 4 binaries finished in
# the ~30 min before that probe; 26 finished in the 3 min after it was killed.
#
# `#[ignore]` is the fix for any individual offender (see Bench 055), but
# nothing ENFORCES the annotation, and the next feature to gate a heavy test
# enters this layer silently. So bound the layer and, on expiry, name the
# target it died on — turning "hangs forever, cause unknown" into a diagnosis.
# The budget is deliberately generous: it is a wedge detector, not a perf gate.
LAYER_5C_TIMEOUT_SECS="${LAYER_5C_TIMEOUT_SECS:-3600}"
# Issue 249 A1: `--all-features` enables the two MUTUALLY EXCLUSIVE net pins
# (net-mainnet + net-devnet) — kat_net_pin's explicit "conflict" posture, in
# which every hosted service URL refuses — so every networked CLI test
# (kat_join_cli, build_stamp_cli, frame_time_report_cli, ...) failed here BY
# CONSTRUCTION. Layer 5c therefore runs every feature EXCEPT the net pins:
# the shipped "multi (default mainnet)" posture. Probed 2026-11-19: minus BOTH
# clears all three CLI binaries; minus net-devnet alone still fails 4
# devnet-switch join tests. Each pin alone is compiled by Layer 1 (single-
# feature combos); the conflict posture compiles under Layer 4. The set is
# DERIVED from `cargo metadata`, never hand-listed, so a new feature joins.
LAYER_5C_EXCLUDE="${LAYER_5C_EXCLUDE:-net-mainnet net-devnet}"
LAYER_5C_FEATURES="$(cargo metadata --no-deps --format-version 1 | python3 -c '
import json, sys
drop = set(sys.argv[1].split())
pkg = [p for p in json.load(sys.stdin)["packages"] if p["name"] == "riir-refine"][0]
missing = drop - set(pkg["features"])
if missing:
    sys.exit("Layer 5c: excluded feature(s) no longer exist: " + " ".join(sorted(missing)))
print(",".join(sorted(f for f in pkg["features"] if f not in drop)))
' "$LAYER_5C_EXCLUDE")"
[ -n "$LAYER_5C_FEATURES" ] || { echo "✗ Layer 5c: could not derive the feature set"; exit 1; }
echo "  Layer 5c posture: all features minus [$LAYER_5C_EXCLUDE] ($(printf '%s' "$LAYER_5C_FEATURES" | tr ',' '\n' | wc -l | tr -d ' ') features)"
# Issue 267: 5c runs at opt-level 1 (test + dev profiles, via cargo's env
# profile override — THIS layer only; every other layer and every local
# `cargo test` keeps the plain dev profile). Measured on amo at this layer's
# posture: the lib unittests 291 s → 24 s, t049_t023_stop_verdict 314 s →
# 23 s, modelability_sweep 134 s → 10 s, for a cold test-target compile of
# 125 s (vs ~80 s at opt-level 0). The cost was debug-build overhead in the
# retrieval probes (ub_checks, unfused iterator chains), not the work.
# debug-assertions and overflow-checks are NOT touched — opt-level alone
# leaves them on, so every assert this layer runs still runs.
# LAYER_5C_OPT_LEVEL=0 restores the unoptimized posture.
LAYER_5C_OPT_LEVEL="${LAYER_5C_OPT_LEVEL:-1}"
export CARGO_PROFILE_TEST_OPT_LEVEL="$LAYER_5C_OPT_LEVEL" CARGO_PROFILE_DEV_OPT_LEVEL="$LAYER_5C_OPT_LEVEL"
echo "  Layer 5c profile: dev/test at opt-level $LAYER_5C_OPT_LEVEL (debug-assertions on)"
_TIMEOUT_BIN="$(command -v timeout || command -v gtimeout || true)"
if [ -n "$_TIMEOUT_BIN" ]; then
    set +e
    "$_TIMEOUT_BIN" "$LAYER_5C_TIMEOUT_SECS" cargo test --features "$LAYER_5C_FEATURES" --tests 2>&1 | tee "$RUNLOG"
    _5C_RC=${PIPESTATUS[0]}
    set -e
    # Per-test wall-clock probe: a single test burning a large share of the
    # layer budget is named here, because the layer-level "exceeded Ns" only
    # says WHICH TARGET was last started, not WHICH TEST hung. Measured live
    # (2026-09-05, Docker Desktop cred-helper wedge): docker_tier2_buildcheck's
    # agreement test sat >25 min in ONE `docker build --check` invocation
    # whose CLI blocked forever in `open()` — the in-crate CALL_TIMEOUT now
    # converts that to a loud FAIL; this line names any OTHER test that ever
    # wedges the same way, before the whole layer burns.
    awk '
        /has been running for over/ && /^test / {
            s = $2; for (i = 3; i < NF; i++) s = s " " $i;
            sub(/ has been running for over.*/, "", s);
            sub(/\.\.\.$/, "", s);
            print s
        }
    ' "$RUNLOG" | sort -u | while IFS= read -r slow; do
        echo "  ⚠ slow test (libtest watchdog fired ≥60s): $slow"
    done
    if [ "$_5C_RC" = 124 ]; then
        echo
        echo "✗ Layer 5c exceeded ${LAYER_5C_TIMEOUT_SECS}s and was killed."
        echo "  last target it started:"
        grep -E '^ +Running ' "$RUNLOG" | tail -1 | sed 's/^/      /'
        echo
        echo "  --all-features enables EVERY feature gate, so a test that loads"
        echo "  model weights or runs for hours joins this layer silently. If the"
        echo "  target above is a measurement probe rather than a gate, mark it"
        echo "  #[ignore] with the cost in the reason (Bench 055) — do not raise"
        echo "  this budget to accommodate it. Raise it only when the SWEEP has"
        echo "  legitimately grown."
        exit 1
    fi
    [ "$_5C_RC" = 0 ] || exit "$_5C_RC"
else
    # Never fail the guard over a missing coreutils; just refuse to imply a
    # bound that is not being enforced.
    echo "  WARN: no timeout(1)/gtimeout(1) — Layer 5c runs UNBOUNDED;"
    echo "        a wedged test binary will hang this guard with no diagnosis."
    cargo test --features "$LAYER_5C_FEATURES" --tests 2>&1 | tee "$RUNLOG"
fi
unset CARGO_PROFILE_TEST_OPT_LEVEL CARGO_PROFILE_DEV_OPT_LEVEL
echo "✓ all integration tests + bin unit tests pass"
echo "⏱ layer 5c: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 5c"
fi

echo
if want_layer "5d"; then
LAYER_T0=$SECONDS
echo "=== Layer 5d: no test binary silently ran ZERO tests ==="
# The failure mode Layer 5c's `--tests` cannot catch on its own. A test file
# gated on a feature that `--all-features` does not turn on compiles to an
# EMPTY binary and reports "running 0 tests" — a green PASS that proves
# nothing. The old allowlist could never have caught this either (it names
# targets, not outcomes); parsing the actual run can, and does so without a
# list to maintain.
#
# Scope is `tests/*.rs` only: a bin with no `#[cfg(test)]` module legitimately
# reports zero (`fixer_regate` does, measured), so bins are excluded by the
# match itself rather than by an exemption list that could grow to hide a
# real ghost. Ignored tests still count toward the "running N" total, so a suite
# that is entirely `#[ignore]`d is NOT flagged here.
#
# Verify the instrument BEFORE trusting its verdict. This layer parses cargo's
# human-readable output, which is not a stable API. If that format ever drifts,
# the awk below matches nothing and the layer prints a cheerful green — a
# check that silently stopped checking, which is precisely the bug class this
# layer exists to catch. So: the number of `Running tests/` lines must equal
# the number of top-level `tests/*.rs` files on disk. Nested files
# (`tests/fixtures/*.rs`) are NOT targets — cargo auto-discovers `tests/*.rs`
# and `tests/*/main.rs` only — so the top-level glob is the right expectation.
EXPECTED_TARGETS="$(find tests -maxdepth 1 -name '*.rs' 2>/dev/null | wc -l | tr -d ' ')"
# cargo's human output renders paths with the OS separator (`tests\x.rs` on
# Windows, `tests/x.rs` elsewhere) — the class must accept both or the
# instrument silently counts 0 on Windows and fails its own consistency
# check (measured 2026-08-31, the first Layer 5c completion on this box).
OBSERVED_TARGETS="$(grep -cE '^ +Running tests[\\/]' "$RUNLOG" || true)"
if [ "$OBSERVED_TARGETS" != "$EXPECTED_TARGETS" ]; then
    echo "✗ Layer 5d cannot trust its own instrument — counts disagree:"
    echo "      tests/*.rs files on disk : $EXPECTED_TARGETS"
    echo "      'Running tests/' lines   : $OBSERVED_TARGETS"
    echo
    echo "  Either cargo's output format changed (this parser needs updating"
    echo "  before its verdict means anything), or a test target on disk was"
    echo "  never run. Both are hard failures — a green from an instrument"
    echo "  that stopped measuring is worse than a red."
    exit 1
fi
echo "  instrument check: $OBSERVED_TARGETS/$EXPECTED_TARGETS targets observed"

ZERO_TEST_TARGETS="$(awk '
    /^ +Running tests/ { t = $2 }
    /^running 0 tests$/  { if (t != "") { print t; t = "" } }
' "$RUNLOG")"
if [ -n "$ZERO_TEST_TARGETS" ]; then
    echo "✗ these test targets ran ZERO tests under --all-features:"
    echo "$ZERO_TEST_TARGETS" | sed 's/^/      /'
    echo
    echo "  A cfg-gated test file that compiles empty is a PASS that proves"
    echo "  nothing. Either its \`#![cfg(feature = ...)]\` names a feature that"
    echo "  --all-features does not enable, or the file has no #[test] fn."
    echo "  Fix the gate or delete the file — do not exempt it here."
    exit 1
fi
echo "✓ every tests/*.rs target ran at least one test"
echo "⏱ layer 5d: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 5d"
fi

echo
if want_layer "5t"; then
LAYER_T0=$SECONDS
echo "=== Layer 5t: tier crates (issue 200) at their feature extremes ==="
# The root-package workspace's tier members (crates/riir-refine-fixer +
# crates/riir-refine-trainer) are NOT covered by Layers 1–5d: those are
# default-members-scoped (the root only, by design — the charitable posture
# must not pay the tiers' deps), and --workspace would pull the tiers into
# every root layer (feature unification reaching the default posture is
# exactly what the inner-crate shape exists to prevent). This layer is the
# tiers' coverage owner: clippy at BOTH feature extremes + the full test
# surface at all-features — which compiles + runs the migrated bins'
# unit-test modules (kat_drain's 25 offline tests moved here from Layer 5c
# when the bin left the root package; fixer_regate has none, measured, and
# the fixer lib is a charter stub — a legitimate running-0 there).
# Required-features keep the bins skipped at the bare posture: cargo reports
# the skip, and no target compiles to nothing behind a `#![cfg]` — the
# tier-level green-zero class is the --tests arm's job to surface.
for tier in riir-refine-fixer riir-refine-trainer; do
    cargo clippy -p "$tier" --all-targets --no-default-features -- -D warnings
    cargo clippy -p "$tier" --all-targets --all-features -- -D warnings
    cargo test -p "$tier" --all-features --tests
done
echo "✓ tier crates clean (both feature extremes + all-features tests)"
echo "⏱ layer 5t: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 5t"
fi

echo
if want_layer "6"; then
LAYER_T0=$SECONDS
echo "=== Layer 6: deploy-token guard (the local dev-lane credential law) ==="
# The owner deploy-token law (runbook: ../riir-deployer/.docs/02_runbooks/deploy_tokens.md):
# local env files carry ONLY CLOUDFLARE_DEPLOY_API_TOKEN (dev-lane scoped) —
# CLOUDFLARE_API_TOKEN / CF_API_TOKEN are the prod/CI-only names, forbidden in
# local env files and never an auth source for local scripts; a tracked
# non-comment reference to a prod name must carry the local name on the same
# line (a mapping/refusal line) or be a doc. The static half is cheap and
# CI-includable; a missing deployer checkout is a loud DEFERRAL, never a green.
GUARD="../riir-deployer/scripts/deploy_token_guard.sh"
if [ -f "$GUARD" ]; then sh "$GUARD" --repo "$(pwd)" --static --quiet || exit 1
else echo "  · ../riir-deployer absent — deploy-token guard SKIPPED (deferral, not a pass)"; fi
echo "⏱ layer 6: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 6"
fi

echo
if want_layer "7"; then
LAYER_T0=$SECONDS
echo "=== Layer 7: corpus-pins manifest gate (plan 329 P1, issue 197) ==="
# The committed `.benchmarks/pins_manifest.json` is the single count source
# of truth; this layer re-derives the live counts from the compiled corpus
# builders (cargo test drives src/pins_manifest.rs's dump) and refuses any
# drift + any stale live prose row (AGENTS/README/.docs). A red is repaired
# by `--write` ONLY when the corpus genuinely moved; the manifest diff lands
# WITH the corpus change. The pins posture build is warm after Layers 2–5.
python3 scripts/pins_manifest.py || exit 1
echo "✓ pins manifest + prose agree with the compiled corpus"
echo "⏱ layer 7: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 7"
fi

echo
if want_layer "8"; then
LAYER_T0=$SECONDS
echo "=== Layer 8: fmt gate (issue 223 T4 — rustfmt-clean, map-driven exclusions + tripwires) ==="
# Zero cargo, warm ~1 min on a quiet box (batched per-chunk rustfmt; the
# per-file fallback only fires on a refusing chunk). Missing rustfmt = loud
# NO VERDICT exit 2 — blocking, never a silent skip (condition 4). The gate
# never writes: it flags; the fix is a bare `rustfmt <file>` + commit.
python3 scripts/fmt_gate.py || exit 1
echo "✓ fmt gate clean (drain list only shrinks — never pin new drift)"
echo "⏱ layer 8: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 8"
fi

echo
if want_layer "9"; then
LAYER_T0=$SECONDS
echo "=== Layer 9: bin-target feature-combo gate (issue 231) ==="
# The cfg-union blind spot: Layers 3 (singles) and 4/5a/5c (--all-features)
# share it — a union consumer whose producer stayed on one arm breaks only
# at the pair posture this layer compiles. Warm after Layers 2–5 (each combo
# ~2–13 s incremental on the dev target). --canary proves the floor fires.
sh scripts/bin_target_combo_gate.sh || exit 1
echo "✓ bin-target combos compile (matrix: scripts/bin_target_combos.txt)"
echo "⏱ layer 9: $(( SECONDS - LAYER_T0 ))s"
else
echo "·· skip layer 9"
fi

echo
GUARD_COMPLETED=1  # the verdict lines — see the guard exit trap at the top
if [ -n "$SELECTED_LAYERS" ]; then
    echo "SELECTED PASS COMPLETE (layers: $SELECTED_LAYERS)"
else
    echo "=== All layers PASS ==="
    echo "✓ feature guard passed"
fi
