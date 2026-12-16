# Plan 540 — Lachesis PTX-semantics transcription batch (kernel_opt + rust_perf)

**Status:** STAGED — plan-first (verdict AGREE round 1, delegated-owner session `1d9bb20c-f86c-486c-9758-45b2b7b27dc8`, closing `47f2d93d-7648-4d4f-9e89-62c37eb6d7a1`; Research 540 the controlling record; NO corpus edits yet — the claim rides this plan's allocation commit, the push the arbiter)

Source: p-b-p-b.github.io/blog/2026/lachesis-part-1/ (POST-ONLY, the URL the pin) + github.com/builtin-pb/lachesis @ `bff6b9f7802ff73a7f4776241f99f93f0fa5f50b` (Apache-2.0 + per-file NOTICE; CUTLASS/FlashAttention BSD-3 + Triton MIT inside hardware/tests — transcription-only). Nominal Batch window re-derives at claim.

## Binding riders (from the verdict gate — every task below serves them)

- **R1 — three-way provenance split per rule**: spec-mandated / model-reading / hardware-observed-only, named in each rule's provenance. K1 may not read "spec silent" without the exact PTX-manual cross-proxy quote at T0; interim: "spec-required (cross-proxy), hardware-witnessed (~1-in-10 stale words without it)".
- **R2 — hardware scope named in every rule**: A100/H200/B300 (sm_80/90/100), author-reported, "not re-measured in-fleet (no NVIDIA box)"; numbers provenance never bars.
- **R3 — fixtures are PROTOCOL MODELS**: Rust threads/atomics on ARM model the protocol's logic (ordering lattices, signal-carrier scopes, in-line-vs-done bookkeeping) — never GPU behaviour; a green ARM fixture is never cited as hardware evidence.
- **R4 — K4 folded into K2** as the model-reading row; no separate candidate.
- **R5 — M1 narrowed** to the delay-control atom; the control-must-fire law cited (canary rule + proof_negative_test.sh + gpu_162's recorded mvm litmus practice), never restated.
- **R6 — SealKV spelling check** — DONE at verdict (Research 540 records it: Dao-AILab/sealkv-kv-quant-inference, unrelated to seal-*); T0 copies the check into the batch record.
- **R7 — profit axis corpora-only**; the 4090 PTX-dump idea stays named-not-filed.

## Tasks

- [ ] T0 re-clone `.raw/lachesis` at the pin (fresh 10-commit repo — tip-move check first; re-pin if moved) + byte-verify EVERY quote against the blog + DETAILS.md at the pin + the T0b residue reads: `Lachesis/SURFACE.md` (the 65 departures), `Lachesis/Model/Model.lean` skim (the axiom names: NoThinAir, Time, D-FAIR), `litmus/README.md` + the four load-bearing litmus files (`mp-release-gpu-flag-fence-acq-rel-cta-stale-plain.litmus`, the TMA-ring pair, the cluster-stale pair, the copy-signal pair), `kernels/index.json` (the proved kernels' edit reasons). R1's PTX-manual quote: locate the cross-proxy ordering section (fence.proxy.async) in the model's cited sections (PTX ISA 9.4; gpu_172's rule cites 8.9.1.1/9.7.9.25.2/9.7.9.27.1.2/9.7.13.15.16/9.7.16.6.5 — cross-check which one governs) and fix K1's provenance class. R6: copy the SealKV check into the batch record.
- [ ] T1 dedup re-verification at landing HEAD (3+ vocabularies per candidate; the compose set binding: gpu_172, B430, gpu_138, tma-single-issuer-bulk-tile, gpu_118, gpu_162, aa-control entries_08, entries_116 R6, the B109/pico-R12 loud-zero class). If any owner surfaced since the verdict, adjudicate in-rule or drop the row.
- [ ] T2 authoring `entries_gpu_211` (or the next free slot re-derived at claim) — kernel_opt: K1 `proxy-fence-before-arrive-makes-arrive-mean-done` B+ + K2 `release-scope-must-include-receiver-thread` B+ (K4 as its model-reading row) + K3 `copy-signal-carries-only-the-copy` B. Each rule carries: the three-way provenance class (R1), the hardware-scope line (R2), the machine-meaning table rows it owns, and the compose-cites. M1 `fence-effect-attributed-by-equal-delay-control` C+ into rust_perf (entries_176 slot re-derived) NARROWED per R5, with the drop-or-face clause: folds to a face on entries_08 if the authoring read finds the delay-control atom already formulated.
- [ ] T3 fixtures `b540_fixtures.rs` (+ `b540_perf_fixtures.rs` for M1) — PROTOCOL MODELS per R3: K1 the two-slot ring with an in-line/done bookkeeping model (arrive-before-drain overtake vs fence-before-arrive zero) + the tamper arm (eliding the fence reproduces the overtake); K2 the scope-inclusion lattice (release-scope ∋ receiver-thread predicate; the 96%/44% rates cited as source provenance, never fixture outputs) + the machine-meaning arms (cta=nothing-extra, cluster/gpu=wait/invalidate); K3 the carrier model (signal carries exactly the copy's writes; A-releases-before-copy arm vs the 48% miss arm as provenance); M1 the delay-control arm (fence-fix vs equal-delay no-fix). Fixtures original Rust, never source code pasted; executed debug AND -O.
- [ ] T4 gates: `cargo test --lib` default + the domain postures, clippy `-D warnings` ×postures, `scripts/pins_manifest.py --write` (kernel_opt 1253→1256±, rust_perf 687→688±, re-derive at claim), retrieval floors both lanes, `scripts/fmt_gate.py` on touched files, count web one-landing (AGENTS §Role heads, README, `.docs/11_domains` heads, health_views, the tests.rs chains, pins_manifest).
- [ ] T5 records: Research 540 → LANDED row appended (this note), `.distill/001` queue line updated with the landing, this plan's checkboxes marked.
- [ ] T6 verdict-gate session id recorded beside the landing (this gate's session ids above); any landing-time divergence re-runs the gate on the SAME session before commit.
- [ ] T7 land + teardown: commit+push (dual_allocation re-run pre-push), `.raw/lachesis` removed, `/tmp` scratch cleaned; the Summary carries the cleanup line.

## Deferred / notes

- [-] T8 the 4090 PTX-dump-and-check follow-up — NAMED-NOT-FILED per rider 7 (no open correctness lane; the 4090 DEAD per the standing note). Revisit only if a CUDA correctness lane opens.
- [-] FV-method corroboration — recorded-not-filed per the InVeil/Research-536 precedent (Research 540 §Lane mapping carries it).
