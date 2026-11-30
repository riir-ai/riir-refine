# poc_egress_gate fixtures (Plan 429 Phase 0)

- `ebpf_jev_model.bin` — the llm.asm `05-ebpf-jev` gen-1 JEV1 pack (21,280 B, MIT),
  vendored verbatim from `ml/out/ebpf_jev_model.bin` at source pin
  `677cd6c893ae884842c21d3776f44d4b0663148d` (2026-11-30). Provenance + verdicts:
  `.benchmarks/171_egress_gate_poc_phase0.md`; re-verify against a fresh clone
  at any future T0 (the fast-moving-repo law).
- `bench_logits.i8bin` — the 2,000 frozen parity-vector logits (500 rows x 4 heads,
  i8), the fixed decision workload for the LUT-vs-float sigmoid bench cell.
