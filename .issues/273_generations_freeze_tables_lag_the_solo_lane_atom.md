# Issue 273: the solo-lane corpus addition (needless_option_as_deref) landed without the generations freeze-table re-freeze

**Status:** Open
**Claimed:** zed-453-compose@m3, 1797051840, expires 2026-12-11T17:30Z

## The finding

The 2026-12-05 solo lane added `needless_option_as_deref` to the clippy corpus
+ `--fix` (the post-mining-intake head). The clippy corpus's atom table feeds
the score-bench generation ladders (`specs()` derives the gen-2 k-ladder from
`atoms()`), so the new atom minted two new specs — `gen2-k1-needless_option_as_deref`
and `gen3-k1-needless_option_as_deref` — and neither is labeled in
`FROZEN_LABELS`/`FROZEN_LABELS_V3` nor named in `EXCLUDED_IDS`/`EXCLUDED_IDS_V3`.
The freeze loudness gates (`score_bench::generations::tests::freeze_status_holes_are_loud{,_v3}`)
fire exactly as designed:

```
spec gen2-k1-needless_option_as_deref is neither labeled nor excluded
spec gen3-k1-needless_option_as_deref is neither labeled nor excluded
```

Verified pre-existing at develop HEAD (stash-clean tree, 2026-12-10): the
all-features lib test posture has been red since the solo lane's landing.
Found by this lane while gating plan 453 Phase 3 at all-features
(`.benchmarks/180` discloses it; this issue makes it routable).

## The fix (the documented discipline — the P15 re-freeze precedent, in-source)

Regenerate both freeze tables deterministically with the freeze e2e oracle
(labels = per-atom expects for clean atoms; exclusions for atoms whose spec
interferes), then re-verify against real clippy:

```sh
cargo test --features score_bench --test generation_v2_freeze -- --ignored --test-threads=1 --nocapture
cargo test --features score_bench --test generation_v3_freeze -- --ignored --test-threads=1 --nocapture
```

Paste the emitted `EXCLUDED_IDS` + `FROZEN_LABELS` (and the V3 twins) into
`src/score_bench/generations.rs`, re-run the loudness gates green, and record
the re-freeze verdict (drift/exclusions/verified counts) in this issue before
closing it.

## Non-goals

No corpus or rule changes; no drafter/pruner changes. The freeze tables are
generated data — the only edit is the regenerated table literals + this
issue's record.
