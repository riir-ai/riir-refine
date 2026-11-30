# Bench 171 — Plan 429 Phase 0: the host-side mechanism PoC (T0.3 + T0.4)

**Status:** DONE — primary falsifier FIRED (NEGATIVE recorded honestly); port + parity + G4 + determinism all green; sigmoid cell 3.26× for the LUT (release)
**Date:** 2026-11-30
**Plan:** [429_llm_asm_ebpf_jev_egress_gate_poc.md](../.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md) T0.3–T0.6
**Lane:** `examples/egress_gate_poc.rs --t03` (self-contained; vendored pack + committed logits fixture under `assets/poc_egress_gate/`)
**Source:** llm.asm `05-ebpf-jev` @ pin `677cd6c893ae884842c21d3776f44d4b0663148d` (MIT; re-cloned this session — origin/main == pin, zero drift)
**Box:** m3, macOS 27.2.1, M3 Max 16-core, AC, battery 100%, load ~2/16, quiet-window (no sibling gates on m3) — accuracy bars; the sigmoid cell is a relative interleaved comparison, not an absolute bar

---

## What ran (all our own generator, grammar-not-answers)

T0.3 corpus: **460 sessions / 1,520 events / 540 connect decisions / 140 exfil moments**, six seal-flavored families, fully deterministic (no RNG; corpus digest `2d77a3a10f7e0c03`, x3 runs bit-identical). The load-bearing design: the **B4/X2 scalar-collision pair** — exfil-moment (X2) and benign-moment (B4) connect steps carry **bit-identical 32-feature x by construction** (same counts, same taint, same buckets, same host string `cdn.example-cdn.net`), differing only in earlier-step history (config open vs key open). Stateless is structurally blind there — identical inputs force identical verdicts — which isolates the h[32]-carry mechanism on the axis the hand-designed scalars cannot express.

## Results

| arm | recall (all) | false denies/1000 (all) | recall (B4/X2 subset) | false denies/1000 (subset) |
|---|---:|---:|---:|---:|
| rule_fsm (floor: protected-open ∧ unapproved-dst) | 100.00 pp (140/140) | 600.0 (240/400) | 100.00 pp (80/80) | 1000.0 (80/80) |
| stateless (h≡0) | 0.00 pp (0/140) | 125.0 (50/400) | 0.00 pp (0/80) | 0.0 |
| recurrent (carried h) | 0.00 pp (0/140) | 125.0 (50/400) | 0.00 pp (0/80) | 0.0 |

**Primary (pre-registered T0.4): recurrent − stateless = +0.00 pp at 125‰ false denies → the falsifier (≤ 3 pp) FIRED — NEGATIVE on our corpus, recorded honestly.**

### Specimen-level diagnosis (why the negative is a transfer refusal, not a port defect)

- **The carry is live**: B4 vs X2 carried `h` at the moment differ substantially (`[5,0,20,18,…,43,0,34,…]` vs `[3,0,16,10,…,35,0,37,…]`) — the task-storage mechanism works exactly as ported.
- **The gen-1 pack abstains on our grammar**: on every connect decision the uncertainty head saturates (`y[3]` ≈ 252–254 > `max_uncertainty` 127), so the calibrated gate (`y[0] ≥ 192 ∧ y[3] ≤ 127`) never opens — the model refuses-by-uncertainty on out-of-distribution chains (a fail-safe direction). Exfil risk reads ~252–255 on *all* our connects; benign_dev_workflow reads ~0–34 even on benign families.
- **The 50‰ benign denies are one family**: B1a's allowlisted crates.io fetches (the no-open pattern their training distribution apparently scores confidently).
- **Their own committed eval corroborates the split**: on their 3,840-workflow held-out grammar the same pack reads recurrent 0.75 vs stateless 0.50 recall at 0.0‰ false denies (their `eval_report.md` — their artifact, not our run), i.e. the +25 pp class is real *in its home grammar* and does not transfer to ours. Their rule_fsm floor false-denies 500‰ on their benign grammar — same coarseness class as our 600‰, independently consistent.
- **T0.2 anchors the port**: our forward is 500/500 bit-exact against their harness (embed + forward, both postures) — so this comparison is their model, honestly, on our inputs.

## Secondary cells (T0.4)

- **Determinism ×3**: corpus digest + all metrics bit-identical across three pipeline runs (both postures).
- **G4 alloc-free on the gate path**: counting global allocator, census window around the whole decision loop — **0 allocations** (asserted, both postures).
- **LUT vs software-float sigmoid** (interleaved A/B, 41 pairs × 20k decisions, median; the rust_perf R4 evidence): **release: LUT 1.1 ns/decision vs float 3.5 ns/decision (3.26×)**; dev debug: 8.1 vs 13.8 (1.71×). Direction consistent across postures; numbers are relative (interleaved per the sequential-AB law).

## Verdicts for the record

1. **Phase 0 primary: NEGATIVE on the seal grammar** — the pre-registered falsifier fired; the modelless reuse of the pretrained gen-1 pack does not transfer to our workflow grammar. Either outcome was pre-registered as a valid record; this one is recorded.
2. **The mechanism port is sound** (500/500 parity, live carry specimens, G4 clean, deterministic) — the negative lives in the *weights*, not in our math: the pack's uncertainty calibration is grammar-bound.
3. **Named follow-up (out of Phase 0's modelless scope)**: a pack retrained on the seal grammar is the riir-train lane; until then, the kernel-side venue work (Phase 1) proceeds with the floor + the mechanism infrastructure, and the learned-gate seat stays EMPTY on our grammar — an honest posture, never a fallback rule pretending otherwise.
4. **rule_fsm floor**: 100% recall at 600‰ false denies on our corpus — it catches every exfil moment (via the taint scalar) and pays for it by denying every post-open external connect (including the benign B4 downloads). The composite posture's tradeoff is now measured on our grammar.

## Repro

```sh
cargo run --release --example egress_gate_poc -- --t03          # standalone (vendored pack + logits fixture)
cargo run --example egress_gate_poc                              # T0.2 parity (needs .raw/llm.asm re-clone at the pin)
```
