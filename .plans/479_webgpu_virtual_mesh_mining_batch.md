# Plan 479 — webgpu-virtual-mesh mining batch (kernel_opt WGSL @compute family + rust_perf faces)

**Status:** open — verdict `YES B+ corpus` (Research 507, verdict gate session `fb2a7428-ef9b-4a08-94de-0eb42ba1a37b` r1 REVISE folded → r2 AGREE). Yield estimate 4–7 rules + 4–6 faces, leaning low-end; the kernel_opt WGSL family is where the count comes from.
**Claimed:** katgpt-rs-2b@amo (webgpu-virtual-mesh mining lane), 1797078363, expires 2026-12-14T12:26:03+00:00


**Source:** github.com/ericflo/webgpu-virtual-mesh @ `563e2b04bdfeeb52ebbcc7da6d061f2a433a4167` (Apache-2.0). Research note: `.research/507_webgpu_virtual_mesh_distill.md`.

- [ ] T0 — re-clone at the pinned sha (`.raw/webgpu-virtual-mesh`, shallow), record HEAD == pin; re-verify EVERY table quote at the pin before entry authoring (the note's quotes were lane-read at the same sha; bind at authoring). Nominal batch number: next after the queue head.
- [ ] T1 — dedup re-verification at AUTHORING HEAD (never this filing's HEAD), 3+ vocabularies, greps actually run + hits read:
  - kernel_opt: `occlusion|hiz|hi_z|ping.pong|popcount|meshlet|hilbert|morton|indirect|draw_arg|uniform_load|workgroup_barrier|mip|cascade|sphere|backface|tile.*resolve|visibility`
  - rust_perf (widened, the verdict-r1 term set): `meshlet|morton|simplif|meshopt|cluster.?lod|hilbert|epoch|generation|stamp|packed|arena|coalesc|lru|ghost|residency|admission|evict|staging|dirty|range|feedback|gap`
  - shader_perf + sec scopes for candidates 12–14; `painter-occlusion-truncate-front-most` (entries_139) re-checked not-overlapping.
  - Named owners to adjudicate against: B474 admission trio, B463 copy-plan, entries_05 gap reads, B458 meshoptimizer family (entries_126 — the Hilbert/seam hosts), gpu_187 B493 scan-rank, gpu_02/gpu_04/gpu_193 uniform family, B416/B431 sort/packed-key kinship.
- [ ] T2 — authoring, ORIGINAL fixtures (never pasted source):
  - kernel_opt `entries_gpu_<next>`: candidates 1–6 (ping-pong Hi-Z rescue, single-atomic mask compaction, stage-0 header prefetch, hot/cold single-buffer split, firstInstance bucketing, tangent-sphere /3-mip) — face-or-rule re-adjudicated at authoring; each carries its adjacent-distinct kinship + NotBenchable-by-platform + P113 (all decision content, upstream surface empty).
  - rust_perf: candidates 9–11 (admission planner FACE on the B474 host unless the dead-subtree-peel delta grades a rule; camera-epoch anti-ping-pong; feedback ring), 7–8 (static-codebook rANS4, Hilbert slices — 8 FACE-or-rule on the B458 host), faces per the Research 507 pool.
  - shader_perf: candidates 12–13 if the fragment-stage shapes grade; sec glance: candidate 14 as a suggest-only sec note or drop with reason.
- [ ] T3 — fixtures standalone-compiled AND executed debug AND -O; falsifier arms per rule (e.g. reversed/naive arms for the compaction prefix math, uniform-size bucket collapse, static-vs-adaptive codec crossover).
- [ ] T4 — standing gates: lib ×3 postures, clippy -D ×3, retrieval floors, `pins_manifest.py --write` (count web: AGENTS + README + .docs + health_views + router + tests chains), and **the G1 corpus census must include the new entries file** — bump `expected_corpus_files`/`per_file_entries`/the cover-all pin + store re-emit in the same commit (the Issue-260 class: both lists blind together).
- [ ] T5 — Research 507 → LANDED row; AGENTS/queue-snapshot LANDED line; count web one-landing; verdict gate on the landing (Protocol A re-check incl. P113 at the authoring pin).
- [ ] T6 — numbering gates (`numbering_gate.py`, dual_allocation re-run post-rebase) + teardown: `.raw/webgpu-virtual-mesh` + /tmp scratch at the landing commit.
