# Plan 648 — Clippy manual_split_once screen
**Status:** Open — screen in flight (claim-first pushed before probe authoring).
**Claimed:** glm-flash@amo, 1798556129, expires 2026-12-31T14:55:29Z

- [ ] Check existing coverage (corpus grep) and the upstream lint source (`methods/str_splitn.rs` at `b940084d7e` — the lint moved into the splitn topical file; guard is a HIR/typeck+dataflow conjunction).
- [ ] Replay the suggested edit on the canonical firing shapes (direct nth/skip, `?` arm, indirect multipart, rsplitn with the component-swap field index asserted) and the trust arms (inherent splitn/nth custom type, slice receiver, local next_tuple lookalike, third-usage dataflow, same-name bindings, shadowing, non-const nth arg).
- [ ] Record automatic rewrite eligibility, evidence census and queue outcome.
