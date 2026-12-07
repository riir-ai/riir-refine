# Plan 449 — Slint SoftwareRenderer mining batch (staged)

**Status:** STAGED — verdict recorded (Research 483, gate session b1ae9d3f round 2 AGREE); execution waits for a free mining window (one unit per cycle)

- [ ] T0: re-clone `.raw/slint` AT the pin `5be8ace9d017fca5527bf98d444715538b254fc6`; re-verify every Research 483 quote at the pin; read the UNREAD residue (draw_texture_line body, path.rs, target_pixel.rs body, api.rs, fonts.rs, minimal_software_window.rs)
- [ ] T1: dedup re-verification at landing HEAD (the widened dirty-flag grep per convention) — R1 vs the SWAR family (entries_04/29 + gpu_27), F5 vs B426, the faces vs their hosts
- [ ] T2: R1 `swar-byte-scale-lane-mask` entry authoring — fixture ORIGINAL Rust (transcription law); exactness gate mirrors the in-source 256×256 exhaustive test; in-rule adjudications: swar-digit-chunk-parse + ascii-run-swar-block-skip + swar-lane-widened-base3-dp4a-dot (the lane-isolation owner-cousin; Batch-211 native-width law as the regime clause) + simd-u16-div255-shift-add (the SIMD twin, both directions)
- [ ] T3: R1 pre-registered bench per Research 483: PRIMARY = wasm32-unknown-unknown WITHOUT simd128, SWAR (u32 AND u64 word variants) vs the natural per-byte loop, win-or-tie required; runtime + version pinned in the record; aarch64 NEON = disclosed control (Batch-204 prior; a NEON loss expected, never claimed against); demote-on-loss clause armed
- [ ] T4: F5 face on `merge-returning-batch-sorted-into-aged-queue` (count-neutral): the items_valid_until_line O(1) expiry-window skip + the in-place 4-way buffer partition with compact-and-sort fallback; bench-mapping caveat = against B426's merge, never a naive re-sort
- [ ] T5: F1 face on fixed-point-increment-gradient-fill (the step-smaller-by-one rounding clause); F2 evidence line on simd-u16-div255-shift-add; F3 face on premultiplied-reciprocal-lut; F4 const-table face; sampled_sigma annotation
- [ ] T6: R3/R4/R5 suggestion-only entries (NotBenchable grades disclosed)
- [ ] T7: standing gates — fixtures standalone compile+run (debug AND -O), lib + retrieval floors, clippy postures, fmt, count web (AGENTS/README/docs + pins_manifest), score-bench + freeze-table regen (plan 137 T7.5)
- [ ] T8: GOAT cell for R1 at the wasm32 primary posture (load-valid box state disclosed) + the demote/fold adjudication per Research 483's clause
- [ ] T9: docs — AGENTS.md batch line, HISTORY.md ledger row, queue snapshot LANDING row, Research 483 status flip to RECORD; commit+push one unit

Drops (from Research 483, carry to T0b only if re-verified): Shifted::sqrt, ArcEdge coverage, rgb565 blend, simd_dispatch UEFI gate, DirtyRegionAlignment tests.
