# 573 — Batch 559: the 12-17 sweep's remaining rust_perf rows (allocator + idle-warm + residency cap)

**Status:** CLOSED — LANDED 2026-12-20 (Batch 559: 2 rules `entries_192` + 2 count-neutral faces gpu_91/gpu_98; rust_perf 720 → 722; Research 582).
**Lease closed:** claude-da702a82@amo, epoch=1797700781, was expires=2026-12-21T17:19:41+00:00

Source: the 12-17 delta sweep's rust_perf pool residue (`.distill/001` STAGED LEADS ADDENDUM;
Research 557 + 566 "remaining rust_perf rows"): uzu `ce09ce3` TLSF block allocator, llamacpp
`f48d38c` zero-size free-list blocks, tensorfold `e70cacde` interruptible idle warm turns,
tensorfold `ecb85050` opt-in host-residency byte cap, uzu `59e2a0a` silicon-keyed MoE workers.

Pre-registered bars: GOAT axis EMPTY by construction (decision content; suggestion-only,
`bench_spec: None` — the Batch-136 annotation class). Yield target 2–4 rules + faces after
falsification; a staged row that dedups onto an owner lands as a count-neutral FACE or THIN-drops
with the reason recorded. Builds route through `agent-mail rig run --shared` while an amo
Exclusive ISO cell runs (no bare cargo on a poisoned box).

- [x] T0 — blobless clones at the lead commits (`.raw/b559-*`); body read per lead; reader sheet.
- [x] T1 — dedup at 3+ vocabularies over rust_perf + kernel_opt (allocator/free-list/TLSF, idle/warm/yield, residency/byte-cap, worker-count/silicon table); owner per lead.
- [x] T2 — adjudicate RULE / FACE / THIN per lead; record in Research 582.
- [x] T3 — corpus entries (new `entries_192` for rules; faces on owners) + original fixtures (standalone rustc debug AND -O, zero warnings).
- [x] T4 — count web (pins_manifest --write, tests pins, health_views, README/AGENTS/.docs) + gates (lib default + rust_perf_bench, clippy -D ×3 postures, fmt, retrieval floors, G1 census).
- [x] T5 — LANDED rows (queue snapshot + Research 582), lease fold, teardown `.raw/b559-*`.

**Outcome (2026-12-20):** T0 all 5 lead commits present + read first-hand (uzu MIT, llama.cpp MIT,
tensorfold Apache-2.0). T1 zero owners for TLSF/segregated-fit and continuous DONTNEED residency cap;
owners gpu_91 (warm turns) + gpu_98 (per-silicon table). T2 → R1 TLSF suballocator (+ llamacpp
zero-size clause), R2 residency byte cap, FACE gpu_91 (`e70cacde`), FACE gpu_98 (`59e2a0a`; the
staged entries_110 host cite corrected). T3 fixtures 7/7 debug + -O zero warnings (pre-flight caught
one vacuous tamper arm — re-scaled). T4 lib tests default 4238 / rust_perf_bench 4277 /
no-default 1120 all pass; clippy -D ×3 + fmt gate green after doc_markdown fixes (incl. the
pre-existing B557 `entries_190` bench-spec residue: `n_words` backticks + too_many_lines allow).
T5 `.raw/b559-*` + `/tmp/p573` + `/tmp/b559fx` torn down.
