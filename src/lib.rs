//! # riir-refine — Multi-Domain Modelless Code Healer
//!
//! A modelless-first pipeline that heals code (clippy lints, perf issues,
//! kernel opt) using a drafter+pruner+corpus pattern. The framework is
//! domain-pluggable behind the [`HealDomain`] trait (Plan 001).
//!
//! ## Layers
//!
//! 1. **L0 — Rule distillation**: each rule distilled into a named entry
//!    with a bounded fix-space, stored in a BLAKE3-committed corpus.
//! 2. **L1 — Plasma/hot path drafter**: modelless ternary SIMD matvec proposes
//!    fixes using frozen direction vectors. Zero-alloc hot path.
//! 3. **L2 — Validator**: `syn`-based syntax parse check (always-on,
//!    modelless). Domain-specific lint resolution verification is opt-in
//!    (`clippy_verify` for the clippy domain).
//! 4. **L3 — Ruliology candidate search** (opt-in): Pareto-front enumeration
//!    when multiple valid fixes exist.
//! 5. **L4 — `LoRA` fallback** (opt-in, `l4_lora`): a generative model for the
//!    residual cases L0-L3 miss. Last resort, not co-equal path. The
//!    composition seam ships in [`l4_fallback`]; the adapter itself lives in
//!    riir-train (Plan 336).
//!
//! ## Architecture
//!
//! This crate borrows the **drafter+pruner+corpus pattern** from
//! `riir-games-quest/quest_grammar` (`QuestCorpus` + `TernaryDraftModel` +
//! `ConstraintPruner`) but has **zero game-domain coupling**. It is a developer
//! tool, not game content.
//!
//! ## Multi-domain (Plan 001)
//!
//! The framework is domain-pluggable behind [`HealDomain`]. The shipped
//! domain set (Plan 001 + Plans 018/030/019/085):
//! - **`clippy_lints`** (default-on) — `clippy::*` lint healing (the original domain)
//! - **`rust_perf`** (default-on, Phase 2) — `rust-optimize` perf healing (promoted 2026-08-13 after Bench 013 GOAT)
//! - **`kernel_opt`** (opt-in, Phase 3) — GPU kernel optimization healing (absorbs `Proposal 012`; 4090 `LoRA` deferred)
//! - **`sec`** (opt-in, Plan 018) — security-pattern bounded fixes
//! - **`docker`** (default-on since 2026-08-28, Plan 030) — Dockerfile healing, the first no-`syn` scanner
//! - **`rustc_errors`** (default-on since 2026-08-29, Plan 019) — `--fix-compile` compile-error repair (driver-shaped, inert until invoked)
//! - **`dist`** (default-on since 2026-09-13, Issue 085) — Cargo.toml build-config advice (suggest-only)
//! - **`shader_perf`** (opt-in, Plan 134 / Proposal 014) — WGSL render-pipeline bounded-fix healing (`@vertex`/`@fragment`; `@compute` stays `kernel_opt`)
//!
//! Cross-domain auto-routing ships behind the `latent_retrieval` feature
//! (Plan 005): real-file span-level `--suggest` via the riir-rag latent
//! substrate. Each domain is additionally selected by its feature flag for
//! the non-latent paths. The `span_shape_dispatch` lane (issue 216, PROMOTED
//! to the shipped release set by Bench 144's cost leg) rides that same
//! surface: the Issue-063 shared per-span parse classifies each chunk's
//! syntactic shape, and the six annotated `rust_perf` rules drop out of the
//! fan-out where no shape can match — fail-open everywhere else. Kill-switch
//! `RIIR_REFINE_SPAN_SHAPE=0` (the exact literal, DEMOTE-ONLY) restores the
//! ungated fan-out byte-identically.
//!
//! ## Modelless-first mandate
//!
//! The primary path (L0-L3) is entirely modelless — no training, no backprop.
//! The `LoRA` fallback (L4) is the conservative last resort, not the co-equal
//! path. This matches the user's core direction: "old-school `LoRA` is really
//! later."

#![warn(clippy::all, clippy::pedantic)]

// ── The offline gate (Plan 325 T2 — ungated: every build honors the env)
pub mod health_views;
pub mod offline;

// Issue 309 T1 — the fixture-crate path-exclusion marker (ungated: BOTH
// the dry run and fix surfaces honor it through the shared walk block)
pub mod refine_skip;

// ── The machine-local settings file (Plan 342 — ungated: every build owns
// its choices; the offline marker + the run-start auto-check gates)
pub mod refine_settings;

// ── The public-goods points plane (Plan 325 / Proposal 026 — `points`)
#[cfg(feature = "points")]
pub mod client_id;
#[cfg(feature = "points")]
pub mod first_run_consent;
#[cfg(feature = "points")]
pub mod points_client;
// Issue 203: the points posture's corpus-lease refresh — the lease READ
// half over riir-kat's client-tier `run_lease_read_phase` (the charge
// plane stays `kat_transport`).
#[cfg(feature = "points")]
pub mod points_lease;
// Proposal 027 (plan 326 T2): the points-drain CLIENT half — the
// machine-local day state, the hosted-lane UX pre-check, and the
// per-call attestation composer. Implies `points`; INERT until served
// constants are cached (the constants are served, never compiled), and
// keyless entirely without an account.
#[cfg(feature = "points_drain")]
pub mod points_drain;

// ── Domain-agnostic core (always compiled) ─────────────────────────────
pub mod adaptive_drafter;
// Issue 117: the compiled-feature stamp (`--version`) + the loud refusal a
// compiled-out gated command prints before exit 2. Ungated on purpose — a
// STALE binary is precisely one that has few features, so the module that
// diagnoses staleness must be in every build.
pub mod bench_guard;
// Issue 268 T3: the repair-harness reward guard (riir-train plan 392 Phase 0) —
// refuses RH6-class diffs (tests / gate scripts / count pins / bench targets).
#[cfg(feature = "repair_harness")]
pub mod reward_guard;
// Issue 268 T2: the F2P/P2P oracle adapter over pinned counts.
#[cfg(feature = "repair_harness")]
pub mod repair_oracle;
// Issue 268 T1: the 5-tool driver (path-confined, guard-before-write,
// deadline-bounded cargo test).
#[cfg(feature = "repair_harness")]
pub mod repair_tools;
// Issue 268 T4: the rollout record (`repair:` rows in the trajectory store,
// which compiles under `latent_retrieval`; `repair_harness` stays zero-dep).
#[cfg(all(feature = "repair_harness", feature = "latent_retrieval"))]
pub mod repair_episode;
// Issue 268 T5: the policy driver — `RepairPolicy` (scripted + loopback
// chat), the episode loop over the tool session, the pin measurer that
// feeds the oracle. Zero new deps; std + serde_json only.
pub mod build_stamp;
pub mod corpus;
pub mod dispersion;
pub mod domain;
pub mod drafter;
pub mod edit_emitter;
#[cfg(feature = "repair_harness")]
pub mod repair_policy;
// Issue 208 / Bench 131: the kernel pregate — detect kernel-bearing files
// BEFORE the kernel matcher fans out, then scope the fan-out to the
// indexed/mapped files only (Bench-129 lever (b), owner-directed).
// Ungated module (the unit tests run at default features); the BEHAVIOR
// arms only behind `kernel_pregate` — off, `KernelPlan::for_file` returns
// `Off` without scanning and the scan path is byte-identical.
pub mod kernel_pregate;
// Plan 377 — the ANE pregate (the owner's two-pass ask): the same shape as
// kernel_pregate applied to the CoreML/ANE surface. Always compiled; the
// gate arms only behind `ane_pregate` — off, `AnePlan::for_file` returns
// `Off` without scanning and the scan path is byte-identical.
pub mod ane_pregate;
// Issue 134 T1 — the standing demonstrability column (measurement only,
// no behavior change; Research 585 / SAT arXiv:2609.22682). Pure over its
// inputs; the eval half of its API is cfg(latent_retrieval) and the bench
// half cfg(score_bench), mirroring the two labeled-outcome sources.
pub mod demonstrability;
// Issue 134 T2 — the pool-depth ALLOCATION gate (feature
// `demonstrability_gate`, default off). This module is the PURE policy +
// the standing loader (ungated so the policy tests run at default
// features); the matcher wiring that consumes it is
// cfg(demonstrability_gate) in `draft/latent_matcher.rs`.
pub mod demonstrability_gate;
pub mod elo;
pub mod embedder;
pub mod fmt;
// Issue 072 PoC — construction-pair factory. Two halves: the TYPE +
// fence-arithmetic half is dependency-free; the corpus half (strategy_for +
// construction_pairs → rustc_errors::corpus_gen + floor::MutatorKind) is
// cfg(rustc_errors) inside the file. UNGATED since Issue 089 T5: the
// provenance vocabulary (tags + weights) lives with the pair types and the
// ungated frontier_report consumes it — the module's own imports stay pure
// std with the corpus half cfg'd, so every feature build compiles it. (The
// 2026-09-10 each-feature sweep caught the latent-only arm importing the
// corpus unconditionally — E0433 on all 8 latent-without-rustc_errors combos;
// the any() gate was the transitional shape of that fix.)
pub mod frontier_pairs;
pub mod modelability;
pub mod pruner;
// Issue 126 lane (b): the Lemma-4.2 likelihood-ratio tier guard (arXiv:2206.07568).
// UNGATED — pure math over `elo`'s expected score; its only consumer is the
// latent_retrieval-gated traj_store's certify transition, but the vocabulary
// (π(τ|s_g)/π(τ|s_j) exclusion + the priced 2γε/(1−γ) slack) is crate-level
// evidence law, and the pure tests run at default features.
pub mod tier_guard;
// Issue 126 follow-up: the interactive TTY picker (arrow-key selection,
// newest preselected) behind the topup 429 flow's typed prompt. Ungated:
// pure engine lib-tested at default features; the raw-mode reader is
// unix-only termios (a target dep — no feature-matrix churn).
pub mod tty_pick;

// ── Domain modules (feature-gated) ─────────────────────────────────────
pub mod domains;
pub mod text_scan;

// The corpus pins manifest (plan 329 P1): the committed count manifest the
// corpus count asserts read — test-only, the derivation dump rides it.
#[cfg(test)]
pub(crate) mod pins_manifest;

// ── Opt-in layers ──────────────────────────────────────────────────────────

// L3: optional ruliology Pareto-front candidate search.
// Opt-in refinement layer — runs once per lint invocation (not per-tick).
// Reuses the Pareto-front pattern from katgpt-ruliology (Bench 572) without
// a code-level dep (see .issues/005 for the consume-vs-build verdict).
#[cfg(feature = "ruliology_search")]
pub mod ruliology_search;

// Issue 004 + 008 + 018: latent-first self-evolution layer (memory + EMA
// direction update + the HealPipeline + the standalone EvolveRecorder).
// UNCONDITIONAL since Issue 018 (promotion with graceful oracle degradation):
// the memory half needs no oracle and records wherever fixes are applied;
// the EMA learning half no-ops with ONE log line when the clippy_verify
// oracle is unavailable (see `recorder`). The `self_evolve` feature stays
// as a default-on back-compat alias (benches/examples required-features).
// Validated: G1-G5 PASS (Issue 004) + G6/G7 real cargo clippy PASS (Issue 008).
pub mod collapse_monitor;
pub mod component;
pub mod evolve;
// Issue 102 T2/T3: the corpus active-set marker (demotion/re-admit/cap).
// Ungated, default-empty — nothing demotes until the fade-predictive gate
// opens; the fan-out and fix lanes only ever READ this file.
pub mod active_set;
// Plan 202 R1: the escalation manifest — the operator-owned ARMING surface
// for per-domain escalation, consuming the SHARED katgpt-core
// escalation_guard primitive (Issue 923). Manifest-only arming, demote-only
// switches, ALL-EMPTY at ship. Opt-in (`escalation_manifest`).
#[cfg(feature = "escalation_manifest")]
pub mod escalation_manifest;
// katgpt-rs Plan 633 T1 / Issue 220: the adoption/retention regression
// gate's consumer seam — the outcome window (JSONL sidecar) + the
// active-set demote/readmit gate + the seat head-swap watch, over the
// SHARED katgpt-core adoption_gate primitive (consume, never fork).
// Opt-in (`adoption_gate`); feature-off is byte-identical by construction
// (the module compiles to nothing).
#[cfg(feature = "adoption_gate")]
pub mod adoption_gate;
// Issue 243's evaluation-trinity frame (T1 retention-hit × T2 window-mass ×
// T3 flip-identity) over an AdoptionWindow — the same gated surface as its
// subject. Report-only census; the perturbation ensemble reproduces the
// executed G3-cell procedure exactly (same seeding, same arms).
#[cfg(feature = "adoption_gate")]
pub mod trinity_frame;
// Plan 202 R6: the escalation DISPATCH — armed manifest rows joined to their
// shipped transports (the min-pool gate, the deadline-capped readiness
// retry, the sticky cost-ceiling latch). Gated as the manifest AND any of
// its two transports (the code_egress ANY-of-consumers shape): a dispatch
// without a transport is nothing to compile.
#[cfg(all(
    feature = "escalation_manifest",
    any(feature = "seat_rerank", feature = "hosted_expert")
))]
pub mod escalation_dispatch;
// Issue 195: the escalation-chain PLACEBO pick policy — the JevAct
// Table-3 falsification arm (escalate at the row's rate, pick
// seeded-random over the pool the seat saw, no judgment).
// Manifest-ALONE posture: a placebo consumes the row's trigger constants
// (cap + min_pool), never a transport — the standalone `--arm PLACEBO`
// read needs no seat.
#[cfg(feature = "escalation_manifest")]
pub mod escalation_placebo;
// Plan 225 T5.2: the production SERVE boundary for an armed escalation row
// — the seat's answer passes the caller's compile gate (`fix_verify` in
// the fix lane) BEFORE it is served; a wrong pick is rejected and the
// modelless answer stands (the 2026-10-30 owner condition). Same compile
// posture as `escalation_dispatch`.
#[cfg(all(
    feature = "escalation_manifest",
    any(feature = "seat_rerank", feature = "hosted_expert")
))]
pub mod escalation_serve;
// Plan 202 R4: the vessel verify path — ONE artifact protocol across the
// decision stack (A1/A8), via the public format repo's crate. Verify-only
// seam: refine never mints (A8), never embeds vessel bytes (A10). Opt-in
// (`vessel_artifacts`); R2's HostedExpertL4 + the escalation lane's
// artifact pins are the designed consumers.
#[cfg(feature = "vessel_artifacts")]
pub mod vessel_artifacts;
// Issue 130 T1+T3: the admission-time generalization gate's REPORT half —
// per-stratum δ calibration + the corpus-stall predicate. Report-only by
// design (T0): nothing here gates admission until the strata support a δ.
pub mod gate_calibration;
// Plan 392 Phase 1: the REPORT-ONLY epiplexity mining-gain census (fixture read-only; the queue file is never touched).
#[cfg(feature = "epiplexity_census")]
pub mod epiplexity_census;
// Plan 453 Phase 2: the REPORT-ONLY compose screen over the rule corpus —
// typed-interface signatures + joint feasibility (exact-rational FM leg)
// + the fixture gates. Report-only; demote
// `RIIR_REFINE_COMPOSE_SCREEN=0` (exact literal).
#[cfg(feature = "compose_screen")]
pub mod compose_screen;
// Issue 136 (reef P1+P3+P5, Research 213): the structural self-mutation
// admission vocabulary — per-kind shape gates, kind-keyed review classes,
// and the two-head commit-chain state machine. UNGATED pure: nothing here
// mutates anything, and no auto-serve kind is activated (owner call
// reserved). The only filesystem surface is the store below, feature-gated.
pub mod gp_acquisition;
pub mod memory;
pub mod recorder;
pub mod structural_admission;
#[cfg(feature = "structural_admission")]
pub mod structural_admission_store;
// Issue 105: the ungated journey-credit factor (PC-ALM consumption half —
// the driver accumulator lives in the rustc_errors domain; both selection
// layers consume this).
pub mod journey;
pub mod selection_entropic;
#[cfg(feature = "composition_product")]
pub mod selection_product;
pub mod selection_tether;
pub mod self_evolve;

// Plan 005: real-file span-level healing (`--suggest` MVP) — the draft
// layer. Issue 221 P2b: the modelless CORE (the matcher pipeline on the
// vendored `ragplane` substrate + the in-repo `retriever` seam) is ungated —
// the crates.io publish posture carries the full suggest product with zero
// private deps; the retrieval-lane extras gate module-by-module inside
// (`latent_retrieval` now serves only those lanes + the `bonsai_retrieval`
// dense arm).
pub mod draft;

// Issue 113: the auto-oracle — a scanning run over a cargo project lints it
// with REAL clippy itself. std-only (Path + Command), so it is UNGATED: the
// `cargo-refine` bin calls it from the scan path without a cfg, and its
// required-features do NOT include `compile_oracle`.
//
// ⛔ It was gated on `compile_oracle` from Issue 113's landing (3f0eecb9)
// until Issue 117: the `pub mod clippy_oracle;` line was inserted BETWEEN
// the attribute below and the item that attribute was written for, so the
// gate landed on the wrong module and `compile_oracle` — the one the comment
// describes — lost its gate entirely. Silent under default features (both
// features are on), and a `--no-default-features` build of the bin's own
// required-feature set would not compile.
pub mod clippy_oracle;

// The auto-oracle's persistent results cache (P-PAR, 2026-11-05): the whole
// clippy session (base + gap passes + census) content-keyed by a workspace
// fingerprint (sources + manifests + lockfile + toolchain + posture) with
// LRU caps + a loud HIT line + the `RIIR_REFINE_ORACLE_CACHE=0` demote env.
// Ungated — clippy_oracle itself is ungated; zero new deps (blake3/serde
// already in the tree).
pub mod oracle_cache;

// Issue 257 — the oracle-quiet reward-hack classifier (parse-light,
// std-only, report-only; the shapes + the baseline law live in the module
// doc).
pub mod oracle_quiet;

// The shared manifest-gate parser substrate (feature tables + target rows +
// the required-features census) — UNGATED for the same reason: the oracle's
// gap-arming census consumes it at every feature posture, and `fix_verify`'s
// P43 audit consumes the SAME parser (re-exported there) so the finding side
// and the verify side cannot disagree. serde_json only for the oracle's
// `cargo metadata` read (already a main dep). Zero new deps.
pub mod manifest_gate;

// Issue 146 T0.1 / Proposal 020: the hotpath report subset — parse + SHA
// keying + hot-span derivation for the profile-guided-healing oracle lane
// (the `--clippy-json` anchor-lane pattern over runtime profiles). Ungated:
// pure data plumbing, lib-tested at default features; zero new deps.
pub mod hotpath_report;

// Plan 019 T0.3: the retrieval-free compile-oracle substrate shared by
// `fix_verify` and the `rustc_errors` `--fix-compile` driver — the cargo
// check runner, the rustc-reported-path resolution, and the package /
// workspace root walk. Gated by its own feature so `rustc_errors` can
// consume it WITHOUT pulling `latent_retrieval` (riir-rag + riir-neuron-db)
// into a compile fixer.
#[cfg(feature = "compile_oracle")]
pub mod compile_oracle;

// Issue 015: `--fix --verify` — the compile gate as tooling for the edit
// path (apply → cargo check → rustc-JSON error attribution → span-level
// revert → re-check → report). Opt-in; implies latent_retrieval (extends
// the cargo-refine bin surface).
#[cfg(feature = "fix_verify")]
pub mod fix_verify;

// Issue 153: the CLI version alert + the verified binary self-update. The
// alert is the module's whole job when the feature is off — compiled out.
#[cfg(feature = "update_check")]
pub mod update_check;

// Plan 336 T4.4: the L0-L3 → L4 composition seam. Opt-in and inert without an
// installed fallback; the adapter lives in riir-train (needs the 27B GGUF + a
// GPU). Splitting the contract from the adapter is what makes G4 measurable
// here without the model — see the module docs for the four invariants.
#[cfg(feature = "l4_lora")]
pub mod l4_fallback;

// Plan 336 T4.4 transport client: talks to riir-train's
// `bonsai_clippy_l4_eval --serve` daemon (load once, serve many). std-only —
// no model dependency reaches this crate.
#[cfg(feature = "l4_lora")]
pub mod l4_daemon;

// Issue 040 — the fixer re-gate POC harness: partial-credit metrics (EM /
// fragment-parse / oracle-verified / verify-filtered acceptance) + the
// modelless pre-pass prompt + the CF Workers AI REST client. Opt-in; pulls
// `ureq` (third-party HTTP, not boundary-gated) + the retrieval + oracle
// substrates it composes. Issue 124: the wire half of the client (URL
// shape, body builder, response parse, failure classification) rides the
// `riir-llm` leaf. See `.issues/040_*` + Bench 049.
#[cfg(feature = "cf_workers_ai")]
pub mod cf_workers_ai;

// Issue 046 — the USD LLM daily-cap ledger (reserve-then-reconcile): the
// circuit breaker every LLM call through `CfClient::generate` gates through
// BEFORE any unattended loop runs (the Issue 040 169-request burn class).
// Plan 202 R2: the `hosted_expert` transport joins it as a consumer — the
// gate is the ANY of the two features (the ledger itself is feature-free).
#[cfg(any(feature = "cf_workers_ai", feature = "hosted_expert"))]
pub mod llm_spend;

// Plan 202 R2 — HostedExpertL4: the hosted-expert GENERATE transport under
// the L4Fallback seam (the no-candidate miss). OpenAI-compatible wire via
// the riir-llm leaf (the groq_first shape: no direct ureq); llm_spend as
// the cost guard; code-egress consent as its own scope (Unset refuses,
// pre-socket); hard deadline declines; snippet-only payload with the
// no-retention rule on the wire. Endpoint comes from the R1 manifest row
// — never in code. Opt-in (arming is the manifest's, at the R6 wiring).
#[cfg(feature = "hosted_expert")]
pub mod hosted_expert;

// Issue 234 T2 — the steer-retry loop (steer, don't take over): the
// promptable-student seam + the failure-category guidance derivation + the
// budgeted revise-own-response loop + the content-addressed intake routing
// for verified pairs. Scoped to the opt-in promptable arms (the ternary
// daemon student behind `l4_lora`); the modelless drafter is never touched.
// Measurement-only, never the release set. Core is std + syn (+ blake3 for
// the intake row identity); the `SteerGuidance` builder rides `hosted_expert`
// (T1) — so the feature implies it rather than duplicating the payload law.
#[cfg(feature = "steer_retry")]
pub mod steer_retry;

// Plan 202 R3a — the code-egress consent scope moved here from
// `hosted_expert` (R2): the seat-rerank client joins as the second
// consumer of the SAME scope (one env, one spelling, one taxonomy —
// the `llm_spend` ANY-of-consumers gate shape). Pure std.
#[cfg(any(feature = "hosted_expert", feature = "seat_rerank"))]
pub mod code_egress;

// Plan 333 T4 — the per-repo consent scope (the hosted fix path's third
// consent surface; the memo item-2/5 words). Pure std + blake3 + serde_json;
// the dispatch consults the injected decision. DARK until the Phase B
// ENABLE flip (`repo_consent::ENABLED`, the pin test holds it at false).
pub mod repo_consent;

// Plan 202 R3a — SeatRerankClient: the RERANK half of the escalation
// chain (the candidates-exist arm). The L0–L3 candidates become the
// seat's `options`; the hosted instinct `Ext` seat picks or abstains;
// abstain => the modelless answer stands. Std-only HTTP/1.1 over the
// serve edge's `/decide` envelope (the riir-agents decision_client
// shape — a decision-plane edge, not an LLM leg; no riir-llm, no ureq).
// The echo-is-the-trust-anchor contract + L4 invariant 3 (a pick can
// only ever name a candidate we sent) + the shared code-egress consent
// + a required deadline. Opt-in (arming is the manifest's, at the R6
// wiring). The instinct-side gate: riir-instinct
// tests/ext_seat_rerank_gates.rs (the seat half of the contract).
#[cfg(feature = "seat_rerank")]
pub mod seat_rerank;

// Issue 051 — groq-first free-tier LLM routing + the groq→infron→CF
// provider ladder (the `router` submodule, additionally gated on
// `cf_workers_ai` — it composes CfClient as the paid fallback leg).
// Issue 124: the wire mechanics (OpenAI-compatible URL/body/parse, the
// qwen3 `/no_think` mitigation, failure classification, both timeout
// ceilings, bearer hygiene) are the `riir-llm` leaf — this module keeps
// env resolution + the WINDOWED ladder policy (rate-limited legs disable
// for the whole window; the leaf's ladder is stateless per attempt) +
// the providers ledger contract. GROQ_API_KEY absent → the ladder starts
// at the next free leg (infron, Issue 106) or pure-CF when no free key
// is set — byte-identical legacy paths. See `.issues/051_groq_first_
// free_tier.md` (removed; git history) + `.issues/106_infron_free_leg.md`
// + `.issues/124_riir_llm_leaf_repoint.md`.
#[cfg(feature = "groq_first")]
pub mod groq;

// Bench 669 consumer adoption (Plan 016): the input-scope gate at the heal()
// seam. `ScopeModel` wraps katgpt-core's `contrastive_scope` primitive — the
// 2D extension of the Issue 030 relevance gate (rule coverage × input scope).
// Opt-in and inert without an installed model.
#[cfg(feature = "contrastive_scope")]
pub mod scope_model;

// ── issue 088: the kat service plane moved to the riir-kat repo ──────────
// The whole plane (protocol tier + client plane + transports) now lives in
// the sibling leaf crate; these re-exports preserve EVERY historical path
// (`riir_refine::kat_meter`, `crate::kat_redact`, `bin/heal.rs`'s ~40 refs,
// the integration tests) bit-identically. Gate-match = the historical root
// availability, mapped onto the member's tier features (root kat_service →
// member client tier; root kat_transport → member kat_transport tier;
// refill/consent need BOTH). Keepers below (sync_payload, pending
// estimator, promotion) stay healer-side: they import traj_store/score_bench.
// Issue 088 re-export plane (see the block comment above). Issue 221 (the
// crates.io lane): the UNGATED protocol tier is VENDORED in-repo
// (`src/katplane/` — provenance headers name the riir-kat sha; golden pins
// in tests/katplane_parity.rs) so the default build carries ZERO private
// deps. Public paths unchanged (`riir_refine::kat_redact` etc. resolve to
// the vendored modules). The GATED client tier below still rides the
// optional `riir-kat` dep (`kat_service`/`kat_transport`/`points` imply
// it); keepers (sync_payload, pending estimator, promotion) stay
// healer-side: they import traj_store/score_bench.
#[path = "katplane/kat_redact.rs"]
pub mod kat_redact;
#[cfg(feature = "kat_service")]
pub use riir_kat::{
    kat_account, kat_account_client, kat_admin_client, kat_adoption, kat_burn_client,
    kat_claim_v1_client, kat_fixstat_client, kat_genesis_client, kat_identity, kat_keyset_client,
    kat_lease_client, kat_meter, kat_pay_client, kat_payreq_client, kat_protocol_account,
    kat_protocol_admin, kat_protocol_burn, kat_protocol_fixstat, kat_protocol_genesis,
    kat_protocol_lease, kat_protocol_migrate, kat_protocol_migrate_tally, kat_protocol_pay,
    kat_protocol_payreq, kat_protocol_replay, kat_protocol_stake, kat_protocol_tuna_airdrop,
    kat_protocol_v2, kat_protocol_vote, kat_protocol_wetrun, kat_replay_client, kat_stake_client,
    kat_tuna_admin_client, kat_vote_client, kat_wetrun,
};
#[cfg(all(feature = "kat_service", feature = "kat_transport"))]
pub use riir_kat::{kat_consent_client, kat_protocol_consent, kat_refill};
// Issue 203: the corpus-lease client is ALSO the points posture's module —
// the lease READ half (store, manifest, `run_lease_read_phase`, the
// `lease_http` HttpLeaseTransport) is points-free by law. Mirrored at the
// same path (the issue-088 mirror law); `not(kat_service)` avoids a
// duplicate-name clash when both features ride.
#[cfg(all(feature = "points", not(feature = "kat_service")))]
pub use riir_kat::kat_lease_client;
// The unit vocabulary (MicroKat/WholeKat + the µ constants) is feature-free
// by construction — vendored in-repo at issue 221 (see the katplane block
// above); the Plan 035 T3 newtype adoption makes the UNGATED footer a
// consumer, so the root module stays ungated (the machine-local trio's
// posture).
#[path = "katplane/kat_units.rs"]
pub mod kat_units;
// The ungated machine-local trio + the free-tier protocol plumbing:
// vendored at issue 221 (see the katplane block above) — the consent-module
// rule (`config`/`--info` work in every feature build) holds over the
// in-repo copies.
#[path = "katplane/kat_mining_consent.rs"]
pub mod kat_mining_consent;
#[path = "katplane/kat_service_urls.rs"]
pub mod kat_service_urls;
#[path = "katplane/kat_soft_gate.rs"]
pub mod kat_soft_gate;
// The state-stamp module (riir-kat Issue 003 T1/T2): feature-free protocol
// tier — vendored at issue 221 (see the katplane block above). kat_net_pin
// rides the same ungated posture (Issue 003 T9 consumer half: the pin is a
// BUILD property — the version stamp and the URL seam read it in every
// feature build).
#[path = "katplane/kat_net_pin.rs"]
pub mod kat_net_pin;
#[path = "katplane/kat_service_config.rs"]
pub mod kat_service_config;
#[path = "katplane/kat_state_stamp.rs"]
pub mod kat_state_stamp;
// Issue 221 P2: the UA's consumer-tag half — the one UNGATED `riir_kat` use
// the P2a vendoring left (`main()` installs it at every posture). The ureq
// apply/TOTP/signer arms stay riir-kat-side (their consumers are kat-gated).
#[path = "katplane/kat_ua.rs"]
pub mod kat_ua;
// Issue 221 P2b: the modelless retrieval substrate the structural matcher
// consumes — vendored from riir-neuron-db (bm25.rs — the production Bm25Index
// the floors were pinned under) + riir-rag's modelless slices (embedder/
// query/chunker/ast_chunker). UNGATED: the publish posture's matcher path
// runs on this substrate; the private-dep extras (bonsai dense, traj_store)
// keep their own feature gates and sibling imports.
#[path = "ragplane/mod.rs"]
pub mod ragplane;

// Issue 003 T4 (the refine half): the `config adopt-state` engine — the
// explicit, per-file migration command for pre-split network-blind state.
// Ungated (the consent-module rule: `config` works in every feature build;
// the oracle's network reads are the bin layer's to gate).
pub mod kat_adopt;

// riir-dapps Proposal 004 Half 1: the work-stats sharing consent — the
// THIRD consent plane beside mining, deny-by-default (Unset refuses; only
// OptedIn pushes — the deliberate inverse of kat_mining_consent's Unset).
// Ungated in-crate (the consent-module rule: writable in every feature
// build); client-LOCAL state, so not in the riir-kat leaf — the record
// resolution delegates to kat_mining_consent::default_dir so the account
// dir cannot drift between planes. Fix-path push half lands with the
// Proposal 004 Half-2 server route.
pub mod kat_stats_consent;

// riir-dapps Plan 045 Phase A (Proposal 008 §2): the first-join environment
// choice — `--mine` / `login` with NO service config offers devnet
// (default) / mainnet once, recorded through the EXISTING `config set`
// record (`service_url.json`). Ungated in-crate (the consent-module rule:
// `--mine` is the join command in every feature build); `testnet` is never
// offered (host torn down 2026-10-03 — the `config set` alias stays valid
// for wire compat); `DEFAULT_SERVICE_URL` never moves (the QR-goldens law).
pub mod kat_join;

// riir-refine Issue 276 (sprint!462 T3, owner call): the riir.ai identity
// gate — `login` + every account-signing path refuses a non-riir.ai service
// host before any network call (dapps never share an identity; the measured
// cross-instance passkey incident). Ungated: a pure host classifier over the
// katplane host helpers, compiled in every build; the CLI entries invoke it
// where the kat plane exists.
pub mod identity_gate;

// riir-dapps Plan 050 S1.11 (the devnet→mainnet corpus PR lane's client
// half): the refine-integrated PR builder + submitter — the S1.0
// auto-rebase, the golden-pinned wire mirror (three-way: dapps lib +
// Python builder + this module; riir-dapps is NOT a dep — the
// `kat_lease_client` mirror law), the T2b per-pair stamps, the T10
// attested-intent gates, and the draft/submit ladder with its
// idempotent-resume semantics. Pure + signing halves ride `kat_service`
// (the ed25519 signing key is the dedicated `--gen-corpuspr` class);
// the network half is inner-gated `kat_transport` (the release set
// carries both — the lane rides the release train, riir-kat Issue 003
// T15's row).
#[cfg(feature = "kat_service")]
pub mod kat_corpus_pr;

// riir-dao Proposal 001 T4 (the `account migrate` CLI plane): the census
// preflight (report-only, E-3's gate), the dual-signed filing (the OLD
// key via the explicit per-invocation `--old-key` path — the env var is
// NEVER a signing source, the measured T-PREFLIGHT finding), the status
// read, and the proposal-issue vote hint (Issue 183). Signing/census halves ride
// `kat_service`; the network half is inner-gated `kat_transport` (the
// kat_corpus_pr law); the PoW measure reaches riir-auth through
// riir-kat's re-export (the member carries the dep, never a direct edge).
#[cfg(feature = "kat_service")]
pub mod kat_migrate_client;

// Issue 188 (the NORMAL-user migrate lane): the device-flow proof consumed
// as a value, the auto provider-bind when the new key is unlisted (the
// Issue-146 proof, automatic), the `.keys` listed-check, and the
// browser-first venue — the orchestration injectable end to end so the
// gate battery runs hermetic. The device transport itself is the leaf's
// tested unit (`github_device_login`); this lane takes its OUTCOME. The
// recovery/bind routes + the ureq `.keys` source ride `kat_transport`.
#[cfg(feature = "kat_transport")]
pub mod kat_migrate_normal;

// riir-dapps Proposal 009 §9 / issue 129 (owner-mandated 2026-10-17): the
// marketing TUNA airdrop ADMIN hand — `cargo refine get|send <amt> tuna`
// orchestration over the leaf's `kat_tuna_admin_client` (the listing,
// the unique-hash mandate resolution, the signed batch, the receipt).
// The operator's two secrets (TUNA_CAN_OPENER_KEY + the ops bearer) are
// read from the env and refused PRE-NETWORK when missing, never echoed.
// Gate: `admin` (implies kat_transport → kat_service). NEVER in the
// release set.
#[cfg(feature = "admin")]
pub mod tuna_admin;
// riir-dapps Plan 058 T7: the owner's admin hand under the gen-2 posture —
// `cargo refine admin call <GET|POST> <path> [--body f] [--totp <code>]`
// (owner-signed + TOTP; the gen-1 bearer without --totp) and the owner
// signer the airdrop verbs share. Gate: `admin`, NEVER in the release set.
#[cfg(feature = "admin")]
pub mod admin_call;

// Proposal 005 Phase 0 T0.3 (Plan 027): the sync payload schema — the
// versioned NDJSON serialization contract over TrajStore rows (header +
// gated rows + BLAKE3 batch commitment + the account-key Ed25519 signature
// over the header — v2, riir-dapps Issue 008; the receiver's redact-version
// floor gates the ATTESTED version and the submitter is derived from the
// signed key). Behind BOTH kat_service AND latent_retrieval: it consumes the
// redaction gate (kat_service) and the TrajRowDoc wire source
// (latent_retrieval — the store's riir-neuron-db dep). kat_service alone
// stays dep-light; CI covers the combo standing (Layer 5b --lib
// --all-features + Layer 5c's integration binary). The points posture
// (2026-12-26, the post-join backlog lane) builds it too: the payload
// builder is pure (serde + blake3 + the account Ed25519 key the points
// plane already holds) — the kat lane keeps no monopoly on the wire.
#[cfg(all(
    any(feature = "kat_service", feature = "points"),
    feature = "latent_retrieval"
))]
pub mod kat_sync_payload;

// Proposal 005 Phase 0 T0.4 (Plan 028): the pending-record estimator — the
// local, deterministic partition of TrajStore rows by proof reachability
// (blocked / pending-unsynced / synced-awaiting) against the last-synced
// watermark, + the caveat-#15 service-credit renders (never a $ beside an
// accrual). Same dual gate as the payload module: it consumes the gate
// (kat_service) + TrajRowDoc/PayloadRow (latent_retrieval). Phase 1 T1.6's
// `sync` command composes `SyncWatermark::from_payload` + `estimate_pending`;
// nothing here touches the network or the clock (pure by construction).
// The dual gate rides the payload module's (the points posture's sync
// consumes the same estimator surface).
#[cfg(all(
    any(feature = "kat_service", feature = "points"),
    feature = "latent_retrieval"
))]
pub mod kat_pending_estimator;

// Proposal 015 Phase 2 (Plan 127): the replay-endorsement ENGINE — the
// toolchain fingerprint, the pinned single-item rate rule (the determinism
// law two agreeing verifiers depend on), and the step-0 canary hash check
// over one leased item. Gated with the ORACLE's own gates (clippy_verify
// for the instrument + latent_retrieval for the `draft` tree it lives in);
// the wire types come from the riir-kat protocol tier — WHICH NEEDS THE
// OPTIONAL riir-kat DEP ACTIVE: `clippy_verify` + `latent_retrieval` alone
// (the uncontaminated_g1 posture) activate no feature that pulls it, so
// kat_service joins the gate (the minimal dep-activating conjunct,
// `"riir-kat/client"`; kat_transport implies it — issue 221 P2b-gate
// finding: the module failed to compile exactly where its test row
// pointed). The command orchestration (`cargo refine replay`) lives in the
// bin and adds the kat_transport gate on top.
#[cfg(all(
    feature = "clippy_verify",
    feature = "latent_retrieval",
    feature = "kat_service"
))]
pub mod kat_replay;

// (issue 088: `kat_lease_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_stake_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_vote_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_payreq_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_account_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_consent_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_burn_client` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_soft_gate` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_wetrun` moved to the riir-kat repo — see the
// re-export block above.)

// (issue 088: `kat_refill` moved to the riir-kat repo — see the
// re-export block above.)

// Proposal 005 Phase 2 T2.4 (Plan 042): the score-bench promotion gate
// for network-learned corpus candidates — the frozen bench runs BEFORE any
// candidate enters the local overlay (Certified on pass; Withdrawn is
// ABSORBING on post-hoc regression — the §Mining #4 poisoning defense),
// with trial runs strictly isolated from the score history. Behind BOTH
// kat_service (the candidate channel's surface) AND score_bench (the
// frozen bench + oracle); both are opt-in — the default build is
// untouched. Widened to the points posture with its run-overlay consumer
// (issue 203's lease-to-points migration completed — the producer cfg the
// consumer widening missed; the points+score_bench combo posture did not
// compile from 2026-11-05 until this fix).
#[cfg(all(
    any(feature = "kat_service", feature = "points"),
    feature = "score_bench"
))]
pub mod kat_promotion;

// Plan 019 T4.3: the neuron-db trajectory store — the DURABLE backend for
// `--fix-compile` self-evolution (LocalKvStore encrypted WAL + BM25 + the
// 8-D sigmoid-dot latent axis). Behind `latent_retrieval` (the dep-light
// default keeps the memory.json envelope — one active backend per build,
// no dual-write drift).
#[cfg(feature = "latent_retrieval")]
pub mod traj_store;

// riir-train Issue 722 T1: the landing-evidence `ev:` capture — the
// store-write-time freeze the i677 successor verdict adopted. Same store,
// same gate, own key family; the demote env + the write-once/cap laws live
// in the module doc.
#[cfg(feature = "latent_retrieval")]
pub mod traj_evidence;

// Issue 232 T1 (Research 495): the consumed-window ledger — which outcome
// windows each selection consumed + the reuse counter, report-only (a
// reused window's re-validation verdict is UNDECIDABLE, never a refusal).
// The traj-store hook composes this with `latent_retrieval`.
#[cfg(feature = "consumed_window_ledger")]
pub mod consumed_window;

// Issue 232 T2 (Research 495): the half-split agreement readout — the
// corpus-is-the-model scorer built once per corpus view (trigger A =
// buggy_code, resolution Q = fixed_code) over a neutral probe set;
// report-only (T3's multiplicity predicate owns any arming).
#[cfg(feature = "half_split_agreement")]
pub mod half_split;

// Issue 242 (the iWSP text-bottleneck rebuild audit): the rule-rebuild
// description-fidelity lane — the frozen 30-rule paired audit, the
// alpha-normalized + compiled + authored-tests scoring, the replay/hosted
// writer seam. Report-only; the hosted run stays owner-gated.
#[cfg(feature = "rule_rebuild_audit")]
pub mod rule_rebuild_audit;

// Issue 274: the subagent rebuild arm — the fresh-agent-session protocol's
// prompt emission (the committed prompt manifest) + the file-ingest writer.
// Report-only; never counts as arming 242's seat-bound T1; no credential.
#[cfg(feature = "rule_rebuild_audit")]
pub mod rule_rebuild_subagent;

// Issue 232 T3 (Research 495): the multiplicity-gated arming predicate —
// L1's ordering law: arms fire only past a locally measured knee
// (encounter-mass median, integer-exact), sigmoid over the unit's own
// counter (never softmax); 1-pass surfaces (the chain/quorum shape) never
// arm — the fence is the same law's negative direction. Report-only; the
// traj-store surface feed composes `latent_retrieval`.
#[cfg(feature = "multiplicity_gate")]
pub mod multiplicity_gate;

// Issue 232 T4 (Research 495): the source-case-first gate — L3's law: a
// candidate that does not improve on the data that generated it carries
// no held-out value. NoOp + Uphill declines (mechanical, exact-integer,
// no thresholds); the confusion readout weighs verdicts against lived
// outcomes; report-only (the preregistered G2 bar owns any wiring).
// The store/corpus feed composes `latent_retrieval`.
#[cfg(feature = "source_case_gate")]
pub mod source_case;

// Issue 232 T5 (Research 495): the two-signal composition — L5's law: a
// lone held-out window never reverses an armed lane alone. A commit
// needs BOTH the fresh window (T1) AND a failed arming premise (T3's
// own consult — no new threshold); probes evaluate on side state and
// the serving artifact mutates ONLY through the committed write path.
// Report-only; the real-surface lane composes
// all(two_signal_composition, multiplicity_gate,
// consumed_window_ledger, latent_retrieval).
#[cfg(feature = "two_signal_composition")]
pub mod two_signal;

// Issue 089 T1+T2: the learnability-frontier band report — per-rule
// r/f/n/p̂/LCB₅ + band-mass + saturation candidates, PURE arithmetic over
// outcome counters (store-free, ungated so lib tests cover it at default
// features; the `--frontier-report` CLI half in bin/heal.rs feeds it
// `learn_rows()` under `latent_retrieval`). Report-first, gate-later
// (R135/Bench 047 law: no admission gate wires until the report proves
// band-mass is predictive).
pub mod frontier_report;

// Issue 156 — the state-level rescue-trajectory mining filter (FlyBy
// Algorithm 1, Research 609 §2.6): the b0=0 ∧ bd≥3 keep predicate, the
// shallowest-sufficient-depth vocabulary, the keep-set BLAKE3 hash, and the
// `--misses` rescue-band section. UNGATED pure arithmetic over counters
// (the frontier_report precedent — lib tests cover it at default features);
// the durable tallies live on the traj_store row (gated) and the arm-H lane
// (`fixer_regate --arm H`) is the miner. AUGMENT-ONLY: the agreement VETO
// stays the acceptance authority — this can only narrow.
pub mod rescue_mine;

// Issue 190 T11 — the free-for-open-source-repositories posture: a run over
// an open-source repo (licence file or public-forge origin, fail-open) stands
// the billing planes down. Ungated: the verdict is consulted only by the
// kat-gated call sites, so a charitable build carries it inert.
pub mod repo_free;

// Issue 134 T1 — the compiled rule→domain table, moved UNGATED from
// kat_sync_payload (which re-exports it at its historical path): the
// demonstrability column + the score-bench lane project through the SAME
// table without the kat_service dep tree. Pure in-memory read; lazily
// built, zero cost when unused.
pub mod rule_domains;

// Issue 122 PoC: the PowerPlay frontier miner — modelless, deterministic,
// zero-LLM generator that constructs the simplest fixtures the current
// fix-rule corpus cannot repair, verifies them with the real clippy oracle
// only, and commits admissible rows (unsolved-before / solved-after /
// prior-rows-green / exactly-once) with band evidence for the Issue-089
// gate. Opt-in (PoC pending its GOAT); implies `score_bench` (the heal
// fixpoint + ComponentOverride substrate) + `clippy_lints` (the stock
// regression rows). Never touches `build_seed_corpus()` (the freeze-table
// law). The real-clippy e2e: `examples/frontier_miner.rs`.
#[cfg(feature = "frontier_miner")]
pub mod frontier_miner;

// Issue 107 T1: the fixseq horizon report — lead-k linear decodability of
// Proposal 024 Phase A (issue 178): the meta level's instrument — one
// bounded history row per `--fix` campaign (posture in, verdicts out), the
// demote-only env, the `--blueprint-report` renderer with the posture↔verdict
// audit split, the necessity→demotion-suggestion join (report-only), and the
// pre-registered volume close. Ungated (always-on with demote; the G1 law);
// report-first, gates nothing, replaces no Level-1 surface.
pub mod blueprint;

// Research-649-fusion record artifact (issue 206, test-side PoC of tasks 1+2):
// per-rule drive×gate-stage×failure-class bindings, BLAKE3-digested and
// corpus-epoch-keyed, stale-refusing (the sst_certified::verify_against
// shape). Inert until the corpus half (arm-A writer + score-bench referee)
// wires it; nothing here mutates the corpus.
pub mod corpus_binding;

// The c′ referee (issue 209): telemetry before/after + structural-identity
// certificate for single-rule corpus-note edits — the delegated-owner verdict
// on 206's structurally-UNDECIDED fixture bench. Store-free arithmetic over
// the AttemptRow view (the durable-store mapping is the one gated seam);
// four pinned states (PASS / FAIL / PENDING / UNDECIDED-by-starvation),
// Beta-LCB95 via katgpt-core best_belief_score, DiD control arm.
pub mod corpus_referee;

// Attempt outcomes over the `.refine/fixseq/` ring (AUC(k) vs the base and
// history-aggregate floors, LORO-held-out ridge readout). Pure stats over
// the ring's jsonl wire shape, ungated so lib tests cover it at default
// features. Report-first, gates nothing (the frontier-report law); refuses
// green zero on empty/blind/single-class populations.
pub mod horizon_report;

// Issue 256 T0/T1: the fix-trajectory early-read census core (report-only;
// the `fix_trajectory_census` example is the thin printer) — the DoM
// early-read LORO probe + the katgpt-core closure_audit macrostate arm
// (feature `fix_trajectory_census` forwards `katgpt-core/closure_audit`)
// over the SAME rings horizon_report loads. Refuses typed on
// empty/single-attempt/single-class corpora — never a green zero.
pub mod fix_trajectory_census;

// Issue 128 (T1-T4): the fixseq cascade-law + derailment-index report — the
// Traverse/Scout long-horizon failure statistics (arXiv:2609.17930, Research
// 200) over the SAME ring jsonl horizon_report loads. Counting over labeled
// steps, no judge, no training; Wilson CIs; the G4 KS-vs-point-mass guard.
// Pure stats, ungated (the horizon_report law); report-first, gates nothing,
// wires nothing (G3); refuses green zero on empty / no-transition
// populations.
pub mod fixseq_stats;

// Issue 107 T2: the span-shape embedding — the producer behind the fixseq
// ring's embedding column. Hashed unigram+bigram bag over the span's
// ORIGINAL trigger text, signed, L2-normalized, i8-quantized. Write-time
// capture (the latent-encode-at-capture rule: the site's bytes drift as
// fixes land — offline re-embed would read the WRONG bytes). Ungated,
// zero new deps (blake3 is unconditional); consumed by the driver
// (rustc_errors, write) and mirrored by horizon_report's RingLine (read).
pub mod span_embed;

// Issue 140 T1+T2 (RLTL;DR, arXiv:2609.37633 — .research/228): the modelless
// insight distiller (deterministic template over the structured verifier
// diagnostic — the paper's generator-identity ablation licenses this: verifier
// access is the signal, not who writes the sentence) + the abstraction-level
// admission predicate (L1: one-sentence GENERIC insights transfer cross-task;
// episode-bound literals are label noise). Pure text functions, std-only,
// ungated so lib tests cover it at default features. T3 (CompileDriver wiring
// + the ordering control arm) consumes this; the riir-train tuple miner
// (Plan 432 T0.4) re-implements the ~50-line predicate locally — boundary-
// forced copy, cross-referenced here.
pub mod insight;

// Plan 124: the config-hygiene audit — intake classes A + B as a report
// lane (`--config-audit` in bin/heal.rs). Pure syn analysis over the scanned
// file set, zero new deps, ungated so lib tests cover it at default
// features. Report-first, gates nothing (the frontier-report law).
pub mod config_audit;
pub mod orphan_report;
// P78 (2026-10-20): the ONE directory-name prune convention shared by the
// scanner walks (suggest/fix span_source walk, the name-matched Dockerfile
// walk, the config-audit walk) — ungated so the feature-free config-audit
// lane and the latent-retrieval-gated draft walk consume a single
// definition. Found live when the reflex sweep walked a custom
// CARGO_TARGET_DIR (`target-cuda-w2`) and scanned build-script output.
pub mod scan_prune;
// Intake class P22: the platform-dead_code decl-vs-use cfg lattice —
// items whose every use sits inside a platform gate the declaration
// lacks (the NEON_U8 class no single-platform CI matrix can see).
pub mod platform_audit;

// Issue 119: the corpus coverage-debt sweep — clippy's LIVE lint surface
// (derived from the installed driver, never hand-typed) diffed against the
// clippy_lints corpus + the compiled fix set. Report-first, gates nothing
// (the frontier-report law); refuses on a blind derivation or an
// uncompiled corpus rather than reporting a flattering zero. Pure over its
// inputs — the driver spawn + manifest read live in the `--coverage-report`
// CLI half — so lib tests cover it at default features.
pub mod corpus_coverage;

// Plan 134 T2.1: the frame-time budget tier — the measurement VERDICT half
// of the shader_perf domain, consuming riir-shader's capture-side
// `<capture>.frames.json` sidecars (schema riir_shader_frame_time_v1):
// per-effect p50/p90 vs the carried budget + the pre/post A/B diff with
// warmup-parity and pairing-uniqueness evidence guards. Ungated (the
// corpus_coverage/horizon_report law): pure over its inputs, no domain
// machinery, lib-tested at default features, the CLI arm works on every
// feature build. Report-first, gates nothing; refuses exit 1 on a blind
// scan — never a flattering partial (the frontier-report law).
pub mod frame_time_report;

// Issue 116: the corpus-truth delta surface — lints the compiled FIX lane
// can write that the LEASED suggest corpus cannot rank yet. Names the seam
// (`[no corpus rule]` means "not leased yet" here, "unsupported" there),
// never closes it: the split is load-bearing. Pure over its inputs, silent
// on an empty delta.
pub mod corpus_delta;

// katgpt-rs Issue 983 T1 — the heal-lane corpus-gap event, the FIRST
// consumer of katgpt-core's `coverage_manifest` substrate (the opt-in
// `coverage_gap_event` feature forwards it). Stamps the clippy corpus's
// coverage of the installed driver's lint surface ONCE per epoch (F2), in
// the versioned canonical encoding, persisted digest-cross-checked;
// partitions a run's `[no corpus rule]` anchors three ways — freshness
// (corpus-covered, the Issue-116 seam, NOT events) / gap (the manifest's
// gap set → mining-intake rows) / unknown (out of scope, counted loud) —
// never pooled; and emits content-addressed intake rows into
// `.refine/misses/corpus-gap/` (the `--misses` queue the issue names).
// Report-only first: exits unchanged, never gates a fix (the frontier-report
// law); the substrate stays opt-in pending a real-corpus GOAT cell.
#[cfg(feature = "coverage_gap_event")]
pub mod corpus_gap;

pub mod downstream_hint;
/// The misses-bundle exchange — cross-rig sync for the UNFIXED authoring
/// queues. Ungated: every build can export/merge (the fleet law — a rig
/// without a domain feature can still move another rig's queue rows).
pub mod misses_sync;
pub mod scope_hint;

// The KAT run footer (2026-09-13 redesign): the glanceable 3-line billing
// readout that replaced the two `summary_line()` walls in bin/heal.rs —
// reading-rounded numbers, a Braille fuel-gauge over the grant projection,
// a state-aware sync line. Pure presentation over ledger primitives, so
// lib tests (incl. the visual `-- --nocapture` print) run at default
// features; the canonical 6-decimal shapes stay in riir-kat's `render_kat`.
pub mod kat_footer;

// Plan 014: clippy-bench — the frozen real-code healing bench + SVG score
// history. Measures the PRODUCTION `--fix` path (bounded-fixpoint proposers)
// against real-`cargo clippy` ground truth on frozen fixtures mined from
// pre-sweep sibling commits; appends to `.benchmarks/score_history.jsonl`
// and renders `.benchmarks/score_history.svg`. Opt-in: needs the oracle
// (clippy_verify) and the cargo-refine fix-path surface (latent_retrieval).
#[cfg(feature = "score_bench")]
pub mod score_bench;

/// Plan 356 A1 — PAV (process-advantage) dataset curation for the L4
/// fixer: (prefix, MC-Q) pairs over the frozen score-bench spans, the
/// `.refine/` store, and extra miss dumps. The GPU half (daemon rollouts)
/// runs via `examples/pav_data_curate.rs`; the module + tests are CPU.
#[cfg(feature = "pav_data")]
pub mod pav_data;

/// Behavioural equivalence for candidate fixes (Plan 336 T5.1/T5.3's named
/// blocker). Always compiled: it is CPU-only, needs no model, and a promotion
/// gate must not be able to skip it via a feature flag.
pub mod behavioural_equivalence;

/// Plan 462 T5.1 — the behavioral-divergence intake (the flywheel's
/// evidence leg; the corpus-gap row shape, one lane of the same
/// `--misses` tree). Lives behind `behav_verify` — the rows can only be
/// produced by a build that runs the behavioral leg.
#[cfg(feature = "behav_verify")]
pub mod behav_intake;

// ── Back-compat re-exports (preserve pre-refactor API names) ───────────────
// These type aliases + re-exports keep existing call sites compiling unchanged
// after the Plan 001 Phase 1 framework refactor.

/// Back-compat: `ClippyTernaryDrafter` = `TernaryDrafter` (Plan 001 rename).
pub type ClippyTernaryDrafter = drafter::TernaryDrafter;

/// Back-compat: `ClippyAdaptiveDrafter` = `AdaptiveDrafter` (Plan 001 rename).
pub type ClippyAdaptiveDrafter = adaptive_drafter::AdaptiveDrafter;

pub use adaptive_drafter::AdaptiveDrafter;
pub use corpus::Corpus;
pub use domain::{HealDomain, HealEntry};
/// Back-compat: re-export drafter types at the old paths.
pub use drafter::{DraftSource, DraftedFix, TernaryDrafter};
pub use embedder::{Direction, EMBED_DIM, embed, embed_into};
pub use pruner::RustAnalyzerPruner;

// ── Clippy domain re-exports (behind `clippy_lints` feature, default-on) ──
#[cfg(feature = "clippy_lints")]
pub use domains::clippy_lints::{ClippyFixEntry, ClippyLintDomain};

/// Back-compat: `ClippyCorpus` = `Corpus<ClippyLintDomain>` (Plan 001 rename).
#[cfg(feature = "clippy_lints")]
pub type ClippyCorpus = Corpus<ClippyLintDomain>;

/// Back-compat: `build_seed_corpus` builds the clippy seed corpus.
#[cfg(feature = "clippy_lints")]
pub use domains::clippy_lints::corpus::build_seed_corpus;

/// Back-compat: `ClippyVerifier` (behind `clippy_verify`).
#[cfg(feature = "clippy_verify")]
pub use domains::clippy_lints::verify::{ClippyVerifier, ClippyVerifyResult};

// ── rust_perf domain re-exports (behind `rust_perf` feature, default-on) ──
#[cfg(feature = "rust_perf")]
pub use domains::rust_perf::{PerfParseVerdict, PerfRule, RustPerfDomain};

/// Back-compat: `build_perf_seed_corpus` (behind `rust_perf`).
#[cfg(feature = "rust_perf")]
pub use domains::rust_perf::corpus::build_perf_seed_corpus;

/// `rust_perf` verifier (behind `rust_perf_verify`).
#[cfg(feature = "rust_perf_verify")]
pub use domains::rust_perf::verify::{PerfVerifier, PerfVerifyResult};

/// `rust_perf` bench validator (behind `rust_perf_bench`).
#[cfg(feature = "rust_perf_bench")]
pub use domains::rust_perf::bench::{
    BenchOverall, BenchSpec, BenchVerdict, NotBenchable, ParetoVerdict, PerfBenchValidator,
    SizeOutcome, SizeResult,
};

// ── kernel_opt domain re-exports (behind `kernel_opt` feature, opt-in) ────
#[cfg(feature = "kernel_opt")]
pub use domains::kernel_opt::{KernelCategory, KernelOptDomain, KernelRule, KernelVerdict};

/// Back-compat: `build_kernel_seed_corpus` (behind `kernel_opt`).
#[cfg(feature = "kernel_opt")]
pub use domains::kernel_opt::corpus::build_kernel_seed_corpus;

/// `kernel_opt` corpus category wiring (Plan 003) — category → `rule_ids` mapping + grouped corpus builder.
#[cfg(feature = "kernel_opt")]
pub use domains::kernel_opt::corpus::{KERNEL_CATEGORIES, build_corpus_categorized};

/// `kernel_opt` expert router (behind `kernel_opt`).
#[cfg(feature = "kernel_opt")]
pub use domains::kernel_opt::router::{
    ACTIVITY_DIM, AXIS_DTYPE, AXIS_HW, AXIS_IS_ATTENTION, AXIS_IS_FUSION, AXIS_IS_IR_TRANSFORM,
    AXIS_K, AXIS_M, AXIS_N, KERNEL_EXPERT_NAMES, KernelExpertRouter, NUM_KERNEL_EXPERTS,
    build_activity,
};

// ── sec domain re-exports (behind `sec` feature, opt-in) ──────────────────
#[cfg(feature = "sec")]
pub use domains::sec::{SecDomain, SecFamily, SecRule, SecVerdict, UnsafeCounts, count_unsafe};

/// Back-compat: `build_sec_seed_corpus` (behind `sec`).
#[cfg(feature = "sec")]
pub use domains::sec::corpus::build_sec_seed_corpus;

// ── docker domain re-exports (behind `docker` feature, default since 2026-08-28) ────────────
#[cfg(feature = "docker")]
pub use domains::docker::{
    DockerDomain, DockerFamily, DockerRule, DockerVerdict, SyntaxVersion,
    refuses as docker_refusals,
};

/// The docker seed corpus (behind `docker`).
#[cfg(feature = "docker")]
pub use domains::docker::corpus::build_docker_seed_corpus;

// ── dist domain re-exports (behind `dist` feature, default since 2026-09-13) ─────────────────
#[cfg(feature = "dist")]
pub use domains::dist::{
    DistContext, DistDomain, DistFamily, DistRule, DistVerdict, ProfileKnobs,
    refuses as dist_refusals,
};

/// The dist seed corpus (behind `dist`).
#[cfg(feature = "dist")]
pub use domains::dist::corpus::build_dist_seed_corpus;

// ── shader_perf domain re-exports (behind `shader_perf` feature, opt-in — Plan 134) ────────
#[cfg(feature = "shader_perf")]
pub use domains::shader_perf::{
    ShaderFamily, ShaderPerfDomain, ShaderRule, ShaderVerdict, StageSet, entry_stages,
    refuses as shader_refusals,
};

/// The `shader_perf` seed corpus (behind `shader_perf`).
#[cfg(feature = "shader_perf")]
pub use domains::shader_perf::corpus::build_shader_seed_corpus;

// ── ane domain re-exports (behind `ane` feature, opt-in — Plan 377) ────────────
#[cfg(feature = "ane")]
pub use domains::ane::{AneDomain, AneFamily, AneRule, AneVerdict};

/// The `ane` seed corpus (behind `ane`) — the `RuleDomains` registry consumes
/// this path spelling (the `corpus_domain`! macro convention).
#[cfg(feature = "ane")]
pub use domains::ane::corpus::build_ane_seed_corpus;

/// `kernel_opt` thermal router (behind `kernel_opt`).
#[cfg(feature = "kernel_opt")]
pub use domains::kernel_opt::thermal::{KernelThermalRouter, ThermalTier};

/// `kernel_opt` verifier (behind `kernel_verify`).
#[cfg(feature = "kernel_verify")]
pub use domains::kernel_opt::verify::{KernelVerifier, KernelVerifyResult};

#[cfg(feature = "ruliology_search")]
pub use ruliology_search::{RuliologySearch, ScoredCandidate};

pub use evolve::{EvolveConfig, LatentSkillEvolution};
pub use memory::{
    CommitmentStatus, EvidenceTier, FixTrajectory, LatentFixMemory, LatentQuery, ScoredTrajectory,
};
pub use recorder::EvolveRecorder;
pub use selection_entropic::{KL_BUDGET_LN2, solve_beta, tilt_advantages_into, tilted_weights};
pub use selection_tether::{
    DEFAULT_EMA_DECAY, DEFAULT_RHO, DEFAULT_WINDOW, TetherFit, TetherStats, fit_rho, sse,
};
pub use self_evolve::{HealPipeline, HealResult, HealSource, SelectionMode, TuneReport};

// Bench 669 consumer adoption (Plan 016).
#[cfg(feature = "contrastive_scope")]
pub use scope_model::{KAPPA, OUT_OF_SCOPE_DOCS, ScopeModel, THETA};

// Proposal 005 Phase 0 T0.5/T0.6 (Plans 023 + 024): the KAT meter + charge surface.
#[cfg(feature = "kat_service")]
pub use kat_meter::{
    CHARGE_CHANGELOG, CHARGE_MICRO_KAT_PER_MILLION_TOKENS, CHARGE_VERSION, ChargeState,
    FREE_TIER_GRANT_MICRO_KAT, KAT_WARN_REMAINING, KatCharge, KatMeter, METER_CHANGELOG,
    METER_VERSION, MeterState, count_word_tokens, kat_for_tokens,
};

// Issue 151: the secret-blind surface — scan, warn (suggest-only), blind.
// UNGATED: consumes the canonical scanner (also ungated at the base dep
// since T1) and is local-only compute — the config-audit precedent. The
// shareable-output rule lives in the module doc (no fingerprint, no
// finding bytes on stdout).
pub mod secret_blind;

// Proposal 005 Phase 0 T0.1 (Plan 025): the KAT account surface.
#[cfg(feature = "kat_service")]
pub use kat_account::{
    ACCOUNT_CHANGELOG, ACCOUNT_VERSION, AccountState, KatAccount, LoginOutcome, account_id_for,
    short_id,
};

// Proposal 005 Phase 0 T0.2 (Plan 026): the redaction-gate surface.
// UNGATED since Issue 151 T1 (verdict R1): the scanner is std+blake3-only
// compute on riir-kat's `redact` tier (enabled at the BASE dep — never
// `client`, which would drag the account/crypto plane into every build),
// so the secret-blind report lane and the reef P2 persistence scan consume
// the ONE canonical table at default features. The path set is the
// historical kat_service surface plus the ungated availability.
pub use kat_redact::{
    BlockReason, DEFAULT_MAX_SPAN_BYTES, Finding, FindingKind, GateDecision, LoadedPolicy,
    POLICY_FILE_NAME, REDACT_CHANGELOG, REDACT_VERSION, RedactionGate, RedactionLog, SpanOrigin,
    SyncPolicy, glob_match, redact, scan_secrets,
};

// Plan 005: latent retrieval surface (`--suggest` MVP).
#[cfg(feature = "latent_retrieval")]
pub use draft::{
    DomainId, DomainRouter, LatentMatcher, RuleIndex, RuleInfo, ScoredRule, SpanSuggestion,
    SuggestScratch,
};

// Plan 199 Phase 3: the WASM validator lane — bounded fix-validators as
// committed wasm32 modules executed in-process at µs class. Opt-in: the
// percepta wasm decoder/lowering dep rides `wasm_validator` only (default
// build stays dependency-light). Admission gate + fuel-bounded interpreter;
// the artifact build lane is the `wasm-validator-build` bin.
#[cfg(feature = "wasm_validator")]
pub mod validators;
