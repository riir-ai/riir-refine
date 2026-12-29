# Plan 643 — Clippy derivable_impls

**Status:** Closed 29 December 2026 ICT. [Research 647](../.research/647_derivable_impls.md)
amends the standing B185/B228 "structural DEFER" verdict: the suggestion is
a fully MachineApplicable 2–3-part edit whose applied-compiles are
behavior-identical on this box for every firing shape probed (struct,
enum with correct `#[default]` variant marking, tuple struct, mixed
body, skip-covered impl); every hazard class probed (generic bound
delta, non-default body, unknown ctor, doc-commented impl) is pre-gated
SILENT by the lint's own firing set — EXCEPT the attribute class, which
FIRES and carries the screen's one real divergence: the delete span
starts at the `impl` keyword, so an attribute above the impl re-attaches
to the next item (inert for skip/allow; a cfg orphan changes
compilation on 32-bit-pointer targets). The committed probe
(`scripts/plan643_derivable_impls_probe.py`, 11 rows PASS) caught the
cfg class after two scratch fixtures were confounded. AUTHORABLE
(FIXABLE tier) — staged as a pack lead behind the known-default-
expression gate PLUS the attribute-above refusal (Research 647 §authoring
design). Renumbered 646→647 same session (first-allocation race to
`646_renderer_review_corpus`, citation_weight 5–3).
**Lease closed:** glm-flash@amo, 1798548638, was expires 2026-12-31T12:50:38Z (claim `9929d75f`).

- [x] Dump the 0.1.99 diagnostic (group, applicability class, suggestion
      shape — impl-header span, derive-attribute text) on the canonical
      manual-Default fixture. Measured: 2-part MachineApplicable (delete
      impl + insert derive); byte-identical firing on 0.1.100 too.
- [x] Probe the equivalence gate: a manual Default returning non-derive-equal
      field values must NOT fire (the behavior-preservation premise).
      Confirmed SILENT.
- [x] Probe the generic bound delta: a manual `impl<T> Default` whose body
      needs no `T: Default` (e.g. `Option<T>` field) — does 0.1.99 fire, and
      does the applied derive break callers that cannot satisfy the bound?
      SILENT — the class is unreachable through the firing set.
- [x] Probe enum variant selection: manual Default returning a non-first
      variant — is `#[default]` marked on the variant the body returns?
      Apply + compile + value check. Yes — both orderings probed,
      applied-compiles identical.
- [x] Probe non-Default field types: a field constructed by an unknown
      constructor (no `Default` impl on the field's type) — fire or silent?
      If it fires, the applied derive is a compile break (record the class).
      SILENT. Also probed: doc-commented impl (SILENT), tuple struct
      (FIRES — tuple-constructor literals are in the recognized set),
      mixed body (FIRES), rustfmt::skip-above-impl (FIRES; the delete
      span starts at the `impl` keyword — the attr is NOT covered and
      orphans onto the next item), cfg-above-impl (FIRES — the two
      scratch SILENT rows here were CONFOUNDED fixtures; the committed
      probe caught the drift and this class is the screen's one real
      divergence, Research 647 §attributes).
- [x] Dedup grep the corpus for the Default-family rules (`new_without_default`,
      `field_reassign_with_default`, `default_trait_access`,
      `non_canonical_clone_impl`) before any verdict change. Zero
      derivable_impls/default_trait_access rows; the family rules present
      are different lints.
- [x] Record the decision in the research note (647) and the mining queue
      snapshot screening row; update the verification guide only if a NEW
      finding class appears. No new verifier finding class (the
      orphan-attribute class was disproved; doc suppression is upstream's
      own gate) — guide untouched.
- [x] Commit + push; fold the lease on close.
