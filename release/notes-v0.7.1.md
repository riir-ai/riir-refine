# Release notes — v0.7.1 (the unfixed-queue exchange goes fleet-wide)

The other half of the loop crosses rigs now. `sync` carries APPLIED fixes;
**`cargo refine push` / `cargo refine pull`** carry everything no rule fixed
yet — the authoring queues — so every rig converges on the same unfixed set
through the service, signed by its own account key. No tokens, no KAT, no
TUNA: the account identity is the whole credential story.

---

corpus: rust_perf 789 (+8) · kernel_opt 1295 (+2) · sec 182 (+1) · ane 41 (=) · shader_perf 28 (=) · clippy_lints 123 (=) · dist 10 (=) · docker 31 (=)

**Verify with SHA256SUMS; dependency attributions in THIRD_PARTY_LICENSES.md. Install: see README.**

## What changed since v0.7.0 (user-visible)

- **`cargo refine push` / `cargo refine pull`** (points posture; the flag
  forms ride `misses --push` / `--merge`'s sibling `--pull`) — the
  cross-rig UNFIXED-queue exchange: push exports the repo's whole
  `.refine/misses/` tree (every intake lane) and POSTs it to the service
  signed by the account key; pull GETs the merged fleet set and merges it
  (digest + path law verified before anything writes; idempotent;
  conflicts counted, never overwritten). The server gate is the
  BALANCE-class floor — signature + a live key — so every logged-in rig
  pushes as itself (riir-dapps issues 179+181).
- **The join verb tells the truth** — typed server refusals
  (`identity_taken` / `binding_conflict` / …) render their REMEDY; the
  old "the binding completes when the contribution service ships"
  sentence — which masked a real refusal behind a success-sounding line —
  now appears only when the service is genuinely unreachable.
- **The corpus** — 11 new mined rules across rust_perf/kernel_opt/sec
  since v0.7.0.
