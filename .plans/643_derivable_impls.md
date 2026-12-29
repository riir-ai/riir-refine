# Plan 643 — Clippy derivable_impls

**Status:** Open — standing verdict B185/B228 "structural DEFER, no new
evidence" (2026-10-13, clippy 0.1.98); the pinned toolchain has since moved
to 0.1.99 (b940084d7e 2026-09-28), the re-derivation trigger. Re-derive the
firing set and suggestion shape at 0.1.99, probe the divergence classes the
DEFER has not yet recorded (generic bound delta, enum `#[default]` variant
selection, non-Default field types), then maintain or amend the verdict.
**Claimed:** glm-flash@amo, 1798548638, expires 2026-12-31T12:50:38Z

- [ ] Dump the 0.1.99 diagnostic (group, applicability class, suggestion
      shape — impl-header span, derive-attribute text) on the canonical
      manual-Default fixture.
- [ ] Probe the equivalence gate: a manual Default returning non-derive-equal
      field values must NOT fire (the behavior-preservation premise).
- [ ] Probe the generic bound delta: a manual `impl<T> Default` whose body
      needs no `T: Default` (e.g. `Option<T>` field) — does 0.1.99 fire, and
      does the applied derive break callers that cannot satisfy the bound?
- [ ] Probe enum variant selection: manual Default returning a non-first
      variant — is `#[default]` marked on the variant the body returns?
      Apply + compile + value check.
- [ ] Probe non-Default field types: a field constructed by an unknown
      constructor (no `Default` impl on the field's type) — fire or silent?
      If it fires, the applied derive is a compile break (record the class).
- [ ] Dedup grep the corpus for the Default-family rules (`new_without_default`,
      `field_reassign_with_default`, `default_trait_access`,
      `non_canonical_clone_impl`) before any verdict change.
- [ ] Record the decision in the research note (646) and the mining queue
      snapshot screening row; update the verification guide only if a NEW
      finding class appears.
- [ ] Commit + push; fold the lease on close.
