# Plan 455 — Batch 476: the tiny-skia `approx_powf` follow-up batch

**Status:** LANDED + CLOSED 2026-12-09 — all tasks done; rust_perf 582 → 583 (notbenchable 415 → 416, benchable 167 UNCHANGED); verdict gate r1 AGREE-with-conditions session `85f18d91-1f83-43a0-82ac-2270210c292b`, all conditions folded into the rule + fixture; the landing commit carries the records + counts one-landing.
**Lease closed:** zed-continuation@m3, 1796785679, expired 2026-12-11T12:00Z — discharged by this landing (the batch landed within the lease).

The B475 T0b staged finding's conversion (the Batch-421 precedent: a staged
finding becomes its own follow-up batch — new claim row + verdict gate first,
never forced into the parent batch's approved candidate set). ONE rule, the
same source (tiny-skia @ `5d475477`, the pin B475 already verified), landing
in `entries_142` beside the five B475 rules.

## The finding (recorded by B475's T0b, extended by this lane's T0b)

`math.rs:30-56` `approx_powf` — the Skia-cited machinedlearnings fast
log2/exp2 mantissa bit-hack powf (`math.rs:31` cites
`http://www.machinedlearnings.com/2011/06/fast-approximate-logarithm-exponential.html`),
consumed by the sRGB gamma conversions (color.rs:484/490/509/515 — expand +
compress, the SimpleSRGB + FullSRGBGamma exp arms; the small-x piecewise arms
`x<=0.04045 → x/12.92` and `x<=0.0031308 → x*12.92` stay EXACT). Birth
`cc61168` "Add gamma correction passes" — single-commit `-S` sweep, never
touched. ZERO corpus owners of the bit-hack mechanism (greps at landing HEAD).

**The NEW T0b depth (this lane, at the fresh clone):** the SAME bit-hack is
implemented a SECOND time, vectorized — `src/wide/f32x8_t.rs:251-282`
`f32x8::powf` carries the identical magic constants and serves the PER-PIXEL
gamma stages (`pipeline/highp.rs:1163-1222`: gamma_expand_22 / compress_22 /
srgb_expand / srgb_compress over f32x8 lanes). The two ports are re-derived,
not shared, and their corners differ measurably:
- **Rounding mode:** scalar `a.round()` = half-away-from-zero; the vector's
  `round_int()` = `_mm256_cvtps_epi32` (CVTPS2DQ, nearest-even) — and
  wide/f32x8_t.rs:195-198 ADMITS it in-code: "These technically don't have
  the same semantics for NaN and out of range values, but it doesn't seem to
  matter as Skia does it the same way."
- **Exponent estimate:** scalar `(x.to_bits() as f32)` (u32→f32, always
  positive) vs vector `x.to_i32x8_bitcast().to_f32x8()` (i32→f32, negative
  for negative x) — divergent off-domain (sRGB never feeds x<0;
  NormalizedF32 is clamped [0,1]).
- The scalar carries explicit early-exits (x==0/1 → x; underflow → 0.0;
  overflow → inf via a bits-compare); the vector clamps `a` to
  [0, inf_bits] then blends the x==0/1 skip — equivalent on-domain
  (to be MEASURED, never assumed, by the fixture's parity arm).
- **The tier fact:** lowp's gamma stage slots are `null_fn` (lowp.rs:145-152)
  and `RasterPipelineBuilder` forces the highp pipeline when ANY stage is
  null (pipeline/mod.rs:409-414 `is_lowp_compatible`) — a gamma-corrected
  fill ALWAYS runs the f32x8 tier; the approximation's home is the hot path.

## Tasks

- [x] T0 re-clone + verify — fresh `.raw/tiny-skia` at the pin `5d475477`; `git ls-remote` tip == pin re-verified (2026-12-09, EMPTY two-pin diff, upstream unmoved since B475's morning check); birth sweep `cc61168`
      single-commit; math.rs:30-56 + color.rs:460-540 + wide/f32x8_t.rs quotes byte-read at the clone.
- [x] T0b the pairing depth-read (above) + the lowp null_fn / highp-forced
      trace + the round_int rounding-mode finding — recorded in the rule. The
      NEON paths checked too: `vcvtnq_s32_f32`/`vrndnq_f32` are nearest-even
      by hardware semantics — ALL of tiny-skia's vector round paths are
      nearest-even while the scalar `f32::round` is half-away.
- [x] T1 dedup re-verification at landing HEAD, 3+ vocabularies
      (`powf|log2|exp2|mantissa|bit-hack|machinedlearnings|gamma|srgb`):
      ZERO owners of the bit-hack mechanism; adjacent-distinct compose-cites
      adjudicated line-by-line: entries_03 `powi-vs-powf` (the EXACT
      constant-integer-exponent lowering — a different instrument),
      entries_142 R4 (the transcendental-band sibling), kernel_opt B189/B436
      (the LUT class, cited not merged); entries_33/103 log2/exp2 hits are
      incidental senses (perfect-hash names, n·log2 k comparisons).
- [x] T2 authoring — `entries_142` R6 `powf-log2-exp2-mantissa-bit-hack-band-gated`
      (arithmetic; suggestion-only NotBenchable-by-model, bench_spec None;
      no speed claim in-rule — the regime stated as band-on-sub-domain per
      the verdict; the width-pairing + corner-divergence notes inside R6 per
      the verdict's "belongs inside R6" condition; "upstream ships it twice",
      never a PR lead). Faces landed count-neutral: entries_03 `powi-vs-powf`
      (the lossy arm) + entries_142 R4 (in-file band-family note). The
      entries_142 module-doc staged note → CONVERTED (R6 doc block + the
      staged paragraph marked landed; F5's cheap_distance row STILL STAGED,
      sibling-owned).
- [x] T3 fixtures `b476_perf_fixtures.rs` — standalone debug AND -O, 5/5
      green both postures, zero warnings, values bit-identical across opt
      levels. The verdict's four required fixes folded: (r1d) `k in 0..=255`,
      x=k/255, compared in the CONSUMER'S output — both results quantized
      with `round(v·255)`, codes differ ≤1 (measured worst exactly 1 at
      x≈0.612 y=2.2); (r1c) the parity arm NAMES the modeled path (nearest-
      even = x86 CVTPS2DQ + NEON vcvtnq by hardware semantics, executed as
      `round_ties_even`; tiny-skia's own AVX/NEON binaries NOT executed;
      scalar `f32::round` half-away) — disagreement count pinned EXACT 0
      over 500k points (the corner lands only at exact .5 reconstructions;
      by construction possible, measured absent, never claimed impossible);
      one-way CEILING pins slightly above measured (ulp 4400/4700/1500/1450
      vs measured 4102/4411/1360/1310; rel 3.2e-4/3.3e-4/1.2e-4/1.15e-4 vs
      measured 2.824e-4/3.025e-4/1.060e-4/1.019e-4); the tamper (r1e) uses
      a runtime black_boxed constant and lands 8,392,676 ulp — an order of
      magnitude past the clean band and far past the 1M bar, at both opt
      levels (constant-folding impossible).
- [x] T4 standing gates — lib default 4101/0 · rust_perf corpus 245/0 ·
      rust_perf_bench 4137 passed with ONLY the pre-existing batch470
      div255 GOAT cell red (stash-verified at HEAD without my diff — the
      B475-landing-disclosed load-sensitive class, their lane's) · no-default
      1089/0 · latent_retrieval 4265/0 (floors HELD, no re-pin) · clippy −D
      ×3 clean (my files; the doc-markdown backtick lints caught and fixed
      en route) · fmt (my files) · pins_manifest --write landed WITH the
      corpus change.
- [x] T5 count one-landing — 583: AGENTS §Role + the batch paragraph +
      README + .docs/11_domains/rust_perf.md + health_views (perf 583, total
      2091 + both count tests) + tests_02 annotated 537→538 (both sites) +
      tests_04 corpus pin + tests_05 ×4 + kernel_opt tests.rs witness +
      corpus mod.rs header + entries_142 module doc. The benchable/notbench
      split: benchable 167 UNCHANGED / notbenchable 416.
- [x] T6 THE VERDICT GATE — request_verdict round 1 executed BEFORE the
      landing: AGREE with conditions (session above), all folded: r1d range
      + consumer-output shape; r1c modeled-path naming; one-way ceiling
      pins; no-speed-claim wording; the sync/replay anti-regime added to
      the rule (hashed/bit-compared-across-machines outputs — the ports
      can never be the reduction path for anything synced).
- [x] T7 records one-landing — Research 489 ADDENDUM row (the conversion +
      the pairing depth); this plan closed + the lease folded (`**Lease
      closed:**` reshape); snapshot LANDING row + the pool row.
- [x] T8 landing commit + push + teardown (`.raw/tiny-skia` + /tmp fixture
      binaries + the i456 target dir).

## Honest caveats

- m3 is on battery (97%, charging) this window — that is WHY the rule is
  graded suggestion-only fidelity-pinned (no timing cell owed); if the
  verdict demands a ns/op cell, it queues on a rig (`agent-mail rig run`),
  never this box on battery.
- The width-pair parity arm measures the ports as-written; if the sweep
  finds zero disagreements on-domain, the divergence note says exactly that
  (on-domain agreement MEASURED, off-domain divergence by construction) —
  never manufactured drama.
- The rule teaches a LOSSY transform: suggestion-only forever; the fix lane
  must never auto-apply a numerics-changing rule.
