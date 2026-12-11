# Research 499 — Batch 487: the sec slice of the 11-13 delta-sweep pool (Plan 466)

**Status:** RECORD — landed with the batch; the pool's sec rows converted 2026-12-11.

## Provenance

Pool: `.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 11-13 delta sweep"
(zed-d2d18aff-c2@m3, 2026-11-12T23:56Z) — the sec pool (3), slice C of the pool's slicing
(slice A = top-k cluster, B484 live; slice B = tensorfold quartet, B485 landed; the
rust_perf 4 DELIBERATELY unclaimed by this lane while B486 owns the rust_perf count web).
T0 freshness receipt at the snapshot head (zed-t0-prep@amo, 2026-12-10) probed the three
rows' law vocabulary ZERO-hit in the sec corpus; the claim lease (`deab38dda`) preceded all
authoring. NOTHING INVENTED — every quote byte-verified at the re-clone this session.

## The three rows

### R1 `excluded-sumexp-complement-cancellation` (Numerics, suggest-only)

vllm-project/vllm @ `61968a50d578ba9078dcf036eaf16d688d10cc46` (Apache-2.0, #65229,
HEAD == pin at the re-clone). The law: a feature whose quantity of interest is the
COMPLEMENT MASS computes the excluded sum directly — forming the full sum then
subtracting the max's own e^(m-m)=1 term cancels the complement below an fp32 ulp of
1.0 (~6e-8), which a confident drafter reaches routinely. T0 verification carried the
docstring verbatim, the TIE law (excluding by VALUE zeroes every tied entry — add back
all but one), the PADDING arm (an all--inf block ties with itself; contributes none —
in the source, NOT in the staged row), and the upstream failure-mode prose (dropping
all k tied maxima clamps the feature to +MAX_LOG_ODDS — "maximal confidence for a
maximally ambiguous row, the exact inversion of the truth"). Dedup: the Issue-185
family (softmax-onehot-collapse + neg-ln-softmax-prob) owns the LOSS/GRADIENT side
and shares the same excluded-LSE technique; `kl-penalty-exp-minus-d-cancellation`
(B366) is the expm1 cousin; the naive estimator form (`total - 1.0` on the
PRE-normalize sum) is a shape their detectors never see. The two cliff spellings are
the same physics from opposite sides: Issue 185's margin 24·ln2 ≈ 16.6 (where p rounds
to 1.0) = this law's "below an fp32 ulp of 1.0" read from the sum side — carried
in-rule as a corroboration, both directions.

**T0 correction:** the staged row's "sum-of-expvents" vocabulary does not appear in the
source; the source is `_max_and_excl_sumexp` — the rule name is source-faithful
(`excluded-sumexp-…`), disclosed in the corpus entry and the plan.

### R2 `unix-socket-owner-only-three-layer` (InputValidation, suggest-only)

ashhart/TensorFold @ `4be8a2658bb2157be343668685d5f372a176c768` (HEAD == pin). The law:
a local unix socket is owner-only in THREE layers — refuse an existing path (bind,
never replace), refuse a parent dir writable-by-others unless sticky (the exact
`mode & 0o022 != 0 and mode & S.ISVTX == 0 → ParentWritableByOthers` gate), verify
each peer's uid (SO_PEERCRED on Linux, getpeereid on macOS) with unknown = fail-closed.
**T0 license correction:** tensorfold is Apache-2.0 since 0.6.0 (`e3ac0eaad`,
2026-09-30; README §"TensorFold is Apache-2.0") — earlier fleet records (B459 era)
said MIT; the corpus entry carries the correction. TWO atoms verified at the pin
beyond the staged row: the mode-before-listen ordering ("Set before listen: no one
can connect while the socket still has the default mode") and the dev+ino custody
unlink (close unlinks the path only while it is still the recorded file). Dedup:
peercred/getpeereid/ParentWritableByOthers greps ZERO across src/ at landing HEAD;
compose `secret-file-create-without-0600` (the file-mode layer alone), B329 (inbound
TCP host gating — this is its local-IPC twin), B337 (takeover detection — the
refuse-existing layer is the unix-side refusal of the same identity-theft window).

### R3 `warned-decode-second-fill-sentinel-agreement` (InputValidation, suggest-only)

ashhart/TensorFold @ `a0da83b48a4b9198e31b5401276e736fd106deea` (HEAD == pin). The law
(commit message verbatim): "TurboJPEG reports a fatal error as a warning when a warning
came first, so a decode could return success over rows libjpeg never wrote. Decode over
zeros and, on a warned decode, again over 0xFF: refuse unless both agree. Clean decodes
keep their bytes." The zeros pre-fill is LOAD-BEARING (the sentinel needs a known fill).
Dedup: B345 verify-before-promote is a provenance check on the artifact — THIS is a
self-consistency check on the decoder's own output (an authentic artifact can still
decode partially; the digest cannot see unwritten rows); the null-sentinel/
poison-sentinel rules own VALUE sentinels read by the caller — this is a FILL-pattern
differential consumed by the second pass.

## The gate's catches (the fixture discipline working)

`fixtures/b487_sec_fixtures.rs` 12/12 standalone debug AND -O — six defects caught
en route, two of which had infected the corpus strings themselves:

1. `f32::from(ties - 1)` — `From<u32>` is not implemented for f32 (u8/u16 only);
   the corpus R1 fixed_code carried the same defect, repaired to `(ties - 1) as f32`.
2. The wroteAll control-flow deviation — my first law model refused WARNING twins
   before the byte compare; the source's order is: a FATAL twin refuses, then the
   byte comparison decides everything else (a warning twin may still agree). Corpus
   R3 fixed_code carried the same deviation, repaired to the source order.
3. A sign error in the tie expectation (the feature is -ln(complement) = -ln(2),
   not +ln(2)).
4. An over-strict +inf expectation on the value-exclusion tamper (the tail mass is
   ~6e-13 > 0 → the tamper reads ~28.2, near-maximal — asserted > 20.0 honestly).
5. The naive-form arm called the GATED serve — restructured with a real naive arm.
6. The twin-fatal arm drove the law wrapper with one plan — reworked to drive
   `decompress` directly (the wroteAll order).

Also repaired at write time: the three rules' fixture strings landed with
double-backslash-n escapes (one extra escaping pass at authoring) — decoded, they
produced single-line fixtures with literal \n junk; `every_fixture_parses` would have
passed them vacuously (a one-line `//`-comment body parses as an EMPTY file). Rewritten
to the house single-backslash spelling; the decoded fixtures verified. LESSON: a parse
gate over fixture strings is blind to the EMPTY-FILE degeneration — the standalone
execution discipline is what actually proves the fixture bodies exist and behave.

## Grades

All three suggestion-only NotBenchable-by-domain (cancellation/permission/sentinel
wins have no validator host; bench_spec None), never FIXABLE_SEC. Detector notes:
R1 vocabulary-gated (`proposers::excluded_sumexp_cancellation` named, deferred);
R2/R3 detector-none-at-landing (bind-time fs state + accept-time kernel queries /
warning-taxonomy call-shape a parse-only pass cannot bind).

## Verdict negotiation (round 1 REVISE — folded)

The batch verdict gate caught four real defects before landing: (1) R1/R3 cited
`proposers::` detectors that do not exist (re-spelled `none at landing … no proposer
shipped with this batch`); (2) R2's fixed_code carried an E0614 OnceLock deref
(restructured); (3) R2's fixed_code contradicted its own mode-before-listen atom —
std's `bind` is bind+listen in one call, and std has NO `umask()` setter (verified
against the std source at 1.99.0) — reworked to the 0700-parent arm with the honest
STD-EXPRESSIBILITY note (the exact ordering needs raw libc); (4) R1's padding arm
returned +inf on an all--inf row — maximal confidence on empty input, the exact
inversion — re-signed as a typed abstain (`Option<f32>`). The verdict also added a
NEW gate: compile-check every corpus code string (`rustc --crate-type lib`), not
just syn-parse — 6/6 OK after the fixes (R3's strings gained self-contained
`mod decoder` stubs). LESSON (the third catch-class this batch): a parse gate and
even a passing fixture file do not prove the corpus's OWN sketch strings compile —
the compile harness is now part of this lane's landing evidence.

## Landing

Corpus 128 → 131 (sec), total 2122 → 2125. Gates: default lib 4127/0, sec-posture
lib 4634/0, clippy -D ×3 postures clean, retrieval floors HELD (30 passed at the
default posture), pins_manifest --write landed with the corpus change, count web
one-landing (AGENTS + README + `.docs/11_domains/sec.md` + health_views sec 131 /
total 2125). Two PRE-EXISTING prose drifts NOT mine (per the T0 receipt's lane
assignment): README kernel 1187 vs 1191 (B485's lane), `.docs/11_domains/rust_perf.md`
595 vs 596 (B486's lane). Session: zed-m3-b487@m3.
