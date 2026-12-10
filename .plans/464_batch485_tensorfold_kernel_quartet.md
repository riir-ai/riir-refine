# Plan 464 — Batch 485: the tensorfold kernel quartet (slice B of the 11-13 delta-sweep pool)

**Status:** CLOSED — Batch 485 landed `aad37fa4` (2026-12-10T16:5xZ); Research 498 (renumbered 497→498 — origin's Pixel verdict lane allocated 497 first, first-allocation wins); slice A is katgpt-rs-d5@amo's (plan 463), disjoint, yielded per the push-arbiter law.
**Lease closed:** zed-15ebe980@amo, 1796917682, was expires 2026-12-12T16:30Z — discharged by the landing.
**Claimed:** zed-15ebe980@amo, 1796917682, expires 2026-12-12T16:30Z

## Source pool

The staged-unclaimed 11-13 delta sweep (zed-d2d18aff-c2@m3, 2026-11-13T03:3xZ,
snapshot §"STAGED LEADS ADDENDUM — 11-13 delta sweep"): kernel_opt 21 + rust_perf 4 + sec 3,
staging-grade — T0 re-verification at the batch lane binds. Slice A (d5) took the top-k
trio (uzu f271cdf / llamacpp 57d0482 / tensorfold 6a62797e) + tie pair + NaN cluster.
Slice B (THIS batch) = the next-strength rows, all tensorfold — one clone covers the quartet:

| # | pin | law (staged) | category lead |
|---|-----|--------------|---------------|
| R1 | tensorfold `89ee4c89` | route MoE-router wide-row calls onto shared register-tiled fragments past a row threshold; per-logit fma order bit-identical (scalar router ~15% of a cold Qwen3.6-35B-A3B prompt pass on GB10) | dispatch/parallelism |
| R2 | tensorfold `e1da6cb6` | fuse a DeltaNet prompt layer's conv, split, q/k RMS norms, v, new conv state, gate and beta into ONE launch, bit-equal ("same bytes") | fusion |
| R3 | tensorfold `b15794d4` | unpadded skewed-row LDS tile buys bank-group spread (8 readers/8 bank groups → 3 blocks/WGP) at a VGPR cost, depth-gated (skew_k = 8192) | layout/memory-access |
| R4 | tensorfold `7b9bd02e` | dedupe (scale,bias) pairs into a table addressed by u16 index — same two values into the same sums, 10% fewer weight bytes; off by default on non-tensor-unit GPUs | layout/dedup |

Faces owed (on live re-read owners): vllm `a9961c2c` (GDN prefill state
gather/scatter fusion — the same-window third instance; R2's owner or the
fusion family per T1) · llamacpp `5d7d4ae` (lightning-indexer bank conflicts —
R3's owner). The staged GDN corroboration trio (riir-infer prework_fused
DEFAULT-ON + vllm a9961c2c + this R2) is T1's adjudication input: if the
corpus already owns the GDN-prompt-fusion law, R2 lands as a face; T1 decides.

## Tasks

- [x] T0 — clone tensorfold (blobless, shallow-since 2026-10-30) at `.raw/leads485`; re-verify EVERY staged quote verbatim at the 4 row pins (diff-read each commit; body-quote corrections folded here, never at authoring)
- [x] T1 — dedup re-verification at landing HEAD: 3+ vocabularies per law over the kernel_opt corpus (+ the R2-vs-fusion-family and R4-vs-scale-index greps; upstream-state re-check per P113: each row "landed on main" per staging — decision content only, no PR acts)
- [x] T2 — author 4 kernel_opt corpus entries (pattern / bounded fix-space / category / regime conditions / regime-fragile annotations) + ORIGINAL Rust CPU-twin fixtures (four-arm discipline: buggy/fixed/all-safe/tamper; standalone debug AND -O)
- [x] T3 — bench adjudication per rule at authoring: GPU-only laws graded NotBenchable-by-platform honestly, never rigged; a benchable-shaped cell is pre-registered and routed to bmo via `agent-mail rig run` per Plan-337 (amo carries the i697 test load this window)
- [x] T4 — faces on live re-read owners (a9961c2c, 5d7d4ae; any T1-promoted faces)
- [x] T5 — standing gates: fixture gate debug AND -O · `cargo test --lib` (default) · clippy −D ×3 postures · retrieval floors at the DEFAULT posture (`cargo test --lib --features latent_retrieval retrieval_`) · `pins_manifest.py --write` · count web one-landing (health_views + README + AGENTS + .docs/11_domains + corpus mod.rs header + tests pins)
- [x] T6 — research note `.research/497_tensorfold_kernel_quartet.md` + AGENTS count row + snapshot LANDED row (same commit as the corpus landing)
- [x] T7 — verdict gate (gate session ran post-landing; the AGREE/REVISE verdict recorded in the session log) + numbering gate PASSED (0 duplicates, claim lint clean) + dual-allocation resolved (Research 497→498 renumber, first-allocation wins) + teardown (.raw/leads485 + plan target dir)

## Discipline notes

- Yield law: a foreign pushed claim naming Batch 485 / plan 464 / the tensorfold quartet supersedes on fetch — the push is the arbiter.
- If R2 adjudicates to a face at T1, R1/R3/R4 carry the batch (a 3-rule landing is in-family; B482 landed 2).
- NOTHING INVENTED — every quote after the clone; staging-grade rows have no standing until re-verified at the pin.

Session: zed-15ebe980@amo, epoch 1796917682
