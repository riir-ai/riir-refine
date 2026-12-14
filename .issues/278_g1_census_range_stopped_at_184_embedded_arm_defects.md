# Issue 278 — the G1 store census range stopped at entries_gpu_184 (six batches absent) + 7 latent embedded-arm defects the backfill surfaced

**Status:** OPEN
**Lease closed:** zed-f888178f@amo, 1797052554, expires 2026-12-14T06:00:00+00:00 — stolen 2026-12-14T03:31Z by zed-be8191d1@m3 with dead-proof (holder absent from amo rig status; zero session repo activity since the 2026-12-12T05:15Z claim commit, 46h) + steal notice mailed; the T2 repair this lease held is SUPERSEDED by i282 (72c269aa2 + 2b6521469 + a82a5d614)
**Claimed:** zed-be8191d1@m3, 1797219065, expires 2026-12-16T03:31:05+00:00

Found by the Batch 498 landing (Plan 475, 2026-12-12) while re-emitting the G1
store per the Issue-260 standing rule.

## T1 — the census range (REPAIRED in the B498 landing; this issue records it)

`expected_corpus_files()` iterated `1..=184` — last bumped at Batch 480. Every
landing after (B485/B490/B493/B494/B496/B497) shipped without its rules in the
store (13 rules at HEAD), both lists (`expected_corpus_files` +
`per_file_entries`) blind together, the comparison staying green — the
B379/B402/B404 class again. Repaired in the B498 landing: range 1..=191 +
`per_file_entries` backfill + the `expected_corpus_files_cover_all_batches`
pin 185→192, store re-emitted at 1201 rows (full population).

## T2 — the 7 latent embedded-arm defects the backfill surfaced (owners' files)

The standalone fixture files (`fixtures/bNNN_fixtures.rs`) passed at each
batch's own landing, but the EMBEDDED `#[test]` copies inside the rules'
`ref_shape`/`opt_pattern` strings — what the harness compiles, and what
consumers receive — fail the cascade. Full report: `/tmp/g1_full_report.json`
(regenerate: `cargo run --release --example kernel_goat_g1 --features
kernel_opt -- --full --out /tmp/g1_full_report.json`).

| file | rule | defect class |
|---|---|---|
| entries_gpu_185 | moe-router-row-threshold-bit-identical-tile-routing | pair RUN-FAIL |
| entries_gpu_185 | segment-stage-chain-one-launch-bit-equal-fusion | opt COMPILE-FAIL |
| entries_gpu_185 | scale-bias-pair-dedupe-u16-index-table | opt COMPILE-FAIL |
| entries_gpu_186 | frozen-reference-routing-for-training-side-probes | ref+opt COMPILE-FAIL |
| entries_gpu_188 | gather-operand-vectorized-along-contraction-refused-by-name | opt COMPILE-FAIL |
| entries_gpu_188 | plane-launch-capped-grid-stride-walk-amortizes-launch-startup | ref RUN-FAIL |
| entries_gpu_189 | group-limited-selection-typed-route-refusals-sass-identity | ref RUN-FAIL (`the_oracle_judges_near_ties`: left 0, right 1) + opt COMPILE-FAIL (`{integer} * f64`) |

Owners: B485 (tensorfold ×3), B490 (Tsuki ×1), B494 (cubecl/vllm ×2),
B496 (tensorfold ×1). The 6 pre-existing fails (entries_gpu_183/184,
B479/B480 — the pre-registered cells never run) are unchanged by this repair.

## T3 — the fix

Per-rule: repair the embedded arm strings (fixture code only — never the
pinned quotes), re-run `kernel_goat_g1 --filter <rule>`, then re-emit the
store. The digest re-keys with the string change (the annotation channel
follows automatically). The 13-fail store verdict stays disclosed until T2's
rows are individually green.

## Status line note

- [x] T4-row — the deny_gate red adjudicated by FIX (better than pin): serde_json 1.0.154→1.0.157 (RUSTSEC-2026-0649 + 0650 + 0659 — the RawValue/stack-overflow/Value trio, the upstream Solution line `>=1.0.157`) + the coordinated serde_core/serde_derive 1.0.229→1.0.230 (the yanked-crate warnings); curve25519-dalek RUSTSEC-2026-0620 PINNED in deny.toml (AVX-512-backend-only — the feature is not enabled anywhere in this tree, the lock's dalek runs the fiat-crypto backend; consumer is SSH key signing; the dalek >5.0.0 bump is a semver-incompatible auth-lane act, tracked here); the gate green at close-out (`advisories ok / PASS`); the red verified identical at HEAD before the fix (stash-run).
- [ ] T2 arms repaired rule-by-rule (owners' lanes)
- [ ] store re-emitted green (0 fails beyond the disclosed pre-registered-cell class)
