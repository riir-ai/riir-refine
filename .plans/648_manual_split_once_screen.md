# Plan 648 — Clippy manual_split_once screen
**Status:** Closed 29 December 2026 ICT. [Research 651](../.research/651_manual_split_once.md) found the guard is a HIR/typeck+dataflow conjunction (adjusted-str receiver, Iterator-trait + itertools-path resolution, const-eval nth index, the indirect arm's five structural facts + `!local_used_after_expr`, the correctness-bearing rsplitn component swap) — every hazard class measured silent-upstream/breaks-if-fired; zero default-eco evidence rows. Review-only.
**Lease closed:** glm-flash@amo, 1798556129, original expiry 2026-12-31T14:55:29Z (claim `a7e2eafa`).

- [x] Check existing coverage (zero corpus hits; 0 default-eco evidence rows measured) and the upstream lint source (`methods/str_splitn.rs` at `b940084d7e` — the lint moved into the splitn topical file; guard is a HIR/typeck+dataflow conjunction).
- [x] Replay the suggested edit on the canonical firing shapes (direct nth/skip, `?` arm, indirect multipart, rsplitn with the component-swap field index asserted) and the trust arms (inherent splitn/nth custom type, slice receiver, local next_tuple lookalike, third-usage dataflow, same-name bindings, shadowing, non-const nth arg).
- [x] Record automatic rewrite eligibility, evidence census and queue outcome.
