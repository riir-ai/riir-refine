//! Entries slice — Batch 565 (2026-12-21): the `joshuaswarren/neuralsplice`
//! mining batch (Plan 588 / Research 594 verdict YES B− corpus, gate session
//! `bfb63af5` r1 REVISE → r2 AGREE). ONE `kernel_opt` serving-control rule +
//! ONE count-neutral face folded on an owner in the same commit:
//!
//! - `engine-native-speculation-capability-delegation-refuses-double-speculation`
//!   (serving control, category D) — probe the engine's LIVE native-speculation
//!   status, delegate speculation to it, and never stack a second drafter.
//! - on `decayed-frequency-eviction-recency-tiebreak-route-protection`
//!   (`entries_gpu_10`) — the heat-EMA REPLAN shape: a full residency
//!   PERMUTATION (bytes never move) gated by relative-gain + min-steps
//!   hysteresis, with the ACTIVE plan re-scored against the current EMA
//!   (`capturedNow`) so staleness is measurable.
//!
//! Source: `joshuaswarren/neuralsplice` @
//! `149dc4d12baaf737a668f14c3f8d82ac52e8380a` (Apache-2.0, v1.0.0). Every
//! quote byte-verified at the pin (`.raw/neuralsplice` re-clone this session,
//! HEAD == pin EXACT; removed at the landing commit). Fixtures:
//! `corpus/fixtures/b565_fixtures.rs` — ORIGINAL models only, standalone
//! debug AND -O.

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub(super) fn entries() -> Vec<crate::domains::kernel_opt::KernelRule> {
    vec![
        // ── serving control: capability delegation refuses double speculation ──
        crate::domains::kernel_opt::KernelRule {
            rule_id: "engine-native-speculation-capability-delegation-refuses-double-speculation".to_string(),
            gpu_concept: "MECHANISM (serving control — the capability-delegation refusal; category D — dispatch): an EXTERNAL speculation layer (a compositor's own drafter) must PROBE the engine it composes onto for LIVE native-speculation evidence before layering, and DELEGATE (refuse to stack) whenever that evidence is present — never double-speculate. The probe reads LIVE surfaces: engine-native spec fields on the health/status endpoints (`native_speculation`, a non-none `drafter` field, a `draft_sources` list), the named spec-mechanism markers (mtp / dflash2 / spec_arbiter), and the metric COUNTERS that only exist when the mechanism has actually drafted (`*_drafted_total`, `*_accepted_total`) — a mechanism advertised but never drafted still delegates (the engine owns the layer), while a dead endpoint probes FAILS-OPEN (a keyed /health, an older binary, a 404 never raises out of discovery: unknown = the compositor's own speculation stands ALONE, the pre-composition behavior byte-identically). THE REFUSAL DECISION is a derivation from the probe verdict, not a config flag: delegate_speculation = native_spec OR any spec mechanism present, and the emitted reasons NAME the mechanisms. THE PROBE-STALENESS clause adopts the ane capability-probe posture (Batch 445's `capability-probe-fail-closed-negative-cached`, folded in-notes at ane/corpus.rs:3347): the probe runs ONCE per engine endpoint per process and its OUTCOME is cached — including the failure — so a dead or degraded endpoint does not flip the delegation decision per request, and a live verdict does not go stale mid-run into a double-stack (re-probing per request is the defect: it both storms the endpoint and widens the window where two drafters run at once). KINSHIP (do not double-count): B526 `cascade-drafter-min-yield-arbitration` (gpu_206) is the DRAFTER-level free-vs-trained arbitration — which drafter wins when both exist; THIS is the ENGINE-level refusal that keeps only one layer at all (different layer, compose both directions); the `specdec-gate-*` family (gpu_161) owns the serving-side per-request gates over THIS engine's own speculation — THIS decides whether an EXTERNAL layering exists at all; sec `noop-config-option-refused-by-name` (B415) refuses a no-behavior OPTION — here the behavior exists and the decision is who owns the layer. REGIME: any compositor/router/multi-engine host that can attach a speculation layer onto a serving engine (drafter attach, n-gram layers, external spec-fabric bridges). ANTI-REGIMES: engines with no speculation surface at all (the probe degrades to unknown → the compositor's layer is the ONLY one — proceed); same-process drafter selection (no cross-engine boundary — B526's layer); counters present without drafting (verify the counters are emission-shaped — the source keys on drafted_total, never enabled flags alone). DEDUP (literal greps with recorded results, T1 at authoring HEAD 6467c594): `grep -rn -i 'double.speculat|native speculation' src/domains/` → 0 hits — zero owners of the refusal axis. NotBenchable-by-domain (the deciding metric is the layer-count refusal, a correctness/liveness class; the validator prices kernel time). Suggestion-only. SOURCE: joshuaswarren/neuralsplice @ 149dc4d12 (Apache-2.0) composer/src/hccomposer/tensorfold.py — the module doc verbatim (lines 15-18): 'NeuralSplice probes these live endpoints (degrading cleanly when an endpoint is keyed, older, or returns 404). Today the router acts on one of the derived rules: delegate_speculation gates external SpecFabric layering on endpoints with active native speculation, so NeuralSplice never double-speculates.' The derivation law verbatim (lines 209-210): 'Never layer external SpecFabric drafting when TensorFold runs native MTP, DFlash2, or spec_arbiter.' — `delegate_spec = caps.native_speculation or bool(caps.spec_mechanisms)` (line 217), the reason 'delegating to prevent double-speculation' (line 221). The fails-open probe verbatim (lines 277-278): 'Every probe is optional and fails open: a keyed /health, older binary, or 404 on /v1/status or /v1/myelin/status never raises out of discovery.' (PROBE_TIMEOUT_S 2.0, line 37). The counter-keyed detection (lines 344-349): mtp via `tensorfold:mtp_drafted_total`/`tensorfold:mtp_accepted_total`, dflash2 via `tensorfold:dflash2_drafted_total`/`tensorfold:dflash2_accepted_total`, spec_arbiter via `tensorfold:spec_arbiter_rounds_total`; the drafter field (lines 351-360) refuses only the exact spellings none/off/disabled; draft_sources (lines 362-367) none/off; `native_spec = bool(mechs) or health/status native_speculation` (lines 369-371). UPSTREAM: present at the pin — their own design (TensorFold v1.4.7+ ships the probe surface), decision content, never a PR. Fixture: corpus/fixtures/b565_fixtures.rs f565_r4 (active mechanisms → delegate with named reasons; dead endpoint → fails open, the layer stands alone; the once-per-endpoint outcome cache holds one probe including the failure; the router stacks exactly one drafter in the delegate arm and zero extra in the standalone arm). Batch 565 / Plan 588 / Research 594.".to_string(),
            ref_shape: r"// naive: the compositor layers its own drafter onto the engine
// UNCONDITIONALLY — no probe of the engine's live native-speculation
// status. When the engine already runs native MTP/DFlash2, two drafters
// verify the same steps: the target processes both drafts' tokens, the
// acceptance bookkeeping double-counts, and the round time includes two
// draft passes for output the faster engine-native layer already owned.
pub struct CompositorBuggy {
    attach_drafter: bool,
}

impl CompositorBuggy {
    /// The compositor's own speculation layer, attached blind.
    pub fn new(attach_drafter: bool) -> Self {
        Self { attach_drafter }
    }

    /// How many drafters serve the engine: ours (1) plus whatever the
    /// engine runs natively — never asked.
    pub fn drafter_stack(&self, _engine_native_spec: bool) -> usize {
        usize::from(self.attach_drafter) + 1 // engine's own layer assumed absent
    }
}
".to_string(),
            opt_pattern: r"// optimized: probe the engine's live capability ONCE per endpoint per
// process (outcome cached, failure cached too — the ane fail-closed
// negative-cache posture), derive the delegation decision, and refuse to
// stack: delegate = native spec evidence present; unknown (dead endpoint)
// = our layer stands alone. Exactly one speculation layer ever serves.
pub struct ProbeOutcome {
    /// None = the probe failed (dead endpoint) — cached as unknown.
    native_speculation: Option<bool>,
    mechanisms: Vec<&'static str>,
}

pub struct CompositorDelegating {
    outcome: ProbeOutcome,
}

impl CompositorDelegating {
    /// derive: delegate when ANY live native-spec evidence is present.
    pub fn delegate_speculation(&self) -> bool {
        self.outcome.native_speculation == Some(true) || !self.outcome.mechanisms.is_empty()
    }

    /// The drafter stack: ours (1) PLUS the engine's native layer when we
    /// know it runs one — so when we delegate, we do not attach ours.
    pub fn drafter_stack(&self, engine_native_spec: bool) -> usize {
        if self.delegate_speculation() && engine_native_spec {
            1 // the engine's own layer; ours refused
        } else if self.delegate_speculation() {
            1 // delegated to the engine; no compositor layer
        } else {
            usize::from(engine_native_spec) + 1 // unknown engine: ours stands alone
        }
    }
}
".to_string(),
        },
    ]
}
