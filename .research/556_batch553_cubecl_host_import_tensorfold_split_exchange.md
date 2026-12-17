# 556 — Batch 553: the cubecl host-import family + the tensorfold split-exchange pair

**Status:** LANDED — Batch 553 executed; kernel_opt 1261 → 1264 (+3 rules, +3 count-neutral faces on their owners).

## Source + T0

- tracel-ai/cubecl @ `afd818fe8d618ff53df8c8d3f2ea6325cab1c2b7` (#2506, 2026-12-14T15:44-0500) + `054fef15` (#2370 Vulkan in-place) + `14757234` (Metal HostImport adaptation) + `13da0196` (Metal queued-read completion) + `105c7f2c` (#2516 failed-wait isolation) + `70bd6022` (#2399 Metal ranges) — MIT OR Apache-2.0 (LICENSE-MIT + LICENSE-APACHE at root, workspace `license` field, NOTICE credits Burn origin).
- ashhart/tensorfold @ `0482f0496921b96b88799bcc938892c8648c5cef` (2026-12-17, the split Gumbel-Max) + `eb96eaf33b80310a434f4936124b5c66c6ef7170` (2026-12-16, the packed split-KV exchange) — Apache-2.0 (from 0.6.0; matches the corpus's standing record).
- T0: blobless clones `.raw/b553-{cubecl,tensorfold,wgpu,mlx,llamacpp}` at the 12-17 sweep pins (cubecl `b84bd14f1`, tensorfold `858931301`, wgpu `000877cb4` trunk, mlx `807cf1d88`, llamacpp `b8d32bd4f`) 2026-12-17; all 11 candidate commits verified present; quotes byte-verified at the commit shas by two reader sheets (`.raw/b553-sheet-A.md` the cubecl family + tensorfold pair — ALL staged claims CONFIRMED, ~60 VERIFIED quotes; `.raw/b553-sheet-B.md` the three faces — staged-claim corrections recorded below).

## Staged-claim corrections carried (sheet B)

1. **wgpu 14c19a4** — the deprecated fallback `setFastMathEnabled(false)` DISABLES fast math on older OSes; it never falls back TO fast math (fast math removed on every OS version, only the spelling differs). The mode-CHOICE axis (cubecl `Safe`+`Precise` vs wgpu `Relaxed`) rides the face.
2. **mlx aac30e05** — the retention is PRODUCER-side until the PRODUCER's command buffer completes (NOT consumer-completion-gated); the consumer is ordered by the fence wait. Staged UTC dates were local clocks (+0900/−0800): actual UTCs 11:18Z (mlx) and 23:49Z (llamacpp).
3. **llamacpp e31e681** — the divergence shape: an early `return` for PADDED rows (`i01 >= ne01`) taken by a SUBSET of each work-group (host pads dim 0 to ×64), skipping the work-group barrier — a per-work-item launch-padding predicate, not a data branch.

## Landing

- `entries_gpu_216` ×3 (ALL suggestion-only NotBenchable-by-platform, no GOAT cells — the Batch-136 annotation class):
  - `imported-host-memory-per-word-visibility-contract` (MemoryAccess) — the host-import seat; the contract verbatim "Only per-word visibility is promised…"; the read-only-at-every-seam battery; the capability matrix; the release lifecycle off the retry path. Face-or-rule per sheet A's residue: the read-only-at-every-seam clause landed IN-rule (a candidate split noted, not taken — one seat, one law).
  - `owner-computes-split-selection-exchanges-score-bits` (Parallelism) — the staged "face-or-rule at T0" resolved RULE at authoring on the reader evidence: genuinely NEW vs `decision-bits-identical-across-shards-fixed-order-on-reduced-stats` (entries_gpu_173, B427 — reduced-stats reconciliation vs owner-computed selection) and vs gpu_142 (output-row copy exchange vs reduction-axis selection exchange). The GPU↔CPU transcendental-parity leg carried as a REGIME CONDITION (cross-rank determinism alone is provable from the mechanism).
  - `selection-agrees-before-packed-exchange` (Parallelism) — the staged "face on B427-R4" resolved RULE at authoring: the nearest kin (B427 decide-once, epoch-guarded-selection-identity) compose but the packed-place/lens divergence hazard + the transport asymmetry (in-process typed refusal vs RoCE silent corruption, the production `<｜begin▁of▁sentence｜>` witness) is its own law.
- Faces ×3 count-neutral on their OWNERS: gpu_03 `fast-math-contraction-behind-feature-flag` ← wgpu 14c19a4 (third engine instance; loop-closer for the cubecl B504 face's premise; NEW clause: the adapter-capability census); gpu_63 `cross-queue-output-retention-until-completion` ← mlx aac30e05 (the OUTPUT-buffer pole + the object-lifetime motive; compose gpu_171 + gpu_14); gpu_07 `smem-slot-role-reversal-needs-barrier` ← llamacpp e31e681 (the keep-alive pole; second OpenCL instance; the fixture-population corollary + the fragile-uniformity note on the `expert_id == -1` return).
- Categories: MemoryAccess 247→248, Parallelism 108→110 (both the KERNEL_CATEGORIES headers + the Plan-003 table).
- Fixtures `b553_fixtures.rs` 15/15 standalone rustc debug AND `-C opt-level=3`, zero warnings (the gate caught 2 model defects en route: the per-owner lens split vs the total-equal trap — the total can agree while the split diverges, which IS the silent-corruption point; the near-tie flip needs the LOWER id on the LOWER score for the collapse to flip the winner).
- Gates: lib kernel_opt 597/0; default lib; clippy −D ×3 postures; fmt (bare rustfmt per touched file); pins_manifest --write (1264); retrieval floors; count web one-landing (tests chains ×5, health_views ×2, router total, goat_g1 census 217, mod.rs, batch29 concept assert updated with the face text per the B504/B528 convention, AGENTS + README + .docs).

## Residue recorded (not landed)

- The release-pending/wait-and-retry shape has THREE agreeing backend implementations in cubecl (wgpu storage, Metal storage, server HostImporter) — the law is named in-rule; the DRY note stays upstream's.
- Silent gumbel symbol fallback in tensorfold's kernels.zig (bare `else |_| {}` — no disclosure row; the corpus's probe-unknown-tri-state family reads this as a gap — upstream decision content, never a PR).
- Two offset conventions over one scratch (gumbel pscore/pid vs stats pmax/psum) — verified consistent at the pin; a coupling hazard note.
- The `expert_id == -1` early return preceding the barrier in all 10 llamacpp kernels — legal only via the local-dim-2 = 1 launch invariant; carried as the gpu_07 face's fragile-uniformity clause.

Session: zed-603f8a10@m3 (claim epoch 1797606600), Batch 553, 2026-12-17.
