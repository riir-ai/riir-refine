# Release notes — v0.7.0 (the points posture learns to sync)

`cargo refine sync` now exists in the shipped points posture — the push half
of the contribution wire, plus the post-join backlog offer that closes the
first contributor's gap: fix runs that ended **before** `join` never fed the
network, and nothing afterwards ever offered to push what they left.

---

corpus: rust_perf 781 (+469) · kernel_opt 1293 (+217) · sec 181 (+130) · ane 41 (new) · shader_perf 28 (+20) · clippy_lints 123 (+8) · dist 10 (+2) · docker 31 (=)

**Verify with SHA256SUMS; dependency attributions in THIRD_PARTY_LICENSES.md. Install: see README.**

## What changed since v0.5.0 (user-visible)

- **`cargo refine sync` (points posture)** — the PUSH half only: the same
  worker `POST /sync` route and payload-v4 wire as the kat lane (same
  redaction gate, same Ed25519 account signature, same network-bound v2
  signing), with the contribution vocabulary and no charge/burn/lease
  surface. Gated on the contribution consent (`join`/the run prompt) + the
  legacy opt-out record. `sync --export -` previews the exact batch
  locally (throwaway key, sends nothing).
- **The post-join backlog offer** — `join` now counts the repo's
  gate-passed fix rows from runs before the join and offers once:
  `sync them now? [Y/n]` (default Y on empty; `--yes`/`RIIR_REFINE_YES=1`
  takes the default; non-interactive runs print the hint and never send).
- **The corpus** — 867 new mined rules since v0.5.0 across all domains
  (the headline: rust_perf ×2.5, kernel_opt +217, the new `ane` domain).
EOF
