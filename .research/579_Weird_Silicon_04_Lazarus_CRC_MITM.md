# 579 — weird-silicon `04-lazarus-crc`: GF(2) CRC32 meet-in-the-middle code resurrection

**Status:** LANDED — Batch 560 (`entries_193`, riir-refine; the landing commit is the record; the pre-registered Plan 574 outcome gate PASSED at the counted cell — 4,194,304 enum byte-passes vs 128 MITM = 32,768× at the fixture scale, solution sets bit-identical, the forced CRC-collision arm `sha_checks == 2`, both postures 5/5 zero warnings; the count-neutral GF(2) delta-shift FACE folded into `entries_147`'s context_notes, compose-never-merge; delegated-owner gate session `62f397f3-f59a-4212-aed3-077759f49a35` r1 REVISE → r2 AGREE, 2026-12-20 — both conditions discharged: `.raw/weird-silicon` teardown left to Plan 559's T7 (this lane never touched the clone), the 561 status-line routing mailed to the 559 holder + boss lane at landing)

> **Source:** `github.com/alesha-pro/weird-silicon`, scoped to `04-lazarus-crc/` — PIN `063d4e43b0018a066648b13bc0c42a55a02f220c` (single squashed commit "Initial release: 5 weird-silicon AI experiments + TEX-KAN postmortem" — the SAME pin as both prior weird-silicon verdicts; every surface of this repo shares it; MIT in-tree at the repo root). ~721 lines: `join.cpp` (70, the C++17 GF(2) CRC32 shift-basis + chained MITM hash-join solver), `core.py` (57, ctypes wrapper + boundary re-verification), `engine.py` (92, exact-length-constrained FIM beam search + dictionary baseline), `test_join.py` (49), `stress.py` (32), `fixtures.py` (202), `verify.py`/`replay.py`/`context.py`/`lazarus-crc` CLI + `proof/` (self-contained wheel proof) — all read in full this session; `benchmark.json` (117 KiB records) skimmed. Same author lineage as the distilled maya-inkling (Batch 379/380/511), llm.asm (Batch 436), 03-lop3-net (Research 561), 02-pte-tuning (riir-infer Research 063).
> **Date:** 2026-12-20
> **Related Research:** riir-refine 561 (weird-silicon `03-lop3-net` — the same-repo third surface), riir-infer 063 (`02-pte-tuning` — the second), riir-infer 025 (**the Microsoft Lazarus backdoor paper — UNRELATED, see §Name collisions**), Batch 483 `bitwise-crc-loop-to-nibble-table` (the CRC family's existing member)
> **Classification:** Public

## ⛔ Name collisions (grep-conflation hazards — recorded here AND in the rule doc comment)

1. **"Lazarus"** — `04-lazarus-crc` is the author's own *code-resurrection* naming (recovering "dead" bytes from surviving checksums). It is UNRELATED to the Microsoft Lazarus dormant-neuron weight-backdoor paper distilled at `../riir-infer/.research/025_Lazarus_Dormant_Neuron_Weight_Backdoor_Detection.md`. A future workspace grep for "Lazarus" hits both records — this line is the disambiguator (the rosetta precedent: workspace rosetta holders read as collisions on any future rosetta grep).
2. **"MITM"** — the workspace's every existing "MITM" hit is the SECURITY sense (CPI MITM `prod_l4_cpi_mitm`, network MITM threat-model rows, the ARTEX MITM CA proxy drop). The algorithm here is the *search* sense (meet-in-the-middle). **The corpus rule spells "meet-in-the-middle", never the acronym**, so retrieval cannot confuse the two senses; the acronym appears in prose only beside the spelled-out form.

## TL;DR

Given a file with **four known-position, known-length zeroed holes** (1–24 B each) whose **full-file CRC32 and SHA-256 survive**: a Qwen2.5-Coder-1.5B exact-length-constrained FIM beam search emits 256 printable-ASCII candidates per hole (256⁴ = 4.29 B joint combinations); each candidate's CRC delta over its own hole is made suffix-position-independent by XOR-decomposing a precomputed basis of 32 `crc32_combine(1<<b, 0, suffix)` vectors per hole; holes 0+1 half-space XOR deltas go into a chained hash table (65,536 entries), holes 2+3 are probed against `goal ^ delta2 ^ delta3` — **never enumerating the product space** (2.04 ms native search vs enumeration's infeasibility); every CRC hit is confirmed by full-file CRC + SHA-256 before emission. Measured on 14 self-authored modules: 12/14 primary-expression recovery (dictionary baseline 3/14, FIM top-1-only 5/14), 9/14 random spans; 12/12 injected positives + 12/12 missing-candidate negatives on the synthetic stress harness. All numbers author-reported single-source — provenance, never bars.

The distillable atom is **not** the FIM half (torch/Python, no fleet consumer — refine fixers are rule-based, the L4 generative fallback is decline-posture by design). It is the **search algebra**: a composable-target search that splits a product enumeration into a meet-in-the-middle hash join over cancellable per-axis deltas, with cryptographic confirmation of every cheap-checksum hit.

## Mechanism (what the code actually does)

1. **Affine cancellation at fixed length** (`join.cpp`): `local = crc32(candidate) ^ crc32(zeros_of_the_hole)` — XORing out the zero-filled hole's CRC removes the affine offset, so the candidate's contribution to the file CRC is a pure XOR delta independent of *what* sits in the hole.
2. **GF(2) delta shift across the suffix** (`join.cpp`): a delta in hole h moves to a full-file delta via 32 precomputed basis vectors `basis[b] = crc32_combine(1<<b, 0, n - off[h] - len[h])` — the candidate's shifted delta is the XOR of the basis rows selected by its set bits (`while(local){shifted ^= basis[ctz(local)]; local &= local-1;}`). This is the enabling atom: per-candidate cost collapses from a full-file CRC to a hole-local CRC + ≤32 XORs.
3. **Meet-in-the-middle join** (`join.cpp`): `delta0[i] ^ delta1[j]` for all i,j builds a chained hash table (power-of-two buckets, `k^(k>>16)` hash, collision chains); the probe side walks `goal ^ delta2[a] ^ delta3[b]` against it. Total work 2·|P|² instead of |P|⁴.
4. **Cryptographic confirmation** (`join.cpp` + `core.py`): every hash-table key match is a *candidate*, not an answer — the full file is reassembled, full-file CRC32 re-checked (catching chain-walk key-equality on a 32-bit collision), then SHA-256 compared against the surviving digest; only a both-checks-pass hit is emitted. The Python boundary re-verifies both checksums again after reconstruction (defense in depth at the trust boundary, never a silent accept). CRC is a filter; SHA-256 is the verdict — integrity, never authenticity (their own honest-scope line).

## Verdict per axis (delegated-owner gate, 2 rounds)

- **Corpus: MARGINAL C+ — CONDITIONAL.** One rule staged: `composable-target-search-meets-in-middle-hash-join` (rust_perf, search/complexity) with the GF(2) delta-shift as its enabling atom folded in-rule. **BENCHABLE-shaped** — all four GOAT criteria pass on a synthetic fixture: (1) op-count axis is expressible (enumeration arm = |P|^k full-file CRC byte-passes vs MITM arm = 2·|P|^(k/2) hole-local CRCs + basis precompute + probes); (2) exact semantics — integer CRC/XOR, bit-identical solutions vs brute force, trivially exactable; (3) magnitude — |P|^(k−2) (32,768× at the source's 256-wide pools; ~128× at bench-scale |P|=16); (4) deterministic. **The pre-registered outcome gate (Plan 574, before any corpus edit): the GOAT cell must show the operation-count win with exact CRC parity (including duplicate-key collision arms); on failure the grade drops to MARGINAL C− RECORD-ONLY (rules demote, no corpus edit) — never to face-only.** Home-firing is honestly ~zero (no fleet code enumerates product spaces under checksum targets) — disclosed per the B483 weak-home-firing precedent; the C+ rests entirely on the cell.
- **Second candidate — face-or-rule decision front-loaded at the batch lane:** `checksum-delta-shift-across-fixed-suffix-gf2-basis` on `bitwise-crc-loop-to-nibble-table` (Batch 483, `entries_147.rs`) — THAT rule owns the CRC *computation-speed* axis (loop → nibble table); THIS owns the *delta-algebra* axis (a delta composes across an arbitrary fixed suffix via 32 per-bit basis rows, so per-candidate whole-file re-hashing collapses to hole-local CRC + ≤32 XORs). Adjacent-distinct; the cell harness posture is REUSED from `examples/b483_flint_crc_cell.rs` (verified present) rather than a second CRC fixture.
- **Lane-intel: NONE.** No league lane maps — a forensic/recovery tool, not inference perf; the FIM search is THEIR inference workload on an RTX 3090 (provenance only).
- **Product-coverage: NONE-major.** The CRC family (one member, B483) deepens by one candidate; no famous-lib family seeded.
- **Procedure: NO.** The recovery procedure (corrupted file + surviving checksums → FIM + join) is niche; no standing fleet trigger; a skill would restate this note.
- **UPSTREAM state (P113):** every candidate is the source's own landed decision (the solver IS the product) — decision content, outbound-PR lane empty by construction.
- **Yield: 1 rule + 1 face-or-second-rule after ~50% falsification** — the cell decides.

## The cancellable boundary (load-bearing, negatively tested)

The rule applies **only where the combining operation is cancellable** — every partial value has an inverse, so a target can be rewritten as a complement: **XOR over GF(2)** (every value its own inverse) and **modular addition** (every value invertible). A Plan 574 negative fixture arms a NON-invertible combine (max, and OR) under the same target-search shape and must show the rule **declining to fire** — pinned so the rule text cannot quietly widen to "any associative op" later. Associativity alone is not enough; cancellability is what makes the half-space join well-defined.

## Dedup evidence (greps this session)

- `\bmitm\b|meet.in.the.middle|birthday.?paradox|half.?space.?join|delta.?join` over `src/domains/**` → **zero matches** (a first-pass looser grep produced only regex substring artifacts; re-run with exact tokens, clean).
- Workspace `.md` MITM hits: all security-sense (see §Name collisions).
- Cousins considered and rejected as killers: **B483 `bitwise-crc-loop-to-nibble-table`** (computation-speed axis, not search algebra — adjacent-distinct, face target); **B431 kumo pair** (`order-preserving-packed-sort-key` range search, `k-of-n-sample-sorted-jump-skip` — ordering/sampling reduction, not algebraic cancellation + hash join); **`verify-once-at-trust-boundary`** (verification-redundancy axis — the CRC→SHA two-tier gate is a positive instance of cheap-filter-before-expensive-verify, recorded never landed); **B502 `placement-scan-collision-jump`** (skip-distance pricing in placement scans — different search structure entirely).

## Test methodology — POSITIVE INSTANCES, recorded never landed

The source's harness independently arrives at the house four-arm discipline: 80 exhaustive unequal-pool tests run with **BOTH a correct and a deliberately-wrong SHA arm** (proving a wrong digest returns "no reconstruction" cleanly rather than emitting a CRC-collision file), 12/12 missing-candidate negatives, a **forced duplicate-key CRC32 collision** test (`sha_checks == 2` — both chain hits cryptographically checked), empty-pool refusals, and a self-contained `proof/` wheel replay (`cmp = 0`). Verification two-tier: CRC as filter, SHA-256 as verdict, boundary re-check after reconstruction. All record-only.

## What deliberately does NOT transfer

- **The FIM beam search** (`engine.py`): Qwen2.5-Coder-1.5B, torch/CUDA, KV-cache-reordered beam with per-step top-8192 over (parent, token) pairs, exact-length mask (`sizes > remain`). No fleet consumer — refine's fixers are rule-based/draft-model, not generative; the L4 fallback seam is decline-posture; reflex serving is modelless decision wire. Record-only.
- **The 14-module benchmark**: self-authored fixtures, single source, RTX 3090 — provenance never bars.
- **The recovery posture itself**: our stack's damaged-artifact posture is refuse-loud-and-replace (torn-tail trim B414, untrusted-download-verify B345, mmap-load-refuses-truncation B447, index-cache refuse-and-rebuild). Resurrection has no consumer by posture — the rule stages because the *search algebra* is decision content, not because we recover files.

## Family rows (the self-evolve product aim, one line each)

- **riir-refine (this repo):** the rule + face — the deliverable above.
- **riir-rethink / riir-instinct / riir-reflex:** NOT-TRANSFERABLE — decision-serving surfaces (ESC lanes, serve edges, abstention) consume no checksum-target search; the two-tier CRC→SHA gate is already house posture at every trust boundary.
- **Game runtime (riir-ai):** NOT-TRANSFERABLE — ECS hot paths and sync boundaries need raw/latent discipline, not search algebra; the 20 Hz budget has no product-space enumeration.
- **riir-train (Path 0.5):** N/A — commodity training only (the FIM half is off-the-shelf Qwen inference), no plan.

## Weird-silicon family stacking (the owner's standing structure — one pinned clone, per-surface verdicts)

All five surfaces share PIN `063d4e43b0018a066648b13bc0c42a55a02f220c`; **one pinned clone covers everything**; each numbered subdir gets its OWN verdict; new subdirs → verdict at the standing pin. Lease/landing states re-read at origin before any map row is written (this note's round-1 lesson — the first draft quoted a stale local row).

| Surface | Verdict | Where |
|---|---|---|
| `01-silicon-bframe` (neural nets inside H.264 decoders) | **UNMINED** — staged future-distill candidate | — |
| `02-pte-tuning` (page-table-remap adapters) | MARGINAL C− corpus / lane-intel MEDIUM-HIGH; 0 rules, 1 optional ane face | riir-infer `.research/063` (verdict session `69325bf3` r2 AGREE) |
| `03-lop3-net` (LOP3.LUT-compiled gate networks) | MARGINAL C+ corpus (2 rules + 1 face); **Batch 557 landing IN FLIGHT** — corpus registered (`7e6fbc54b`), T3 falsifier NOT fired (`898cb06b2`, R1 survives 2.9× at -O), T4–T8 pending under Plan 559's expired lease (zed-b559-lop3@4090, exp 2026-12-20T04:45Z — claimable per the lease law, NOT by this lane) | `.research/561` + `.plans/559`; verdict session `13e91c04` r2 AGREE |
| `04-lazarus-crc` (GF(2) CRC32 meet-in-the-middle resurrection) | **THIS NOTE** — MARGINAL C+ conditional on the Plan 574 cell | `.research/579` + `.plans/574` |
| `05-codec-puppet` (7.4 kbps zero-client-AI talking heads) | **UNMINED** — staged future-distill candidate | — |

**Open routing note (owned by the 559 lineage, not this lane):** `.research/561`'s on-disk Status line reads "LANDED — Batch 557 ... the landing commit is the record", but no Batch-557 landing commit exists on any branch at origin tip `75d8ff2f` (verified this session: `git log --all --grep "Batch 557"` shows only the landing-prep commit `7e6fbc54b`; Plan 559's T4–T8 are still `- [ ]`). The line is premature until 559's T6 lands. Routed via agent-mail to the 559 lane at this note's recording commit; do not inherit the claim.

## Verdict gate record

Delegated-owner negotiation, `request_verdict` session `62f397f3-f59a-4212-aed3-077759f49a35`, 2026-12-20: **round 1 REVISE** — four corrections, all applied with evidence: (1) the 03-lop3 family row was stale (quoted the session-local snapshot's premature LANDED row; corrected to IN FLIGHT against fresh origin reads); (2) the conditional downgrade pre-committed (cell failure → C− record-only, never face-only; B483 harness reuse); (3) the cancellable boundary negatively tested (max/OR decline fixture); (4) the two name collisions recorded in two places each (this note + the rule doc comment). **Round 2 AGREE** with two non-blocking conditions carried into the recording: (a) `.raw/weird-silicon` teardown belongs to Plan 559's T7 — this lane leaves the clone in place and hands removal to 559 (never delete work another lane still owns, even past its lease); (b) the 561 Status-line routing above.

## Recording

Research note (this file) + `.plans/574_weird_silicon_04_lazarus_crc_mitm_batch.md` (staged plan-first UNCLAIMED; the claim rides the authoring lane's allocation commit) + the queue-snapshot STAGED DISTILL row carrying the family map — same session, `docs:` on `develop`, highwaters bumped in the same commit (.research 578→579, .plans 573→574), `dual_allocation_gate` run before push. **Teardown: NONE by this lane** — `.raw/weird-silicon` is Plan 559 T7's removal (still in flight); recorded here so the successor doesn't double-delete. NOTHING INVENTED — every quote read at the pin this session; every corpus claim a live grep this session. Session: zed@m3, epoch 1797612345.
