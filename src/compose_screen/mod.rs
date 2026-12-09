//! The `compose_screen` lane — the compose screen + assembled-fixture-evidence
//! machinery (Plan 453, the `FormalGen` distill — method note katgpt-rs
//! `.research/705`, consumer guide `.research/488`).
//!
//! Mechanize the `compose-not-merge` front over the rule corpus: rank rule
//! pairs by typed-interface signature + joint feasibility, price
//! composable pairs by assembled fixture evidence (Phase 3), and account
//! compose-mass on the score-bench (Phase 3).
//!
//! ## Phase-2 shape (this module)
//!
//! - [`signature`] — the typed interface per rule (existing metadata only;
//!   fixed alias table; no new collection).
//! - [`screen`] — typed match + joint feasibility; the verdict is typed
//!   five-way with the honest omission (`Undecidable`, never a silent
//!   pass).
//! - [`feasibility`] — the exact-rational joint leg: integer
//!   Fourier-Motzkin with the budget caps and the four-way typed verdict
//!   (the katgpt-rs Plan 643 hoist spec's Phase 2, refine-local first).
//! - [`constraints`] — the DECLARED posture/region rows (recorded
//!   adjudications typed into machine-legible data; shape stays
//!   machine-derived).
//! - [`report`] — the `--compose-report` surface: the fixture gates
//!   (G1/G2), the cost projection (G3), the ranked pair table, the omitted
//!   list. Report-only; demote `RIIR_REFINE_COMPOSE_SCREEN=0`.
//! - [`evidence`] — the `compose-evidence` surface (Plan 453 T3): the
//!   assembled-fixture-evidence arms (one compile per covered pair), the
//!   G4 agreement record, the compose-mass accounting, the mining-queue
//!   feed. Report-only; same demote switch.
//!
//! ## Boundary pins
//!
//! - No fix-dispatch actuation, no compile-gate bypass (the `fix_verify`
//!   lane stays ground truth at apply time), no grams seam trait, no Z3.
//! - The evidence-honesty downgrade (fixture batteries certify nothing
//!   about inputs they do not list) is Phase 3's G4; only the
//!   typed-interface + joint-feasibility legs carry a provable claim.

pub mod constraints;
pub mod evidence;
pub mod feasibility;
pub mod report;
pub mod screen;
pub mod signature;
