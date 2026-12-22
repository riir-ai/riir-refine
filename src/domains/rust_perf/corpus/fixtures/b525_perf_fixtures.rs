//! Batch 525 fixtures — the 12-14c delta-sweep staged pool REMAINDER,
//! `rust_perf` half (Plan 501; `entries_172`). ORIGINAL deterministic models
//! of each rule's decision — never source text. Standalone: `rustc
//! --edition 2021 --test b525_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings under `-D warnings` at the
//! standalone gate; embedded in the corpus gates via the `tests.rs`
//! include chain.
//!
//! P1 (SL-14, occupancy-derived-splitk-with-smem-fit-loop): the launch
//!     config derives ONCE from occupancy arithmetic — split_k
//!     power-of-two quantized (prev_power_of_2 of 2*num_sms//programs),
//!     capped at 16, floored at 1 — and the shared-memory fit halves
//!     block_k while the staged tile exceeds the device budget, floored
//!     at 64, with split_k re-derived from the fitted block; the whole
//!     config is cached on the FULL geometry plus the device facts, the
//!     device queries made by the caller OUTSIDE the cache (same
//!     geometry, different num_sms -> a different config).
//! P2 (SL-16, streaming-tool-name-emits-before-arguments-validation):
//!     the tool NAME emits as soon as its key closes; a missing or
//!     invalid arguments header fails the STREAM (typed, carrying the
//!     tail) but never loses the already-emitted name; the separator +
//!     arguments key still validate at the transition (early emission
//!     does not skip the check); the valid header streams the value
//!     after the name, exactly once.
//! P3 (SL-17, stage-memory-fit-binds-whole-model-plan): a whole-model
//!     fact (max_model_len) fits against EVERY pipeline stage — the
//!     stage's budget is the min over its workers, groups project per
//!     stage by the stage's layers (a stage holding no layer of a kind
//!     still plans and still binds), and the check raises typed, naming
//!     the stage that cannot hold one request of the length.
//! P4 (SL-18, test-operands-backed-like-production): a fake descriptor
//!     accessor reads MIN_OPERAND_BYTES past each operand's base
//!     regardless of row count — the bare-view arm reads pool neighbors
//!     (masked) or faults at an allocation boundary, the backed arm reads
//!     only its own storage (a one-token layer still backs the full
//!     span), and the control proves a purely-logical accessor needs no
//!     backing.

#![allow(dead_code)]
#![deny(warnings)]

// ─────────────────────────────── P1 (SL-14) ───────────────────────────────
// occupancy-derived-splitk-with-smem-fit-loop

fn p1_cdiv(a: usize, b: usize) -> usize {
    a.div_ceil(b)
}

fn p1_prev_pow2(x: usize) -> usize {
    if x <= 1 {
        1
    } else {
        1 << (usize::BITS - 1 - x.leading_zeros())
    }
}

fn p1_next_pow2(x: usize) -> usize {
    x.max(1).next_power_of_two()
}

const P1_MIN_BLOCK_K: usize = 64;
const P1_MAX_BLOCK_K: usize = 256;
const P1_MAX_SPLIT_K: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct P1DeviceFacts {
    num_sms: usize,
    max_shared_memory: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct P1Geometry {
    num_tokens: usize,
    top_k: usize,
    num_experts: usize,
    max_loras: usize,
    num_slices: usize,
    in_features: usize,
    rank: usize,
}

impl P1Geometry {
    /// tokens are bucketed per (lora, expert) — `block_m` reads the bucket.
    fn block_m(&self) -> usize {
        let bucket = 2 * self.num_tokens * self.top_k / (self.num_experts * self.max_loras);
        p1_next_pow2(bucket).clamp(16, 64)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct P1TileConfig {
    block_m: usize,
    block_n: usize,
    block_k: usize,
    num_stages: usize,
    split_k: usize,
}

/// the derivation: one pure fn over (geometry, device facts), no probe
/// inside. Occupancy ask -> power-of-two, capped, floored; the K tile
/// bounded; the smem fit halves `block_k` while the staged tile exceeds the
/// budget (never below the floor); `split_k` re-derived from the fitted
/// block so every split keeps columns.
fn p1_derive_config(geo: &P1Geometry, block_n: usize, num_stages: usize, device: &P1DeviceFacts) -> P1TileConfig {
    let block_m = geo.block_m();
    let m_blocks = p1_cdiv(geo.num_tokens, block_m);
    let programs = m_blocks * geo.num_slices * p1_cdiv(geo.rank, block_n);
    let split_k = p1_prev_pow2(2 * device.num_sms / programs.max(1)).clamp(1, P1_MAX_SPLIT_K);
    let mut block_k = p1_prev_pow2(geo.in_features / split_k.max(1)).clamp(P1_MIN_BLOCK_K, P1_MAX_BLOCK_K);
    while block_k > P1_MIN_BLOCK_K
        && device.max_shared_memory > 0
        && num_stages * (block_m + block_n) * block_k * 2 > device.max_shared_memory
    {
        block_k /= 2;
    }
    let split_k = split_k
        .max(p1_next_pow2(p1_cdiv(geo.in_features, 16 * block_k)))
        .min(P1_MAX_SPLIT_K)
        .min(p1_prev_pow2(geo.in_features / block_k).max(1));
    P1TileConfig { block_m, block_n, block_k, num_stages, split_k }
}

/// THE DEFECT: the raw occupancy ratio — no quantization, no cap, no
/// floor: it lands on ZERO once programs pass `2*num_sms`, and the raw K
/// division tracks the broken split.
fn p1_derive_config_naive(geo: &P1Geometry, block_n: usize, _num_stages: usize, device: &P1DeviceFacts) -> P1TileConfig {
    let block_m = geo.block_m();
    let m_blocks = p1_cdiv(geo.num_tokens, block_m);
    let programs = m_blocks * geo.num_slices * p1_cdiv(geo.rank, block_n);
    let split_k = 2 * device.num_sms / programs.max(1);
    let block_k = geo.in_features / split_k.max(1);
    P1TileConfig { block_m, block_n, block_k, num_stages: _num_stages, split_k }
}

/// the FULL cache key: every geometry field + the launch shape + the
/// device facts — a device-fact change is a new key and a new config,
/// never a stale one.
#[derive(Clone, PartialEq, Eq)]
struct P1CacheKey {
    num_tokens: usize,
    top_k: usize,
    num_experts: usize,
    max_loras: usize,
    num_slices: usize,
    in_features: usize,
    out_features: usize,
    rank: usize,
    block_n: usize,
    num_stages: usize,
    num_sms: usize,
    max_shared_memory: usize,
}

/// a Vec of keyed entries — deterministic insertion order, no map
/// iteration anywhere.
#[derive(Default)]
struct P1ConfigCache {
    derivations: usize,
    entries: Vec<(P1CacheKey, P1TileConfig)>,
}

impl P1ConfigCache {
    /// the device facts arrive as ARGUMENTS — the caller fetched them
    /// OUTSIDE the cache; this fn performs no device query.
    fn config_for(&mut self, geo: &P1Geometry, out_features: usize, block_n: usize, num_stages: usize, device: &P1DeviceFacts) -> P1TileConfig {
        let key = P1CacheKey {
            num_tokens: geo.num_tokens,
            top_k: geo.top_k,
            num_experts: geo.num_experts,
            max_loras: geo.max_loras,
            num_slices: geo.num_slices,
            in_features: geo.in_features,
            out_features,
            rank: geo.rank,
            block_n,
            num_stages,
            num_sms: device.num_sms,
            max_shared_memory: device.max_shared_memory,
        };
        if let Some((_, c)) = self.entries.iter().find(|(k, _)| *k == key) {
            return c.clone();
        }
        self.derivations += 1;
        let c = p1_derive_config(geo, block_n, num_stages, device);
        self.entries.push((key, c.clone()));
        c
    }

    fn derivations(&self) -> usize {
        self.derivations
    }
}

/// the caller-side device probe — the query counter that must never move
/// while the cache answers.
struct P1Probe {
    queries: std::cell::Cell<usize>,
}

impl P1Probe {
    fn facts(&self, num_sms: usize, smem: usize) -> P1DeviceFacts {
        self.queries.set(self.queries.get() + 1);
        P1DeviceFacts { num_sms, max_shared_memory: smem }
    }
}

fn p1_demo_geometry() -> P1Geometry {
    P1Geometry {
        num_tokens: 2048,
        top_k: 4,
        num_experts: 32,
        max_loras: 8,
        num_slices: 2,
        in_features: 3584,
        rank: 48,
    }
}

#[test]
fn p1_defect_the_raw_ratio_lands_on_zero() {
    // programs (2048) far past 2*num_sms (216): the raw ratio is 0 and
    // the raw K division tracks it; the fixed floor holds 1.
    let tight = P1Geometry {
        num_tokens: 8192,
        top_k: 8,
        num_experts: 64,
        max_loras: 16,
        num_slices: 4,
        in_features: 3584,
        rank: 256,
    };
    let device = P1DeviceFacts { num_sms: 108, max_shared_memory: 233_472 };
    let naive = p1_derive_config_naive(&tight, 64, 3, &device);
    assert_eq!(naive.split_k, 0, "the raw ratio has no floor — zero splits");
    assert_eq!(naive.block_k, 3584, "the raw K division tracked the broken split");
    let fixed = p1_derive_config(&tight, 64, 3, &device);
    assert_eq!(fixed.split_k, 1, "the floor holds where programs exceed the ask");
    assert!(fixed.split_k.is_power_of_two());
    assert_eq!(fixed.block_k, 256, "the fixed K tile is bounded to the tile range");
}

#[test]
fn p1_split_k_is_power_of_two_capped_and_floored() {
    // few programs: the occupancy ask (prev_pow2(216) = 128) saturates
    // at the 16 cap; the K tile stays bounded.
    let device = P1DeviceFacts { num_sms: 108, max_shared_memory: 233_472 };
    let tiny = P1Geometry {
        num_tokens: 16,
        top_k: 1,
        num_experts: 4,
        max_loras: 1,
        num_slices: 1,
        in_features: 3584,
        rank: 32,
    };
    let wide = p1_derive_config(&tiny, 64, 3, &device);
    assert_eq!(wide.split_k, 16, "the occupancy ask saturates at the cap");
    assert!(wide.split_k.is_power_of_two());
    assert_eq!(wide.block_k, 128);
    // the mid geometry quantizes onto a power of two (prev_pow2(3) = 2).
    let mid = p1_derive_config(&p1_demo_geometry(), 64, 3, &device);
    assert_eq!(mid.split_k, 2);
    assert!(mid.split_k.is_power_of_two());
}

#[test]
fn p1_the_smem_fit_halves_to_the_budget_and_keeps_the_floor() {
    let geo = p1_demo_geometry();
    let roomy = P1DeviceFacts { num_sms: 108, max_shared_memory: 233_472 };
    let c = p1_derive_config(&geo, 64, 3, &roomy);
    assert_eq!(c.block_k, 256, "the roomy budget keeps the bounded tile");
    // mid budget: the halving loop fits 256 -> 128.
    let mid = P1DeviceFacts { num_sms: 108, max_shared_memory: 131_072 };
    let m = p1_derive_config(&geo, 64, 3, &mid);
    assert_eq!(m.block_k, 128, "fitted by the halving loop");
    // a tiny budget: the loop stalls at the 64 floor even though the
    // staged tile still exceeds it — the floor is load-bearing.
    let cramped = P1DeviceFacts { num_sms: 108, max_shared_memory: 40_000 };
    let f = p1_derive_config(&geo, 64, 3, &cramped);
    assert_eq!(f.block_k, 64, "the fit never drops below the minimum block");
    assert_eq!(f.split_k, 4, "the shrink raised the split so every split keeps columns");
}

#[test]
fn p1_split_k_is_rederived_from_the_fitted_block() {
    let geo = p1_demo_geometry();
    // no shrink: the re-derivation keeps the occupancy ask.
    let roomy = P1DeviceFacts { num_sms: 108, max_shared_memory: 233_472 };
    let c = p1_derive_config(&geo, 64, 3, &roomy);
    assert_eq!(c.split_k, 2, "the ask stands where no shrink happened");
    assert!(c.split_k.is_power_of_two());
    // with the shrink (cramped), the raise fires: next_pow2(cdiv(3584,
    // 16*64)) = 4 beats the raw ask of 2.
    let cramped = P1DeviceFacts { num_sms: 108, max_shared_memory: 40_000 };
    let f = p1_derive_config(&geo, 64, 3, &cramped);
    assert_eq!(f.split_k, 4, "re-derived from the fitted block, not the raw ask");
}

#[test]
fn p1_the_cache_keys_carry_the_device_facts() {
    let geo = p1_demo_geometry();
    let probe = P1Probe { queries: std::cell::Cell::new(0) };
    let a = probe.facts(108, 233_472);
    let mut cache = P1ConfigCache::default();
    let c1 = cache.config_for(&geo, 4096, 64, 3, &a);
    let c2 = cache.config_for(&geo, 4096, 64, 3, &a);
    assert_eq!(c1, c2, "the unchanged key is a cache hit");
    assert_eq!(cache.derivations(), 1, "derived once");
    // same geometry, different num_sms: a NEW key and a different config.
    let b = probe.facts(148, 233_472);
    let c3 = cache.config_for(&geo, 4096, 64, 3, &b);
    assert_ne!(c3.split_k, c1.split_k, "the device facts are cache-key args");
    assert_eq!(cache.derivations(), 2);
    // the device queries live OUTSIDE the cache: the caller probed twice
    // (once per distinct device); config_for added zero queries.
    assert_eq!(probe.queries.get(), 2, "config_for never probed the device");
}

// ─────────────────────────────── P2 (SL-16) ───────────────────────────────
// streaming-tool-name-emits-before-arguments-validation

#[derive(Debug, PartialEq, Eq)]
enum P2ParseError {
    /// the separator / arguments key did not validate; the tail is
    /// carried so the caller sees what remained unparsed. The
    /// already-emitted call row is untouched.
    InvalidArgumentsHeader { tail: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct P2CallRow {
    name: Option<String>,
    arguments: String,
}

#[derive(Default, PartialEq, Eq, Debug)]
enum P2Mode {
    /// parse a complete function name without waiting for the arguments
    /// key.
    #[default]
    Header,
    /// the name emitted; validate the separator + arguments key here —
    /// AFTER the emission.
    ArgumentsStart,
    /// the value streams; every chunk appends to the open call.
    Arguments,
}

#[derive(Default)]
struct P2StreamParser {
    calls: Vec<P2CallRow>,
    pending_name: String,
    mode: P2Mode,
}

impl P2StreamParser {
    fn calls(&self) -> &[P2CallRow] {
        &self.calls
    }

    /// header mode: accumulate the name.
    fn feed_name(&mut self, name: &str) {
        self.pending_name.push_str(name);
    }

    /// THE FIX: the key closing emits the name FIRST; validation of the
    /// separator and the arguments key happens at the transition — after
    /// the emission, never before it.
    fn advance(&mut self, chunk: &str) -> Result<(), P2ParseError> {
        match self.mode {
            P2Mode::Header => {
                self.calls.push(P2CallRow {
                    name: Some(std::mem::take(&mut self.pending_name)),
                    arguments: String::new(),
                });
                self.mode = P2Mode::ArgumentsStart;
                self.validate_arguments_header(chunk)
            }
            P2Mode::ArgumentsStart => self.validate_arguments_header(chunk),
            P2Mode::Arguments => {
                self.stream_arguments(chunk);
                Ok(())
            }
        }
    }

    fn validate_arguments_header(&mut self, tail: &str) -> Result<(), P2ParseError> {
        if p2_valid_arguments_header(tail) {
            self.mode = P2Mode::Arguments;
            Ok(())
        } else {
            // the stream FAILS — the name already emitted stays.
            Err(P2ParseError::InvalidArgumentsHeader { tail: tail.to_string() })
        }
    }

    fn stream_arguments(&mut self, chunk: &str) {
        if let Some(open) = self.calls.last_mut() {
            open.arguments.push_str(chunk);
        }
    }
}

fn p2_valid_arguments_header(tail: &str) -> bool {
    let rest = tail.trim_start().strip_prefix(',').unwrap_or("");
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix("\"parameters\"") else {
        return false;
    };
    rest.trim_start().starts_with(':')
}

/// THE DEFECT: the name withheld until the header validates — a
/// malformed tail erases an already-parsed name.
struct P2WithholdingParser {
    pending_name: String,
    calls: Vec<P2CallRow>,
}

impl P2WithholdingParser {
    fn feed_name(&mut self, name: &str) {
        self.pending_name.push_str(name);
    }

    fn feed_tail(&mut self, tail: &str) -> Result<(), P2ParseError> {
        if !p2_valid_arguments_header(tail) {
            self.pending_name.clear(); // the name dies with the tail
            return Err(P2ParseError::InvalidArgumentsHeader { tail: tail.to_string() });
        }
        self.calls
            .push(P2CallRow { name: Some(std::mem::take(&mut self.pending_name)), arguments: String::new() });
        Ok(())
    }
}

#[test]
fn p2_defect_a_malformed_tail_erases_the_parsed_name() {
    let mut p = P2WithholdingParser { pending_name: String::new(), calls: Vec::new() };
    p.feed_name("weather");
    let err = p.feed_tail(",\"wrong\":{}");
    assert!(err.is_err());
    assert!(p.calls.is_empty(), "the parsed name died with the tail");
}

#[test]
fn p2_the_streamed_name_survives_a_missing_or_invalid_header() {
    for suffix in ["", ",\"wrong\":{}"] {
        let mut p = P2StreamParser::default();
        p.feed_name("weather");
        let err = p.advance(suffix);
        assert_eq!(
            err,
            Err(P2ParseError::InvalidArgumentsHeader { tail: suffix.to_string() }),
            "a missing or invalid header fails the stream"
        );
        assert_eq!(p.calls().len(), 1, "the emitted call row survives the failure");
        assert_eq!(p.calls()[0].name.as_deref(), Some("weather"));
        assert!(p.calls()[0].arguments.is_empty());
    }
}

#[test]
fn p2_a_valid_header_streams_the_value_after_the_name() {
    let mut p = P2StreamParser::default();
    p.feed_name("weather");
    p.advance(", \"parameters\": {").expect("the valid header validates");
    p.advance("\"city\": \"oslo\"}").expect("arguments stream");
    assert_eq!(p.calls()[0].name.as_deref(), Some("weather"));
    assert_eq!(p.calls()[0].arguments, "\"city\": \"oslo\"}");
}

#[test]
fn p2_the_name_is_emitted_exactly_once() {
    let mut p = P2StreamParser::default();
    p.feed_name("weather");
    p.advance(", \"parameters\": {").unwrap();
    p.advance("rest").unwrap();
    assert_eq!(p.calls().len(), 1, "the emission happened once, at the key close");
    assert_eq!(p.calls()[0].arguments, "rest", "later chunks stream as arguments");
}

#[test]
fn p2_the_steady_state_still_validates_the_header() {
    // the early emission does not skip the check: every invalid arm
    // fails the stream while the name stays in the row.
    for arm in [";\"parameters\":{}", ",\"wrong\":{}", ",\"parameters\" {}"] {
        let mut p = P2StreamParser::default();
        p.feed_name("weather");
        assert!(p.advance(arm).is_err(), "the arm {arm:?} must fail validation");
        assert_eq!(p.calls()[0].name.as_deref(), Some("weather"), "the name is kept");
    }
}

// ─────────────────────────────── P3 (SL-17) ───────────────────────────────
// stage-memory-fit-binds-whole-model-plan

#[derive(Clone, Debug, PartialEq, Eq)]
struct P3Group {
    /// the whole-model layer ids this group serves.
    layers: Vec<usize>,
    /// bytes of KV per token for this group.
    bytes_per_token: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct P3StagePlan {
    stage: usize,
    /// the whole-model groups projected onto this stage's layers — a
    /// group with none of its layers here still projects and contributes
    /// no bytes.
    groups: Vec<P3Group>,
    /// min(memory of this stage's workers).
    memory: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct P3PlanError {
    stage: usize,
    max_model_len: usize,
}

impl std::fmt::Display for P3PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "to serve at least one request with the model's max seq len ({}), stage {} holds too little memory",
            self.max_model_len, self.stage
        )
    }
}

fn p3_stage_bytes_per_token(s: &P3StagePlan) -> usize {
    s.groups
        .iter()
        .filter(|g| !g.layers.is_empty())
        .map(|g| g.bytes_per_token)
        .sum::<usize>()
        .max(1)
}

/// the groups project PER STAGE by the stage's layers; a stage's budget
/// is the min over its workers.
fn p3_project_stages(
    global: &[P3Group],
    stage_layers: &[Vec<usize>],
    worker_memories: &[usize],
    workers_per_stage: usize,
) -> Vec<P3StagePlan> {
    stage_layers
        .iter()
        .enumerate()
        .map(|(stage, layers)| {
            let groups = global
                .iter()
                .map(|g| P3Group {
                    layers: g.layers.iter().copied().filter(|l| layers.contains(l)).collect(),
                    bytes_per_token: g.bytes_per_token,
                })
                .collect();
            let chunk = &worker_memories[stage * workers_per_stage..(stage + 1) * workers_per_stage];
            let memory = chunk.iter().copied().min().unwrap_or(0);
            P3StagePlan { stage, groups, memory }
        })
        .collect()
}

/// THE WHOLE-MODEL FIT: the largest length EVERY stage can hold — the
/// least stage binds, never the mean or the first.
fn p3_fit_max_model_len(stages: &[P3StagePlan]) -> usize {
    stages.iter().map(|s| s.memory / p3_stage_bytes_per_token(s)).min().unwrap_or(0)
}

/// THE CHECK: every stage must hold at least one request of the fitted
/// length — a violation raises typed, naming the stage.
fn p3_check(stages: &[P3StagePlan], max_model_len: usize) -> Result<(), P3PlanError> {
    for s in stages {
        let needed = p3_stage_bytes_per_token(s).saturating_mul(max_model_len);
        if needed > s.memory {
            return Err(P3PlanError { stage: s.stage, max_model_len });
        }
    }
    Ok(())
}

/// worker configs are COPIED from their stage's config — never derived
/// per worker.
fn p3_worker_configs(stages: &[P3StagePlan], workers_per_stage: usize) -> Vec<P3StagePlan> {
    stages
        .iter()
        .flat_map(|s| std::iter::repeat(s.clone()).take(workers_per_stage))
        .collect()
}

/// THE DEFECT: one reference — the first stage. The other stages are
/// never asked.
fn p3_fit_naive(global: &[P3Group], stage_memories: &[usize]) -> usize {
    let bytes = global.iter().map(|g| g.bytes_per_token).sum::<usize>().max(1);
    stage_memories[0] / bytes
}

fn p3_demo_world() -> (Vec<P3Group>, Vec<Vec<usize>>, Vec<usize>, usize) {
    (
        vec![
            P3Group { layers: vec![0, 1, 2, 3], bytes_per_token: 6 },
            P3Group { layers: vec![4, 5], bytes_per_token: 4 },
        ],
        vec![vec![0, 1, 2, 3], vec![4, 5]],
        vec![24_000, 24_000, 9_000, 6_000],
        2,
    )
}

#[test]
fn p3_defect_the_single_reference_fit_overserves_the_least_stage() {
    let (global, layers, mems, wps) = p3_demo_world();
    // the naive fit reads the first stage: 24_000 / (6 + 4) = 2_400 —
    // stage 1 holds 6_000/4 = 1_500 and would die at 2_400.
    let naive = p3_fit_naive(&global, &mems);
    assert_eq!(naive, 2_400);
    let stages = p3_project_stages(&global, &layers, &mems, wps);
    let true_fit = p3_fit_max_model_len(&stages);
    assert_eq!(true_fit, 1_500, "stage 1 (min worker 6_000 at 4 B/token) binds");
    assert!(naive > true_fit, "the single-reference fit overserves the least stage");
}

#[test]
fn p3_the_whole_model_fits_to_the_least_stage_never_the_mean() {
    let (global, layers, mems, wps) = p3_demo_world();
    let stages = p3_project_stages(&global, &layers, &mems, wps);
    let fit = p3_fit_max_model_len(&stages);
    // stage 0 holds 24_000/6 = 4_000; stage 1 holds 6_000/4 = 1_500.
    assert_eq!(fit, 1_500, "the least stage binds");
    // the mean-memory fit (15_000 / 5 = 3_000) would overserve stage 1
    // by 2x.
    let mean_fit = (24_000 + 6_000) / 2 / 5;
    assert_eq!(mean_fit, 3_000);
    assert!(fit < mean_fit, "never the mean: the mean fit overserves the least stage");
}

#[test]
fn p3_every_stage_must_hold_one_request_of_the_fitted_length() {
    let (global, layers, mems, wps) = p3_demo_world();
    let stages = p3_project_stages(&global, &layers, &mems, wps);
    let fit = p3_fit_max_model_len(&stages);
    assert!(p3_check(&stages, fit).is_ok(), "the fitted length serves on every stage");
    let err = p3_check(&stages, fit + 1).unwrap_err();
    assert_eq!(err.stage, 1, "the least stage is the one that cannot");
    assert_eq!(err.max_model_len, fit + 1);
}

#[test]
fn p3_a_configured_length_past_a_stage_bound_raises_typed() {
    // stage 0 holds 4_000 exactly; stage 1 cannot — the error names the
    // stage and the length.
    let (global, layers, mems, wps) = p3_demo_world();
    let stages = p3_project_stages(&global, &layers, &mems, wps);
    let err = p3_check(&stages, 4_000).unwrap_err();
    assert_eq!(err.stage, 1);
    assert!(err.to_string().contains("4000"), "the error names the length");
}

#[test]
fn p3_a_stage_holding_no_layer_of_a_kind_still_plans_and_binds() {
    let (global, layers, mems, wps) = p3_demo_world();
    let stages = p3_project_stages(&global, &layers, &mems, wps);
    let s1 = &stages[1];
    // the whole model's group structure projects onto stage 1 — group A
    // holds none of its layers there, yet the group is present...
    assert_eq!(s1.groups.len(), 2);
    assert!(s1.groups[0].layers.is_empty(), "no layer of that kind on this stage");
    // ...and the stage still BINDS the whole-model fit.
    assert_eq!(p3_fit_max_model_len(&stages), 1_500);
}

#[test]
fn p3_worker_configs_copy_their_stage() {
    let (global, layers, mems, wps) = p3_demo_world();
    let stages = p3_project_stages(&global, &layers, &mems, wps);
    let workers = p3_worker_configs(&stages, wps);
    assert_eq!(workers.len(), stages.len() * wps);
    for (i, w) in workers.iter().enumerate() {
        assert_eq!(w, &stages[i / wps], "each worker is a copy of its stage's plan");
    }
}

// ─────────────────────────────── P4 (SL-18) ───────────────────────────────
// test-operands-backed-like-production

/// the hardware span law: the descriptor accessor reads this far past
/// each operand's base REGARDLESS of the row count.
const P4_MIN_OPERAND_BYTES: usize = 128 * 1024;

/// a bare view: the logical extent only — nothing guarantees the
/// production access span.
#[derive(Clone, Copy, Debug)]
struct P4BareView {
    base: usize,
    logical_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum P4Outcome {
    /// every descriptor read stayed inside the operand's own storage.
    InBacking,
    /// a read escaped the operand's backing into pool neighbors —
    /// masked: the harness cannot see it.
    EscapedIntoNeighbors,
    /// the escaped read ran past the allocation — the fault production
    /// would raise.
    Faulted,
}

/// the allocator's arena: bare views carved back-to-back, so a read past
/// one operand's extent lands in the NEXT operand's bytes.
struct P4Pool {
    bytes: Vec<u8>,
    cursor: usize,
}

impl P4Pool {
    fn new(capacity: usize) -> Self {
        P4Pool { bytes: vec![0u8; capacity], cursor: 0 }
    }

    /// THE DEFECT: the bare allocation — exactly the logical extent, no
    /// span padding.
    fn alloc_bare(&mut self, logical: usize) -> P4BareView {
        let base = self.cursor;
        self.cursor += logical;
        P4BareView { base, logical_bytes: logical }
    }

    fn write(&mut self, at: usize, bytes: &[u8]) {
        self.bytes[at..at + bytes.len()].copy_from_slice(bytes);
    }
}

/// the descriptor access: reads max(logical, `MIN_OPERAND_BYTES`) past
/// each base.
fn p4_descriptor_read(pool: &P4Pool, op: &P4BareView) -> (Vec<u8>, P4Outcome) {
    let reached = op.logical_bytes.max(P4_MIN_OPERAND_BYTES);
    let end = (op.base + reached).min(pool.bytes.len());
    let bytes = pool.bytes[op.base..end].to_vec();
    let outcome = if op.base + reached > pool.bytes.len() {
        P4Outcome::Faulted
    } else if reached > op.logical_bytes {
        P4Outcome::EscapedIntoNeighbors
    } else {
        P4Outcome::InBacking
    };
    (bytes, outcome)
}

/// THE FIX: a real backing buffer sized to the production access span,
/// the logical values copied in — the model of `operand(*shape).copy_(x)`.
struct P4BackedOperand {
    logical_bytes: usize,
    backing: Vec<u8>,
}

impl P4BackedOperand {
    fn from_logical(logical_bytes: usize, values: &[u8]) -> Self {
        let span = logical_bytes.max(P4_MIN_OPERAND_BYTES);
        let mut backing = vec![0u8; span];
        backing[..values.len()].copy_from_slice(values);
        P4BackedOperand { logical_bytes, backing }
    }
}

/// the accessor is UNCHANGED — the backed operand CONTAINS every byte it
/// reaches, so the reads are its own.
fn p4_descriptor_read_backed(op: &P4BackedOperand) -> (Vec<u8>, P4Outcome) {
    let reached = op.logical_bytes.max(P4_MIN_OPERAND_BYTES);
    (op.backing[..reached].to_vec(), P4Outcome::InBacking)
}

/// the CONTROL: a purely logical accessor reads exactly the logical
/// extent — no hardware span, no backing needed (the anti-regime).
fn p4_logical_read(storage: &[u8], logical_bytes: usize) -> Vec<u8> {
    storage[..logical_bytes].to_vec()
}

#[test]
fn p4_defect_the_bare_view_passes_what_production_would_fault() {
    let mut pool = P4Pool::new(512 * 1024);
    let op0 = pool.alloc_bare(16);
    let op1 = pool.alloc_bare(16);
    pool.write(op1.base, &[0xAB; 16]); // the neighbor's values
    let (bytes, outcome) = p4_descriptor_read(&pool, &op0);
    // no fault — the pool is bigger than the operand — but the
    // descriptor read the NEIGHBOR's bytes (masked).
    assert_eq!(outcome, P4Outcome::EscapedIntoNeighbors);
    assert!(bytes[16..32].iter().all(|&b| b == 0xAB), "the read escaped into operand 1's bytes");
    // at a tight allocation the same span faults outright.
    let mut small = P4Pool::new(96 * 1024);
    let op = small.alloc_bare(8);
    let (_, outcome) = p4_descriptor_read(&small, &op);
    assert_eq!(outcome, P4Outcome::Faulted, "the span runs past the allocation");
}

#[test]
fn p4_the_backed_operand_reads_only_its_own_storage() {
    let values: Vec<u8> = (1..=16).collect();
    let op = P4BackedOperand::from_logical(16, &values);
    let (bytes, outcome) = p4_descriptor_read_backed(&op);
    assert_eq!(outcome, P4Outcome::InBacking, "the span stayed in the operand");
    assert_eq!(bytes.len(), P4_MIN_OPERAND_BYTES);
    assert_eq!(&bytes[..16], &values[..], "the logical values are the operand's own");
    assert!(bytes[16..].iter().all(|&b| b == 0), "the span padding is the copy's own");
}

#[test]
fn p4_even_a_one_token_layer_backs_the_full_span() {
    let values: Vec<u8> = (1..=16).collect();
    let op = P4BackedOperand::from_logical(16, &values);
    // the sibling test's assertion shape: backed >= MIN_OPERAND_BYTES
    // however few rows are used.
    assert!(op.backing.len() >= P4_MIN_OPERAND_BYTES, "backing must span the access");
}

#[test]
fn p4_control_a_purely_logical_accessor_needs_no_backing() {
    let storage: Vec<u8> = (0..16).collect();
    let bytes = p4_logical_read(&storage, 16);
    assert_eq!(bytes.len(), 16, "a logical accessor reads exactly the extent");
    assert_eq!(bytes, storage, "and nothing past it — no span to back");
}
