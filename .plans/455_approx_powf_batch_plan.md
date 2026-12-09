# Plan 455 — Batch 476: the tiny-skia `approx_powf` follow-up batch

**Status:** IN FLIGHT — claimed 2026-12-09T03:07Z, lease exp 2026-12-11T12:00Z
**Claimed:** zed-continuation@m3, 1796785679, expires 2026-12-11T12:00Z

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

- [ ] T0 re-clone + verify — fresh `.raw/tiny-skia` at the pin `5d475477`;
      `git ls-remote` tip == pin re-verified (2026-12-09, EMPTY two-pin diff,
      upstream unmoved since B475's morning check); birth sweep `cc61168`
      single-commit; math.rs:30-56 + color.rs:460-540 + wide/f32x8_t.rs
      quotes byte-read at the clone.
- [ ] T0b the pairing depth-read (above) + the lowp null_fn / highp-forced
      trace + the round_int rounding-mode finding — recorded in the rule.
- [ ] T1 dedup re-verification at landing HEAD, 3+ vocabularies
      (`powf|log2|exp2|mantissa|bit-hack|machinedlearnings|gamma|srgb`):
      ZERO owners of the bit-hack mechanism; adjacent-distinct compose-cites:
      entries_03 `powi-vs-powf` (the EXACT constant-integer-exponent lowering
      — a different instrument; this rule owns the LOSSY non-integer arm),
      entries_142 R4 `sweep-gradient-atan-fpminimax-polynomial` (the
      transcendental-band sibling — reduce to a bounded domain + measured
      band), kernel_opt B189/B436 (the LUT class, cited not merged).
- [ ] T2 authoring — `entries_142` R6 `powf-log2-exp2-mantissa-bit-hack-band-gated`
      (arithmetic; suggestion-only NotBenchable-by-model, the sibling R4's
      fidelity-pinned posture: the DECISION is adopting the approximation at
      a measured band; the latency axis is obvious-but-unpre-registered;
      bench_spec None). The rule carries: the machinedlearnings constants
      verbatim, the small-x piecewise arm stays exact, the special-case arms
      per consumer, the width-pairing + corner-divergence notes, the regime +
      anti-regimes (exact-parity consumers; unbounded/x<0 domains; f64 lanes;
      iterative error-compounding chains), the dedup adjudication, UPSTREAM
      PRESENT-at-pin (decision content, never a PR — upstream ships it twice).
      Count-neutral faces: entries_03 `powi-vs-powf` (the powf-cost family's
      lossy arm), entries_142 R4 (in-file band-family note). The entries_142
      module-doc staged note → landed.
- [ ] T3 fixtures `b476_perf_fixtures.rs` — standalone
      `rustc --edition 2021 --test` debug AND -O, zero warnings, ORIGINAL
      MODELS ONLY: (r1a) the band arms on the four consumer sub-domains
      vs the f64 oracle AND vs f32::powf — measured max-ulp + max-rel pinned
      with margin in the header; (r1b) the special-case arms (0, 1,
      underflow→0.0, overflow→inf, per exponent); (r1c) the width-pair parity
      arm — the lane-wise re-derivation (round_ties_even) vs the scalar port
      over the dense sweep: disagreement count MEASURED and pinned (the
      rounding-mode corner made quantitative, never assumed); (r1d) the
      u8-grid tolerance leg — for every k in 0..=255 the hack and the f64
      oracle stay within one u8 quantization step on the expanded domain
      (the consumer-tolerance proof); (r1e) the TAMPER — a flipped magic
      constant must blow the pinned band (the gate catches).
- [ ] T4 standing gates — lib default + rust_perf_bench (no timing cells
      added) + no-default + latent_retrieval (retrieval floors HELD, no
      re-pin expected) + clippy −D ×3 + fmt (my files) + pins_manifest
      --write + numbering gate + dual_allocation gate + claim lint.
- [ ] T5 count one-landing — rust_perf 582 → 583 (benchable 167 / notbenchable
      415 → 416): AGENTS §Role + README + .docs/11_domains/rust_perf.md +
      health_views (perf 583, total 2090 → 2091) + tests_02 annotated
      537 → 538 + tests_04 corpus count 582 → 583 + the batch comment chain +
      corpus mod.rs header + the kernel_opt tests.rs witness.
- [ ] T6 THE VERDICT GATE — request_verdict round 1 on this plan + the
      finding (grade, faces, fixture plan) BEFORE the landing commit; fold
      any conditions; AGREE ⇒ land.
- [ ] T7 records one-landing — Research 489 addendum row (the staged finding
      → landed, the pairing depth); this plan closed + lease folded
      (`**Lease closed:**` reshape); snapshot LANDING row + the pool row.
- [ ] T8 landing commit + push + teardown (`.raw/tiny-skia` + /tmp scratch).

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
