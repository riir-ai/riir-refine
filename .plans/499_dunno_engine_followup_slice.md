# Plan 499 — Batch ~523 window: the dunno-engine follow-up slice (the B522 staged atoms)

**Status:** LANDED 2026-12-14 (zed-16b75719@amo) — kernel_opt +2 (`entries_gpu_202`) + the gpu_77 sixth-member face; base corpus `b54b8d48` + count-web `990a1151` (both pushed); full lib 4185/0, clippy -D clean, fixtures b523 16/16 debug AND -O; the T0-GATE prior-coverage stop did NOT fire; S3 demoted to the gpu_77 face.

**Lease closed:** zed-16b75719@amo, epoch 1797234051, was expires 2026-12-16T08:40:00+00:00 — the batch landed same-day; the lease folds with the landing.

Source: lotar/dunno-engine @ `2f7bcb8de6b3625740947993c08d28fb73c8cdc4` (v1.0.2, Apache-2.0 — the SAME pin as Batch ~522 / Plan 498; tip-move check first, re-pin + quote re-verification per row). The three staged atoms (Research 519 landing addendum + entries_gpu_201.rs header, verbatim):

- **S1 — 0054's VMM physical-charge counted-once accounting** (`patches/0054`, the 192 KB shared-kv patch — the atom B522's T0 sampled but did not author) → LANDED as `vmm-usage-counter-charges-physical-not-mappings`.
- **S2 — 0083's fouroversix MAE block-scale selection** (`patches/0083`) → LANDED as `adaptive-block-scale-evaluates-declared-candidates-by-mae`.
- **S3 — metal/0001's exact E4M3FN fp16-bit-placement decode** (`metal/0001`, the 276 KB Metal patch) → **DEMOTED to the count-neutral face on `gpu_77`** (the per-pair specials fallback; the pairing mechanism is the B227 rider's).

Scope law: **kernel_opt ONLY** (all three atoms are GPU-domain: CUDA VMM / CUDA quantizer / Metal dequant). The adaptive-think ladder stays OUT (product class, recorded-not-filed per the B522 verdict's drops). Mixed-batch staging (proxy atoms, sec faces) is NOT in this slice — the B522 T0 sampled the proxy surface and surfaced no new atom beyond the landed R4 trio.

- [ ] T0 re-clone `.raw/dunno-engine` at the pin `2f7bcb8d` (tip-move check; re-pin + quote re-verification per row — the fork-relative-patch-format caveat from Research 519 lifts only with the full-file reads at T0) + read the three atoms' full patch bodies (0054 / 0083 / metal/0001) at THAT T0.
- [ ] T0-GATE (the B402 prior-coverage stop, verdict-condition-3 class): grep every atom's mechanism vocabulary against the mined lineage (`entries_gpu_168/175/178/193/198/201` + the delta-sweep staged rows); **if ≥2 of the 3 atoms are already covered, re-grade the batch FACES-ONLY and author NO rules** — record the outcome in a landing addendum on Research 519.
- [ ] T1 dedup re-verification at landing HEAD, 3+ vocabularies per atom.
- [x] T2 authoring `entries_gpu_202` (S1 `vmm-usage-counter-charges-physical-not-mappings` [MemoryAccess] + S2 `adaptive-block-scale-evaluates-declared-candidates-by-mae` [Compute]); **S3 DEMOTED to the count-neutral face on `gpu_77`** (the per-pair specials fallback — the pairing mechanism IS the B227 rider's; the exhaustiveness half is new) — the T0 prior-coverage adjudication, disclosed on the entries file header.
- [x] T3 fixtures `b523_fixtures.rs` 16/16 standalone-compiled AND executed (debug AND -O, zero warnings; the gate caught TWO authoring defects en route: the round-trip ladder mapping — the e2m1 ladder is not linear in half-steps, rebuilt nearest-rung; the warp-quad reduce stand-in — the xor-tree total is per-WARP, never per-lane ×4, rebuilt as the faithful warp model with one uniform select). **T0-GATE recorded: the ≥2-of-3 prior-coverage stop did NOT fire** (S1/S2 zero owners at claim HEAD; S3 largely covered by the gpu_77 family → the face).
- [x] T4 gates: kernel lib **596/0** at the domain filter, **full lib 4185/0**, clippy `-D` clean (the doc-lazy-continuation class repaired in-rule — no doc line starts with a list marker), fmt clean, numbering PASS (the 499 bump rode the claim commit), dual 0/0/0, pins_manifest agree (kernel_opt 1229→1231), count web one-landing (mod.rs category rows [vmm→MemoryAccess, MAE→Compute], tests.rs Compute 147/MemoryAccess 235, router total 1231, health_views line+tree 2275→2277, AGENTS/README/.docs heads). G1 census (range 1..=202 + per_file_entries + len pin 203) rode the base commit b54b8d48. **LANDED AS TWO COMMITS**: the base corpus `b54b8d48` (pushed first, its own push won the race) + the count-web `990a1151` (the amended-rewrite refused non-fast-forward — the shared-branch law holds, never rewrite pushed history; the delta landed on top).
- [x] T5 records: Research 519 landing addendum (this T-row carries the slice outcome); queue-snapshot LANDING row below; count web complete.
- [x] T6 lease fold + teardown (`.raw/dunno-engine` removed; `/tmp/b523-target` + `/tmp/b523_f_*` removed).

Gates posture (the Plan-337 discipline at the managed-job boundary — B521 precedent, this box): zero-cargo until gates — amo carries the i1316 T4 latency-gated gate + two queued exclusives; T0+authoring read/write-only; cargo gates route `agent-mail rig run --shared --est` (queue-behind).

Session: zed-16b75719@amo, epoch 1797234051.
