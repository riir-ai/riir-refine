# 684 — omlx v0.8.10rc1 delta mining batch (nominal Batch 652)

**Status:** STAGED UNCLAIMED — opens BEFORE any corpus edit (claim per `katgpt-rs` Issue 943 lease law before starting T0; nominal Batch 652 re-derives at claim HEAD)
**Source:** `jundot/omlx` tag `v0.8.10rc1` @ `2ca3748d6fe5b08e28f2621af89e51274e7097f5` (Apache-2.0) · **Research:** [`.research/676_omlx_v0810rc1_delta_distill.md`](../.research/676_omlx_v0810rc1_delta_distill.md) · **Verdict:** YES B/B− corpus delta / lane-intel MEDIUM-HIGH / procedure NO — delegated-owner session `e886776d-6a13-4e59-a520-30153bb50135` (r1 REVISE R1–R3 + rule/face rulings + fold-without-round-2 authorization, all verified first-hand)
**Target domains:** `rust_perf` (4 rule candidates: O1, O3, O5 + `#7089` rider, O6 with fallback) · `sec` (1 rule candidate: O2) · count-neutral faces (14–16 incl. ruled faces O4, O7) across `rust_perf`, `sec`, `kernel_opt`, `ane`
**Yield target:** 4–5 rules + 14–16 count-neutral faces after ~50% falsification · **Pre-registered floor:** 3 rules (if < 3 survive T0/T1 falsification, close as a smaller rule+faces or faces-only batch — never stretch)
**GOAT posture:** EMPTY by construction — all 5 candidates fail C1 for domain reasons (`NotBenchable-by-domain`, Batch-136 annotation class; O1's byte-plane size & codec-work count checks live in the fixture and are NOT a GOAT latency claim). All P113 UPSTREAM: PRESENT (decision content only, outbound-PR N/A).

## Pre-registered proof paths & falsifiers (pinned BEFORE any corpus edit)

- **O1 (`float-top-byte-separate-compression-for-lossless-cache`, `rust_perf` io, B):**
  - Mandatory in-rule adjudications vs `entries_175.rs:135` (`field-split-bc-blocks-over-container-formats`) and `entries_gpu_71.rs:120,132` (pack11/pack12 BF16 exponent coding).
  - Disclose `_pack` lacks a compressed-larger-than-raw fallback in omlx; our fixed code adds a raw-size fallback labeled explicitly as ours.
  - **Falsifier (verdict R1):** fixture MUST prove O1 beats "split, then compress every plane" (`entries_175`) on codec work at near-equal size on narrow-exponent BF16/F16/F32 tensors (bit-exact round-trip), AND show the uniform-random exponent anti-regime expands without the size fallback. Beating raw storage alone fails the falsifier and folds O1 onto `entries_175`.
- **O2 (`keyless-server-other-site-origin-requires-key-on-tool-routes`, `sec` InputValidation, B):**
  - Exact delta vs `v0.8.9` stated verbatim (`v0.8.9` already had `is_local_origin` and non-local keyless MCP refusal; delta = `is_other_site_page` + websearch/fetch + realtime WS + MCP under `allow_unauthenticated_inference` + MCP accepting valid presented key).
  - Exact scope limits stated verbatim: non-local no-`Origin` refusal on MCP holds only when `_accepts_requests_without_key()` (loopback bind), whereas under `allow_unauthenticated_inference` no-`Origin` passes (`test_api_auth.py:782`); GET gap sits on MCP `/tools` and `/servers` (websearch/fetch are POST-only). `#6933` cited per release notes (shallow graft disclosed).
  - Canonical origin comparison (default port + scheme) enters our fixed code explicitly labeled as **our hardening** (not omlx behavior).
  - **Falsifier:** original Rust request-gate truth table covering all `(origin, route, auth_mode)` cells + tamper arm collapsing cross-site tool routes into keyless inference.
- **O3 (`process-global-peak-counter-taints-overlapping-windows`, `rust_perf` measurement-honesty, B):**
  - Adjudicate vs `entries_100.rs:227` (Locals B602 single-owner reset-survivor watermark face — compose, never merge).
  - **Falsifier:** sequential windows return exact `Some(delta)`; overlapping pair both return `None` (never `0` or cross-attributed spike); process high-water survives resets.
- **O5 (`partial-tail-samples-excluded-from-rate-ewma-and-extrapolation-capped`, `rust_perf` caching, B−):**
  - Main rule scoped strictly to the `cut_short` law (`#7225` `de76ad1`); the `default_step` throttled wide-chunk floor (`#7089` `cf4b154`) is carried as an explicit separate rider.
  - **Falsifier:** naive EWMA inflated by short tail over-predicts full chunks; fixed tracker ignores shorter tails, replaces short-tail seed, caps extrapolation until full chunk lands, plus rider arm.
- **O6 (`reserved-header-slot-enables-cow-append-promotion`, `rust_perf` io, B− — face fallback onto `entries_162.rs:300` pre-registered):**
  - Portable law = reserved header slot (`_BLOCK_HEADER_BYTES = 128 KiB`) + prefix byte-verify + EOF tensor append + in-place header rewrite + `fsync` + full-write fallback; `libc.clonefile` = Darwin annotation.
  - Adjudicate vs `entries_162.rs:300` (which explicitly rejects size changes at `:328`).
  - **Falsifier / fallback:** fixture proves append-only extension rewrites only header + appended tail (prefix untouched), refuses on header overflow / prefix tamper / non-CoW FS. Fold onto `entries_162.rs:300` if T1 finds overlap too tight.
- **Ruled FACES (do NOT promote to standalone rules):**
  - O4 (`#7151` `4782ef7` `wait_for_release`) → `entries_41.rs:510`.
  - O7 (`#7071` `2629f3c` `anthropic_web_search.py:46-67`) → `sec/entries_01.rs:382`.
  - M2 `coherent(device)` hang (`#7321` `7329234`) → `entries_gpu_85.rs:44` (NOT `:93`).
  - 1-bit draft-head scan (`#7191`/`#7394`) → `entries_gpu_158.rs:78` (NOT `gpu_198`/`gpu_119`).

## Tasks

- [ ] **T0 — Claim, re-clone, re-pin, quote-verify:** claim this plan with a 48 h lease (`claim_lease_check.py --lint` + push), re-derive nominal Batch number and free corpus entry filenames (`ls` both `rust_perf/corpus/` and `sec/corpus/` — never overwrite a sibling slot), fresh blobless clone `.raw/omlx-b<NNN>` at tag `v0.8.10rc1` (`2ca3748d6fe5b08e28f2621af89e51274e7097f5`, Apache-2.0), byte-verify EVERY quote for O1/O2/O3/O5/O6 AND every one of the 14–16 staged faces (Research 676 noted non-rule face lines were spot-checked only — any unverified face line is either verified verbatim or dropped).
- [ ] **T1 — By-mechanism dedup re-verification at claim HEAD:** run 3+-vocabulary greps across `src/domains/` for O1, O2, O3, O5, O6 + verify all face-owner `rule_id` definitions by definition-level grep (no cite-ghosts). Execute O6's pre-registered rule-vs-face adjudication against `entries_162.rs:300` and O1's compress-all-planes falsifier check.
- [ ] **T2 — Author corpus entries + fixtures:**
  - Author surviving rules in new `rust_perf/corpus/entries_<NEXT>.rs` (O1, O3, O5+rider, O6 if rule) and `sec/corpus/entries_<NEXT>.rs` (O2) — check `ls` first, never collide.
  - Author original minimal Rust standalone fixtures (`rust_perf/corpus/fixtures/b<NNN>_perf_fixtures.rs` + `sec/fixtures/b<NNN>_sec_fixtures.rs`) — zero source pasted, four-arm discipline (buggy / fixed / anti-regime / tamper), compile and run standalone with `rustc --edition 2021 --test` in BOTH debug and `-O` with zero warnings BEFORE wiring into corpus.
  - Wire count-neutral faces (O4, O7, plus verified faces from Research 676 §Faces — especially re-anchored `entries_gpu_85.rs:44` and `entries_gpu_158.rs:78`) onto their exact owners.
- [ ] **T3 — Corpus & crate gates:**
  - Run `cargo test --lib` at default, `--features rust_perf`, `--features sec`, and combined `kernel_opt,sec,latent_retrieval` (or route wide-posture suite to amo/bmo via `agent-mail rig run --shared --est` if m3 is contended).
  - Run `cargo clippy --all-targets -- -D warnings` at default + `--features sec` + `--no-default-features` (mechanicals via `cargo refine fix` first).
  - Format touched `.rs` files with bare `rustfmt <file>` (NEVER `cargo fmt --all` in `riir-refine`).
  - Run `kernel_goat_g1 --full --emit-status` if any `kernel_opt` face touched `ref_shape`/`opt_pattern` or verify store parity per Issue 260 standing rule.
  - Run retrieval precision regression gate (`--features latent_retrieval`) and confirm floors hold without re-pin.
- [ ] **T4 — Count web & manifest pins (one landing):**
  - Run `./scripts/pins_manifest.py --write` and update `AGENTS.md`, `README.md`, `.docs/11_domains/{rust_perf,sec}.md`, `health_views`, and domain test pins in the same commit so `./scripts/pins_manifest.py` passes clean.
  - Verify whether `score_bench` / freeze tables are owed (zero `clippy_lints` corpus delta ⇒ NOT owed per B368 precedent — state explicitly).
- [ ] **T5 — Record, teardown, gates, commit+push:**
  - Flip Research 676 status → `LANDED`, fold plan lease (`**Lease closed:**`, delete `**Claimed:**`), update `.distill/001_mining_queue_snapshot.md` with landing row, record `riir-infer` 1305 lane-intel pointer (named-not-filed — NEVER edit sibling issues).
  - Remove `.raw/omlx-b<NNN>` and any `/tmp` fixture binaries; record `df -h /` before/after.
  - Run `python3 ../katgpt-rs/scripts/dual_allocation_gate.py`, `python3 ../katgpt-rs/scripts/numbering_gate.py .`, and `python3 ../katgpt-rs/scripts/claim_lease_check.py --lint .plans/684_omlx_v0810rc1_delta_batch.md`.
  - Stage named files only, commit (`feat:`) with `Session:` + epoch, rebase if needed, push to `origin develop`.
