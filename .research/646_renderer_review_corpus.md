# 646 — Renderer allocation and bloom review
**Status:** Review examples for [Plan 641](../.plans/641_renderer_review_corpus.md). No automatic rewrite or benchmark claim.

The original tactics review found two staging costs in the client extraction
path (`gpu_render.rs`, see seal-tactics change `5b2be2e`). A fresh collection
converts draw instances, and a second vector receives a lighting grid copy.
The generic `reuse-allocation-clear` and `bounded-batch-buffer-pool` examples
leave two questions open. Who owns the packet during rendering? Which
inputs identify a valid lighting snapshot?

In riir-retro at `bad6d5b665cc266e55c12c3cebcd3058d2c03315`,
`crates/retro-gpu/src/lib.rs` sets five mip levels. The Gaussian branch
issues horizontal and vertical draws at each level. The alternative issues
one Kawase downsample per level. Ten and five count those draws only.
Composite, reconstruction, scene and presentation draws require a separate
count. A scene instance batch alone cannot establish total frame cost.

The three entries in `entries_225.rs` teach review questions. Syntax alone
cannot establish frame frequency, ownership return, solve invalidation,
visual parity or GPU time. Retain a clear fallback when revisions are
unreliable. Before changing bloom, compare matched captures and GPU timings.

The corpus tests execute the shipped examples on shrinking and empty packets,
old and invalidated snapshots, invalid grid bounds, and 0, 1, 5 and 8 levels.
They check top-three ranking on short unseen snippets and require the fix
dispatcher to decline both sides. Retrieval is sensitive to surrounding code.
