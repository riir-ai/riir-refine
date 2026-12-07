# Plan 449 — Slint SoftwareRenderer mining batch (staged)

**Status:** LANDED 2026-12-08 (Batch 471; T0-T9 executed this session; rust_perf 562→566; Bench 177 the wasm32 primary record; commit lands with this edit)

- [x] T0: re-clone `.raw/slint` AT the pin `5be8ace9d017fca5527bf98d444715538b254fc6`; re-verify every Research 483 quote at the pin; read the UNREAD residue (draw_texture_line body, path.rs, target_pixel.rs body, api.rs, fonts.rs, minimal_software_window.rs)
- [x] T1: dedup re-verification at landing HEAD (the widened dirty-flag grep per convention) — R1 vs the SWAR family (entries_04/29 + gpu_27), F5 vs B426, the faces vs their hosts
- [x] T2: R1 `swar-byte-scale-lane-mask` entry authoring — fixture ORIGINAL Rust (transcription law); exactness gate mirrors the in-source 256×256 exhaustive test; in-rule adjudications: swar-digit-chunk-parse + ascii-run-swar-block-skip + swar-lane-widened-base3-dp4a-dot (the lane-isolation owner-cousin; Batch-211 native-width law as the regime clause) + simd-u16-div255-shift-add (the SIMD twin, both directions)
- [x] T3: R1 pre-registered bench per Research 483: PRIMARY = wasm32-unknown-unknown WITHOUT simd128, SWAR (u32 AND u64 word variants) vs the natural per-byte loop, win-or-tie required; runtime + version pinned in the record; aarch64 NEON = disclosed control (Batch-204 prior; a NEON loss expected, never claimed against); demote-on-loss clause armed
- [x] T4: F5 face on `merge-returning-batch-sorted-into-aged-queue` (count-neutral): the items_valid_until_line O(1) expiry-window skip + the in-place 4-way buffer partition with compact-and-sort fallback; bench-mapping caveat = against B426's merge, never a naive re-sort
- [x] T5: F1 face on fixed-point-increment-gradient-fill (the step-smaller-by-one rounding clause); F2 evidence line on simd-u16-div255-shift-add; F3 face on premultiplied-reciprocal-lut; F4 const-table face; sampled_sigma annotation
- [x] T6: R3/R4/R5 suggestion-only entries (NotBenchable grades disclosed)
- [x] T7: standing gates — fixtures standalone compile+run (debug AND -O), lib + retrieval floors, clippy postures, fmt, count web (AGENTS/README/docs + pins_manifest), score-bench + freeze-table regen (plan 137 T7.5)
- [x] T8: GOAT cell for R1 at the wasm32 primary posture (load-valid box state disclosed) + the demote/fold adjudication per Research 483's clause
- [x] T9: docs — AGENTS.md batch line, HISTORY.md ledger row, queue snapshot LANDING row, Research 483 status flip to RECORD; commit+push one unit

Drops (from Research 483, carry to T0b only if re-verified): Shifted::sqrt, ArcEdge coverage, rgb565 blend, simd_dispatch UEFI gate, DirtyRegionAlignment tests.


## Execution record (2026-12-08, this session)

- T0 done: clone at pin, tip == pin EXACT; all Research 483 quotes re-verified first-hand; UNREAD residue read — the tiled-repeat run loop (draw_texture_line tile_len/remainder/acc_err) examined and DROPPED (Bresenham-textbook incremental error stepping, recorded in the entries_139 module doc); the rest is glue/trait surfaces.
- T1 done: R1 owners confirmed (entries_04/29 + gpu_27 — none owns uniform per-byte scale); F5's expiry-window + partition unowned (entries_115 is a different skip axis); R3/R4/R5 zero owners; **the F4 host CORRECTED at T1: no `const-fold-loop-bound` rule exists — the const-eval family owner is `precompute-table` (entries_01)**.
- **T3/T8 executed BEFORE authoring (the demote clause informs the grade): the wasm32-no-simd128 primary WON — corrected-u64 SWAR 0.333x vs the per-byte baseline (wasmtime 45.0.1, rustc 1.99.0, simd128 absent verified), verdict-stable x3; the aarch64 control lost 1.68-1.77x as pre-registered. The clause did NOT fire; R1 stands B. Bench 177.**
- T2 done with the batch's headline finding: the SOURCE FORM carries a cross-lane carry corner (div+add wrap x neighbor garbage-high-byte-255) their uniform exhaustive test is structurally blind to (corner products unreachable at x,f <= 255); 22,804/2M native tuples diverge; the ONE-MASK corrected form (mask after >>8) is exact everywhere and is what the rule carries. Grade mechanics: bench_spec None + validator-axis NotBenchable-by-platform (the dial9/419 class) while BENCHABLE at the recorded primary — a native spec would price the control, never the falsifier.
- T4/T5 done: F5 on entries_109; F1 on entries_137; F2 + F3 on entries_138; F4 on entries_01 (the T1-corrected host); the sampled_sigma annotation recorded in the entries_139 module doc.
- T6 done: R3/R4/R5 landed suggestion-only.
- T7 done: fixtures 7/7 standalone debug AND -O; default lib 4097/0; rust_perf_bench lib 4133/0; clippy -D x2 postures clean; retrieval floors 30/0 HELD no re-pin; pins_manifest --write (562->566, notbenchable 396->400); count web one-landing (AGENTS + README + .docs/11_domains + health_views + the tests chains); fmt gate PASS; score-bench appended. **Freeze-table regen NOT owed — the freeze atoms() factory reads build_seed_corpus() (clippy_lints); zero clippy_lints delta.**
- T8 done: see T3/T8 above — the demote/fold adjudication: NOT triggered.
- T9 done: Research 483 -> RECORD; queue snapshot LANDING row; bench record 177 allocated (highwater 176->177); AGENTS/HISTORY ledger rows; this file closed.
