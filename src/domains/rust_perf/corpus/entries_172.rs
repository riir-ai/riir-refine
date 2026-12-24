//! Batch 525 — the 12-14c delta-sweep staged pool REMAINDER `rust_perf`
//! half (`entries_172`; Plan 501): the occupancy-derived split-K config
//! law (SL-14 — the launch config derived from occupancy arithmetic,
//! paired with a shared-memory fit loop, cached on the full geometry
//! plus the device facts with the device queries made outside the
//! cache), the streamed tool-call name law (SL-16 — the name emits as
//! soon as its key closes; a missing or invalid arguments header fails
//! the stream but must not lose the already-parsed name), the
//! stage-memory whole-model fit law (SL-17 — `max_model_len` fitted and
//! checked against EVERY pipeline stage's memory, the stage's budget
//! the min over its workers), and the backed-operand test law
//! (SL-18's vllm half — a hardware path reaching past the logical
//! operand extent is tested with operands backed at the production
//! access span, never bare views).
//!
//! Sources (all vllm-project/vllm, Apache-2.0): `8fde87b` (SL-14,
//! `vllm/lora/ops/triton_ops/utils.py` + vllm/lora/layers/utils.py),
//! `5a57e68` (SL-16, rust/src/parser/src/tool/json/mod.rs +
//! rust/src/chat/src/output/default/unified.rs), `a5fa251` (SL-17,
//! `vllm/v1/core/kv_cache_planning.py` + `tests/v1/core/test_kv_cache`_
//! planning.py), `641ff04` (SL-18, `tests/models/inkling2/test_moe.py`)
//! — the tensorfold `f9bf1a4` arm of the same law routed to plan 500's
//! F3 face; this file owns the vllm law half per plan 501's
//! consumed-face carve. T0 clones `.raw/b525-vllm` blobless at the
//! pins 2026-12-14; every quote below byte-verified at its pin via
//! three reader subagents (vllm 7/7 Apache-2.0; the a5fa251
//! whole-model comment lives in a TEST docstring and the stale
//! `projected_groups_per_worker` param name disclosed in-rule).
//! NOTHING INVENTED: the fixture arms ARE the fixture surface — every
//! rule here is suggestion-only decision content (NotBenchable-by-
//! platform/-by-domain: the wins live in GPU occupancy arithmetic, a
//! streaming parse-order contract, a serving memory planner and a
//! test-instrument honesty law — nothing the Rust validator prices;
//! the Batch-136 annotation class). GOAT: no GOAT cells owed — no
//! benchable axis in this pool (asserted per rule in GRADE). Fixture:
//! `fixtures/b525_perf_fixtures.rs` (the parent lane compiles;
//! standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── SL-14: the occupancy-derived split-K config + the smem
        // fit + the geometry+device cache ──
        // Source: vllm @ 8fde87b, Apache-2.0.
        PerfRule {
            rule_id: "occupancy-derived-splitk-with-smem-fit-loop".to_string(),
            name: "Derive the split-K factor from occupancy arithmetic, fit block_k to the device's shared memory, and cache the whole config on geometry plus device facts fetched outside the cache".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r#"// buggy_code: the fused MoE-LoRA GEMM config is derived FRESH ON
// EVERY CALL — the device facts are probed INSIDE the derivation (a
// driver query per forward), split_k is a raw occupancy ratio with no
// power-of-two quantization, no cap and no floor (it can land on
// ZERO), block_k is a raw division that can land on zero or a wildly
// non-power-of-two tile, and the staged tile is never checked against
// the device's shared-memory budget — an oversized tile fails at
// launch, an undersized one wastes the machine. No cache, no smem-fit
// loop, no re-derivation.
#![allow(dead_code)]

pub struct TileConfig {
    pub block_m: usize,
    pub block_n: usize,
    pub block_k: usize,
    pub num_stages: usize,
    pub split_k: usize,
}

#[derive(Clone, Copy)]
pub struct DeviceFacts {
    pub num_sms: usize,
    pub max_shared_memory: usize,
}

pub struct MoeLoraGeometry {
    pub num_tokens: usize,
    pub top_k: usize,
    pub num_experts: usize,
    pub max_loras: usize,
    pub num_slices: usize,
    pub in_features: usize,
    pub rank: usize,
}

impl MoeLoraGeometry {
    pub fn block_m(&self) -> usize {
        // the bucket law, kept for contrast — the defects below are
        // all in the K-side derivation
        let bucket = 2 * self.num_tokens * self.top_k / (self.num_experts * self.max_loras);
        bucket.next_power_of_two().clamp(16, 64)
    }
}

// THE DEFECT: a per-call device probe inside the config path.
fn probe_device() -> DeviceFacts {
    // driver query — expensive, per call
    DeviceFacts { num_sms: 148, max_shared_memory: 232_448 }
}

pub fn derive_config(geo: &MoeLoraGeometry, block_n: usize, num_stages: usize) -> TileConfig {
    let device = probe_device(); // per call!
    let block_m = geo.block_m();
    let m_blocks = geo.num_tokens.div_ceil(block_m);
    let programs = m_blocks * geo.num_slices * geo.rank.div_ceil(block_n);
    // raw ratio: no power-of-two quantization, no cap, no floor —
    // programs past 2*num_sms drives split_k to ZERO.
    let split_k = 2 * device.num_sms / programs.max(1);
    // raw division: can be zero or a non-tile number; never bounded.
    let block_k = geo.in_features / split_k.max(1);
    TileConfig { block_m, block_n, block_k, num_stages, split_k }
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the config is derived ONCE per (geometry, device) and
// cached — the cache key carries the FULL geometry AND the device
// facts, and the device facts are FETCHED BY THE CALLER OUTSIDE the
// cache (one driver query per call site, never inside the cached fn).
// The derivation quantizes to powers of two, caps split_k at 16 with a
// floor of 1, bounds block_k to [64, 256], and runs the shared-memory
// fit: block_k halves while the staged tile exceeds the device's smem
// budget (never below the 64 floor), then split_k is RE-DERIVED from
// the fitted block so every split keeps columns — still capped at 16
// and at what in_features can fill.
#![allow(dead_code)]

use std::collections::HashMap;

pub fn cdiv(a: usize, b: usize) -> usize {
    a.div_ceil(b)
}

pub fn prev_power_of_2(x: usize) -> usize {
    if x <= 1 { 1 } else { 1 << (usize::BITS - 1 - x.leading_zeros()) }
}

pub fn next_power_of_2(x: usize) -> usize {
    x.max(1).next_power_of_two()
}

pub const MIN_BLOCK_K: usize = 64;
pub const MAX_BLOCK_K: usize = 256;
pub const MAX_SPLIT_K: usize = 16;

#[derive(Clone, Copy)]
pub struct DeviceFacts {
    pub num_sms: usize,
    pub max_shared_memory: usize,
}

#[derive(Clone)]
pub struct MoeLoraGeometry {
    pub num_tokens: usize,
    pub top_k: usize,
    pub num_experts: usize,
    pub max_loras: usize,
    pub num_slices: usize,
    pub in_features: usize,
    pub rank: usize,
}

impl MoeLoraGeometry {
    // bucket law: tokens are bucketed per (lora, expert), so size
    // BLOCK_SIZE_M to the bucket occupancy.
    pub fn block_m(&self) -> usize {
        let bucket_tokens = 2 * self.num_tokens * self.top_k / (self.num_experts * self.max_loras);
        next_power_of_2(bucket_tokens).clamp(16, 64)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TileConfig {
    pub block_m: usize,
    pub block_n: usize,
    pub block_k: usize,
    pub num_stages: usize,
    pub split_k: usize,
}

/// THE DERIVATION: occupancy split-K + the smem fit — one pure fn over
/// (geometry, device facts), no probe inside.
pub fn derive_config(
    geo: &MoeLoraGeometry,
    block_n: usize,
    num_stages: usize,
    device: &DeviceFacts,
) -> TileConfig {
    let block_m = geo.block_m();
    let m_blocks = geo.num_tokens.div_ceil(block_m);
    let programs = m_blocks * geo.num_slices * cdiv(geo.rank, block_n);
    // occupancy ask: power-of-two, capped at 16, floored at 1.
    let split_k = prev_power_of_2(2 * device.num_sms / programs.max(1)).clamp(1, MAX_SPLIT_K);
    // K tile: power-of-two, bounded to the tile range.
    let mut block_k =
        prev_power_of_2(geo.in_features / split_k.max(1)).clamp(MIN_BLOCK_K, MAX_BLOCK_K);
    // THE SMEM FIT: halve block_k while the staged tile exceeds the
    // device budget — never below the floor.
    while block_k > MIN_BLOCK_K
        && device.max_shared_memory > 0
        && num_stages * (block_m + block_n) * block_k * 2 > device.max_shared_memory
    {
        block_k /= 2;
    }
    // split_k RE-DERIVED from the fitted block: the shrink raises the
    // split so every split keeps columns, still capped and fillable.
    let split_k = split_k
        .max(next_power_of_2(cdiv(geo.in_features, 16 * block_k)))
        .min(MAX_SPLIT_K)
        .min(prev_power_of_2(geo.in_features / block_k).max(1));
    TileConfig { block_m, block_n, block_k, num_stages, split_k }
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct CacheKey {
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
    // THE DEVICE FACTS ARE CACHE-KEY ARGS — fetched by the caller
    // OUTSIDE the cache; a device-fact change is a new key and a new
    // config, never a stale one.
    num_sms: usize,
    max_shared_memory: usize,
}

#[derive(Default)]
pub struct ConfigCache {
    derivations: usize,
    map: HashMap<CacheKey, TileConfig>,
}

impl ConfigCache {
    pub fn config_for(
        &mut self,
        geo: &MoeLoraGeometry,
        out_features: usize,
        block_n: usize,
        num_stages: usize,
        device: &DeviceFacts,
    ) -> TileConfig {
        let key = CacheKey {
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
        if let Some(c) = self.map.get(&key) {
            return c.clone();
        }
        self.derivations += 1;
        let c = derive_config(geo, block_n, num_stages, device);
        self.map.insert(key, c.clone());
        c
    }

    pub fn derivations(&self) -> usize {
        self.derivations
    }
}

#[test]
fn split_k_is_power_of_two_capped_and_floored() {
    let tight = MoeLoraGeometry {
        num_tokens: 4096,
        top_k: 8,
        num_experts: 64,
        max_loras: 16,
        num_slices: 3,
        in_features: 4096,
        rank: 64,
    };
    let device = DeviceFacts { num_sms: 148, max_shared_memory: 232_448 };
    // many programs: the ratio collapses to 0 — the floor holds 1.
    let t = derive_config(&tight, 128, 4, &device);
    assert_eq!(t.split_k, 1, "the floor holds where programs exceed 2*num_sms");
    assert!(t.split_k.is_power_of_two());
    // few programs: the ratio explodes — the cap holds 16.
    let tiny = MoeLoraGeometry {
        num_tokens: 16,
        top_k: 1,
        num_experts: 8,
        max_loras: 1,
        num_slices: 1,
        in_features: 4096,
        rank: 64,
    };
    let w = derive_config(&tiny, 128, 4, &device);
    assert_eq!(w.split_k, 16, "the occupancy ask saturates at the cap");
    assert!(w.split_k.is_power_of_two());
}

#[test]
fn the_smem_fit_halves_to_the_budget_and_keeps_the_floor() {
    let geo = MoeLoraGeometry {
        num_tokens: 4096,
        top_k: 8,
        num_experts: 64,
        max_loras: 16,
        num_slices: 3,
        in_features: 4096,
        rank: 64,
    };
    let roomy = DeviceFacts { num_sms: 148, max_shared_memory: 232_448 };
    let c = derive_config(&geo, 128, 4, &roomy);
    assert_eq!(c.block_k, 128, "fitted from 256 down to the budget");
    // a tiny budget: the loop stalls at the 64 floor even though the
    // staged tile still exceeds it — the floor is load-bearing.
    let cramped = DeviceFacts { num_sms: 148, max_shared_memory: 40_000 };
    let f = derive_config(&geo, 128, 4, &cramped);
    assert_eq!(f.block_k, 64, "the fit never drops below the minimum block");
    assert_eq!(f.split_k, 4, "the shrink raised the split");
}

#[test]
fn split_k_is_rederived_from_the_fitted_block() {
    let geo = MoeLoraGeometry {
        num_tokens: 4096,
        top_k: 8,
        num_experts: 64,
        max_loras: 16,
        num_slices: 3,
        in_features: 4096,
        rank: 64,
    };
    let device = DeviceFacts { num_sms: 148, max_shared_memory: 232_448 };
    let c = derive_config(&geo, 128, 4, &device);
    // the raw occupancy ask was 1; the smem fit shrank block_k, and
    // the re-derivation RAISED the split to keep columns per split.
    assert_eq!(c.split_k, 2, "re-derived from the fitted block, not the raw ask");
    assert!(c.split_k.is_power_of_two());
}

#[test]
fn the_cache_keys_carry_the_device_facts() {
    let geo = MoeLoraGeometry {
        num_tokens: 4096,
        top_k: 8,
        num_experts: 64,
        max_loras: 16,
        num_slices: 3,
        in_features: 4096,
        rank: 64,
    };
    let a = DeviceFacts { num_sms: 148, max_shared_memory: 232_448 };
    let mut cache = ConfigCache::default();
    let c1 = cache.config_for(&geo, 4096, 128, 4, &a);
    let c2 = cache.config_for(&geo, 4096, 128, 4, &a);
    assert_eq!(c1, c2, "the unchanged key is a cache hit");
    assert_eq!(cache.derivations(), 1, "derived once");
    // a device-fact change is a NEW key — a new config, never stale.
    let c_dev = DeviceFacts { num_sms: 148, max_shared_memory: 147_456 };
    let c3 = cache.config_for(&geo, 4096, 128, 4, &c_dev);
    assert_eq!(c3.block_k, 64, "the smaller budget fits a smaller tile");
    assert_eq!(cache.derivations(), 2, "the device facts are cache-key args");
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-platform — the formulas are GPU-occupancy arithmetic (SM count, shared-memory bytes, a Triton launch config); the validator prices Rust host code, no such axis (the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ 8fde87b, Apache-2.0 — vllm/lora/ops/triton_ops/utils.py, quotes byte-verified at the pin. THE ATOMS: (a) THE OCCUPANCY SPLIT-K, verbatim: `programs = m_blocks * num_slices * cdiv(rank, block_n)` then `split_k = min(16, max(1, prev_power_of_2(2 * num_sms // programs)))` then `block_k = max(64, min(256, prev_power_of_2(in_features // split_k)))` — an occupancy-derived factor, power-of-two quantized, capped at 16, floored at 1, with block_k bounded to [64, 256]; (b) THE SMEM FIT LOOP, verbatim: `while (block_k > 64 and max_shared_memory and num_stages * (block_m + block_n) * block_k * 2 > max_shared_memory):` / `    block_k //= 2` — halve the K tile while the staged tile exceeds the device's shared-memory budget, never below the 64 floor; then the split is RE-DERIVED from the fitted block, verbatim: `split_k = max(split_k, next_power_of_2(cdiv(in_features, 16 * block_k)))` / `split_k = min(split_k, 16, max(1, prev_power_of_2(in_features // block_k)))` — the shrink raises the split so every split keeps columns, still capped at 16 and at what in_features can fill; (c) THE CACHE, verbatim `@functools.lru_cache` over `def _fused_moe_lora_two_kernel_config(op_type: str, num_tokens: int, top_k: int, num_experts: int, max_loras: int, num_slices: int, in_features: int, out_features: int, rank: int, num_sms: int, max_shared_memory: int,) -> dict[str, int | None]:` — THE DEVICE FACTS ARE CACHE-KEY ARGS: num_sms and max_shared_memory sit in the signature beside the geometry, and the caller fetches them OUTSIDE the cache (`get_max_shared_memory_bytes(device)` + `current_platform.num_compute_units(device)`) — a device-fact change is a new key and a new config, never a stale one; (d) THE BUCKET LAW feeding block_m (vllm/lora/layers/utils.py, same pin), verbatim: `# Tokens are bucketed per (lora, expert), so size BLOCK_SIZE_M to the` / `# bucket occupancy instead of the base MoE's per-expert occupancy.` / `bucket_tokens = 2 * M * top_k // (w1_shape[0] * max_loras)` / `config[\"BLOCK_SIZE_M\"] = min(max(next_power_of_2(bucket_tokens), 16), 64)`. THE LAW: a split-K factor derived from OCCUPANCY arithmetic — split_k = min(16, max(1, prev_power_of_2(2 * num_sms // programs))), cap 16, floor 1, power-of-two quantization — is paired with a shared-memory fit loop that halves block_k while the staged tile (num_stages * (block_m + block_n) * block_k * 2) exceeds the device's smem budget (never below the 64 minimum), re-derives split_k from the FITTED block (the shrink raises the split so every split keeps columns), and the whole config is cached on the FULL geometry plus the device facts, the device queries made by the caller outside the cache — never a per-call derivation, never a device probe inside a cached fn, never an uncapped split_k, never a fit loop that drops below its floor. REGIME: GEMM/MoE tile-config derivation on GPU hosts — any launch-config fn mixing geometry, occupancy arithmetic and device facts. ANTI-REGIMES: per-call device queries inside the cached fn (the cache key lies — a changed device serves the old config); uncapped split_k (the partials + reduce cost explodes past the occupancy ask); smem-fit loops that drop below the minimum block without a floor (the kernel cannot compile); static configs (nothing to derive or cache). ADJUDICATIONS (dedup verified at THIS batch's HEAD, 3+ vocabularies over rust_perf + kernel_opt): `splitk-tier-ladder-per-tier-ceiling-min-partition-inputs` (gpu_117) owns the KERNEL-side tier ladder — threadgroups-per-core asks, per-tier ceilings, per-partition input floors; THIS owns the Rust/Triton HOST-config derivation (occupancy ratio + smem fit + the cache discipline) — compose both directions; `few-outputs-split-second-pass-break-even` (gpu_175) owns the split ADMISSION for reductions (the second-pass break-even floor) — THIS prices no second pass, it sizes the split and fits the tile — compose; `occupancy-keyed-value-split-register-budget-ladder` (gpu_94) owns the occupancy-keyed ladder spending the vacancy on register budget — the occupancy-keyed family's real home (the staged row named gpu_178; gpu_178's own autotune rule is the crossover remeasure, cited next) — compose; `kernel-crossover-remeasured-per-mode-generation` (gpu_178) owns per-(generation x mode) crossover tables remeasured — adjacent (both are measured-config tables keyed on hardware facts); `verify-window-prework-loads-before-stores` (gpu_52) carries the per-(geometry, dtype) verdict cache filled at construction, never inside a forward — the cache-discipline kin, compose; `prompt-item-per-consumer-kernel-measured` (entries_13) owns the measured-cutoff-per-consumer axis — adjacent. UPSTREAM: the source's own landed shape at the pin — decision content, never a PR. Fixture: fixtures/b525_perf_fixtures.rs (the parent lane compiles) — the fixture intent: prev_power_of_2 quantization, the 16-cap/1-floor, the smem halving loop with its 64 floor, the split re-derivation from the fitted block, and the cache keyed on geometry+device with a device-fact change producing a different config (a hit on the unchanged key). Plan 501 / Batch 525 (the 12-14c delta-sweep staged pool REMAINDER, SL-14).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── SL-16: the streamed tool-call name emits before the
        // arguments header validates ──
        // Source: vllm @ 5a57e68, Apache-2.0.
        PerfRule {
            rule_id: "streaming-tool-name-emits-before-arguments-validation".to_string(),
            name: "Emit the streamed tool-call name as soon as its key closes; validate the arguments header at the transition, after the emission — a missing or invalid header fails the stream but never loses the already-parsed name".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// buggy_code: the header-mode parser withholds the tool name until
// the whole arguments header validates — the parsed name sits in a
// pending slot that is only flushed when the arguments key validates;
// a missing or invalid arguments header returns the parse error AND
// loses the name (the consumer gets an error and NO call row), so an
// already-parsed, independently-meaningful name is erased by a
// malformed tail.
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
pub enum ParseError {
    /// the separator / arguments key did not validate; the tail is
    /// carried so the caller sees what remained unparsed.
    InvalidArgumentsHeader { tail: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCallDelta {
    pub tool_index: usize,
    pub name: Option<String>,
    pub arguments: String,
}

#[derive(Default)]
pub struct StreamParser {
    calls: Vec<ToolCallDelta>,
    pending_name: String,
    in_header: bool,
}

impl StreamParser {
    pub fn calls(&self) -> &[ToolCallDelta] {
        &self.calls
    }

    /// the name accumulates while the arguments header is pending.
    pub fn feed_name(&mut self, name: &str) {
        self.in_header = true;
        self.pending_name.push_str(name);
    }

    /// THE DEFECT: the name is emitted only AFTER the arguments
    /// header validates — a malformed tail takes the name with it.
    pub fn feed_tail(&mut self, tail: &str) -> Result<(), ParseError> {
        if !self.in_header {
            return Ok(());
        }
        if !valid_arguments_header(tail) {
            // the name was parsed and meaningfully streamed already —
            // and it dies here with the invalid header.
            self.pending_name.clear();
            return Err(ParseError::InvalidArgumentsHeader { tail: tail.to_string() });
        }
        self.calls.push(ToolCallDelta {
            tool_index: 0,
            name: Some(std::mem::take(&mut self.pending_name)),
            arguments: String::new(),
        });
        self.in_header = false;
        Ok(())
    }
}

fn valid_arguments_header(tail: &str) -> bool {
    let rest = tail.trim_start().strip_prefix(',').unwrap_or("");
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix("\"parameters\"") else {
        return false;
    };
    rest.trim_start().starts_with(':')
}

#[test]
fn an_invalid_tail_erases_the_parsed_name() {
    let mut p = StreamParser::default();
    p.feed_name("weather");
    let err = p.feed_tail(",\"wrong\":{}");
    assert!(err.is_err());
    // THE DEFECT: the consumer never sees the name.
    assert!(p.calls().is_empty(), "the parsed name died with the tail");
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the tool NAME emits as soon as its key closes — the
// separator before the arguments advances the parser without emitting
// a delta, the emission pushes the call row with its name, and the
// parser transitions to the arguments-start state; the separator and
// the arguments key are validated THERE, after the emission — a
// missing or invalid arguments header fails the STREAM (typed error
// carrying the unparsed tail) but the already-emitted name survives in
// the call row. The name is emitted exactly once; the argument value
// streams after it.
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
pub enum ParseError {
    /// the separator / arguments key did not validate; the tail is
    /// carried so the caller sees what remained unparsed. The
    /// already-emitted call row is untouched.
    InvalidArgumentsHeader { tail: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCallDelta {
    pub tool_index: usize,
    pub name: Option<String>,
    pub arguments: String,
}

#[derive(Default)]
pub struct StreamParser {
    calls: Vec<ToolCallDelta>,
    pending_name: String,
    mode: Mode,
}

#[derive(Default, PartialEq)]
enum Mode {
    /// parse a complete function name without waiting for the
    /// arguments key.
    #[default]
    Header,
    /// the separator advanced the parser; validate the arguments key
    /// here — AFTER the name emission.
    ArgumentsStart,
    /// the value streams; every chunk appends to the open call.
    Arguments,
}

impl StreamParser {
    pub fn calls(&self) -> &[ToolCallDelta] {
        &self.calls
    }

    /// Header mode: parse a complete function name without waiting
    /// for the arguments key.
    pub fn feed_name(&mut self, name: &str) {
        self.pending_name.push_str(name);
    }

    /// THE FIX: the key closing emits the name FIRST; validation of
    /// the separator and the arguments key happens at the transition.
    pub fn advance(&mut self, chunk: &str) -> Result<(), ParseError> {
        match self.mode {
            Mode::Header => {
                // the separator advances the parser without emitting a
                // delta — the emission is the call row itself.
                self.calls.push(ToolCallDelta {
                    tool_index: 0,
                    name: Some(std::mem::take(&mut self.pending_name)),
                    arguments: String::new(),
                });
                self.mode = Mode::ArgumentsStart;
                self.validate_arguments_header(chunk)
            }
            Mode::ArgumentsStart => self.validate_arguments_header(chunk),
            Mode::Arguments => {
                self.stream_arguments(chunk);
                Ok(())
            }
        }
    }

    /// Validate the separator and arguments key before streaming the
    /// value.
    fn validate_arguments_header(&mut self, tail: &str) -> Result<(), ParseError> {
        if valid_arguments_header(tail) {
            self.mode = Mode::Arguments;
            Ok(())
        } else {
            // the stream FAILS — the name already emitted stays.
            Err(ParseError::InvalidArgumentsHeader { tail: tail.to_string() })
        }
    }

    fn stream_arguments(&mut self, chunk: &str) {
        if let Some(open) = self.calls.last_mut() {
            open.arguments.push_str(chunk);
        }
    }
}

fn valid_arguments_header(tail: &str) -> bool {
    let rest = tail.trim_start().strip_prefix(',').unwrap_or("");
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix("\"parameters\"") else {
        return false;
    };
    rest.trim_start().starts_with(':')
}

#[test]
fn streamed_name_survives_a_missing_or_invalid_arguments_header() {
    for suffix in ["", ",\"wrong\":{}"] {
        let mut p = StreamParser::default();
        p.feed_name("weather");
        let Err(err) = p.advance(suffix) else {
            panic!("a missing or invalid header fails the stream");
        };
        assert_eq!(err, ParseError::InvalidArgumentsHeader { tail: suffix.to_string() });
        assert_eq!(p.calls().len(), 1, "the emitted call row survives the failure");
        assert_eq!(p.calls()[0].name.as_deref(), Some("weather"));
        assert!(p.calls()[0].arguments.is_empty());
    }
}

#[test]
fn valid_arguments_header_streams_the_value_after_the_name() {
    let mut p = StreamParser::default();
    p.feed_name("weather");
    p.advance(", \"parameters\": {").unwrap();
    p.advance("\"city\": \"oslo\"}").unwrap();
    assert_eq!(p.calls()[0].name.as_deref(), Some("weather"));
    assert_eq!(p.calls()[0].arguments, "\"city\": \"oslo\"}");
}

#[test]
fn the_name_is_emitted_exactly_once() {
    let mut p = StreamParser::default();
    p.feed_name("weather");
    p.advance(", \"parameters\": {").unwrap();
    p.advance("rest").unwrap();
    assert_eq!(p.calls().len(), 1, "the emission happened once, at the key close");
    assert_eq!(p.calls()[0].arguments, "rest", "later chunks stream as arguments");
}

#[test]
fn invalid_separator_arms_fail_but_keep_the_name() {
    for arm in [";\"parameters\":{}", ",\"wrong\":{}", ",\"parameters\" {}"] {
        let mut p = StreamParser::default();
        p.feed_name("weather");
        assert!(p.advance(arm).is_err(), "the arm {arm:?} must fail validation");
        assert_eq!(p.calls()[0].name.as_deref(), Some("weather"), "the name is kept");
    }
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — a streaming-protocol ordering law (the win is a parse-ORDER contract: what the consumer sees when a later header fails), no latency axis the validator prices (the Batch-136 annotation class). SOURCE: vllm-project/vllm @ 5a57e68, Apache-2.0 — rust/src/parser/src/tool/json/mod.rs + rust/src/chat/src/output/default/unified.rs, quotes byte-verified at the pin. THE ATOMS: (a) THE HEADER MODE ARM, verbatim: `JsonToolCallMode::Header => tool_call_name(input, config).map(|function_name| JsonToolCallEvent::ToolCallHeader { function_name }),` with its doc comments verbatim: `/// Parse a complete function name without waiting for the arguments key.` and `/// The separator before the arguments advances the parser without emitting a delta.` and `/// Validate the separator and arguments key before streaming the value.`; (b) THE EMISSION SITE (unified.rs), verbatim: `output.push_call(ToolCallDelta { tool_index, name: Some(function_name),` — the old shape transitioned straight into `Arguments { json_scan: ... }` after emitting; the fixed shape sets `self.mode = JsonToolCallMode::ArgumentsStart;` — the name event and the arguments-validation state are two steps with the emission between them; (c) THE TEST (unified.rs), verbatim name `async fn streamed_name_survives_a_missing_or_invalid_arguments_header() {` over the suffixes `\"\"` and `,\"wrong\":{}` (raw-string literals in source) asserting `assert_eq!(name, \"weather\");` / `assert!(call.arguments.is_empty());` / `assert_eq!(message.text(), suffix);` — the stream FAILED (the error message's text is the suffix) and the name still arrived; (d) THE PARSER-SIDE SIBLING (mod.rs), verbatim name `fn early_name_keeps_arguments_header_validation_and_reset()` with the invalid-header arms `;\"parameters\":{}` / `,\"wrong\":{}` / `,\"parameters\" {}` (raw-string literals in source) all is_err() while `output.calls()[0]` keeps the name — validation is KEPT, the name is not withheld for it. THE LAW: in a streaming tool-call parser the tool NAME emits as soon as its key closes — a missing or invalid arguments header must fail the STREAM (the parse error surfaces, typed, carrying what remained unparsed) but must not lose or withhold the already-parsed name (the consumer sees the call row with its name and empty arguments); the separator advances the parser without emitting a delta, and the separator + arguments key are validated at the ArgumentsStart transition — AFTER the emission, never before it; a malformed tail erases nothing already streamed. REGIME: streamed structured-output parsers (tool calls, function calls, SSE JSON events) where a prefix of the event is independently meaningful. ANTI-REGIMES: protocols where the name is not independently meaningful (nothing to preserve); parsers that withhold the name until the whole object validates (a malformed tail erases an already-streamed name — the defect); validation-free parsers (the law REQUIRES the arguments header still validate — early emission must not skip the check). ADJUDICATIONS (both directions): `streaming-first-chunk-emits-before-the-batch-threshold` (entries_128) owns the stream-head vs steady-batch split at the BATCHING plane (when the first emission leaves the producer) — THIS owns the name-vs-validation ordering INSIDE one event (what a parser emits before it validates the rest) — compose both directions, never merge; `ui-event-stream-sampled-gate-terminal-forward` (entries_70) owns sampled-gate terminal forwarding on an event stream — adjacent (both about what reaches the consumer of a stream, different plane). UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b525_perf_fixtures.rs — the fixture intent: a header-mode parser emitting the name on key-close, then a missing (`\"\"`) or invalid (`,\"wrong\":{}`) arguments header failing validation while the name survives in the call row with empty arguments; the valid-header control streams the value after the name; the invalid-separator arms (`;` separator, wrong key, missing colon) all fail while keeping the name. Plan 501 / Batch 525 (the 12-14c delta-sweep staged pool REMAINDER, SL-16).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── SL-17: the stage-memory fit binds the whole-model plan ──
        // Source: vllm @ a5fa251, Apache-2.0.
        PerfRule {
            rule_id: "stage-memory-fit-binds-whole-model-plan".to_string(),
            name: "Fit a whole-model fact (max_model_len) against EVERY pipeline stage's memory — the stage's budget is the min over its workers, groups project per stage by the stage's layers, and the check requires every stage to hold one request of the fitted length".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// buggy_code: the KV-cache plan fits max_model_len against ONE
// reference (the first stage's memory — or, variants of the same
// defect, a mean or a global aggregate) and checks nothing per stage —
// a pipeline whose second stage holds less memory serves the fitted
// length until a request lands there and dies; stages are planned
// from a single reference instead of each stage's least worker, and
// worker plans are re-derived per worker instead of copied from their
// stage's plan.
#![allow(dead_code)]

#[derive(Clone)]
pub struct GroupPlan {
    /// the layers this group serves (whole-model fact).
    pub layers: Vec<usize>,
    /// bytes of KV per token for this group.
    pub bytes_per_token: usize,
}

/// THE DEFECT: ONE reference — the first stage. The other stages are
/// never asked; the fit reads the mean of the memories in other
/// variants of the same shape.
pub fn fit_max_model_len_naive(
    global: &[GroupPlan],
    stage_memories: &[usize],
    configured: Option<usize>,
) -> usize {
    let bytes = global.iter().map(|g| g.bytes_per_token).sum::<usize>().max(1);
    let fit = stage_memories[0] / bytes;
    match configured {
        Some(c) => c.min(fit),
        None => fit,
    }
}

/// THE DEFECT: nothing per stage — the check reads the same single
/// reference the fit used, so a smaller later stage passes here and
/// dies at serve time.
pub fn check_naive(_stage_memories: &[usize], _max_model_len: usize) -> Result<(), String> {
    Ok(())
}

/// THE DEFECT: each worker re-derives its own plan from the global
/// groups — a per-worker derivation that can drift from the stage.
pub fn worker_plan_naive(stage: &GroupPlan, worker: usize) -> GroupPlan {
    let _ = worker;
    stage.clone()
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the plan projects the whole-model groups onto each
// pipeline stage by the stage's layers, prices each stage with the
// LEAST memory among its workers, fits max_model_len against EVERY
// stage (the binding constraint is the least stage, never the mean or
// the first), and the check requires every stage to hold at least one
// request of the fitted length — a stage that cannot raises a typed
// error naming the stage. Worker configs are copied from their stage's
// config; a stage holding no layer of some kind still plans with the
// whole model's group structure.
#![allow(dead_code)]

#[derive(Clone, Debug, PartialEq)]
pub struct GroupPlan {
    /// the whole-model layer ids this group serves.
    pub layers: Vec<usize>,
    /// bytes of KV per token for this group.
    pub bytes_per_token: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StagePlan {
    pub stage: usize,
    /// the whole-model groups projected onto this stage's layers — a
    /// group with none of its layers here still projects (the whole
    /// model's group structure is shared) and contributes no bytes.
    pub groups: Vec<GroupPlan>,
    /// min(memory of this stage's workers).
    pub memory: usize,
}

#[derive(Debug)]
pub struct PlanError {
    pub stage: usize,
    pub max_model_len: usize,
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "to serve at least one request with the model's max seq len ({}), stage {} holds too little memory",
            self.max_model_len, self.stage
        )
    }
}

fn stage_bytes_per_token(s: &StagePlan) -> usize {
    s.groups
        .iter()
        .filter(|g| !g.layers.is_empty())
        .map(|g| g.bytes_per_token)
        .sum::<usize>()
        .max(1)
}

/// Project the groups onto each pipeline stage. The workers of a stage
/// hold the same layers, so a stage plans with the least memory any of
/// its workers has.
pub fn project_stages(
    global: &[GroupPlan],
    stage_layers: &[Vec<usize>],
    worker_memories: &[usize],
    workers_per_stage: usize,
) -> Vec<StagePlan> {
    stage_layers
        .iter()
        .enumerate()
        .map(|(stage, layers)| {
            let groups = global
                .iter()
                .map(|g| GroupPlan {
                    layers: g.layers.iter().copied().filter(|l| layers.contains(l)).collect(),
                    bytes_per_token: g.bytes_per_token,
                })
                .collect();
            let chunk =
                &worker_memories[stage * workers_per_stage..(stage + 1) * workers_per_stage];
            let memory = chunk.iter().copied().min().unwrap_or(0);
            StagePlan { stage, groups, memory }
        })
        .collect()
}

/// THE WHOLE-MODEL FIT: the largest length EVERY stage can hold — the
/// least stage binds, never the mean or the first.
pub fn fit_max_model_len(stages: &[StagePlan]) -> usize {
    stages
        .iter()
        .map(|s| s.memory / stage_bytes_per_token(s))
        .min()
        .unwrap_or(0)
}

/// THE CHECK: EVERY stage must hold at least one request of the fitted
/// length — a violation raises typed, naming the stage.
pub fn check(stages: &[StagePlan], max_model_len: usize) -> Result<(), PlanError> {
    for s in stages {
        let needed = stage_bytes_per_token(s).saturating_mul(max_model_len);
        if needed > s.memory {
            return Err(PlanError { stage: s.stage, max_model_len });
        }
    }
    Ok(())
}

/// Worker configs are COPIED from their stage's config — never derived
/// per worker.
pub fn worker_configs(stages: &[StagePlan], workers_per_stage: usize) -> Vec<StagePlan> {
    stages
        .iter()
        .flat_map(|s| std::iter::repeat(s.clone()).take(workers_per_stage))
        .collect()
}

fn demo_world() -> (Vec<GroupPlan>, Vec<Vec<usize>>, Vec<usize>, usize) {
    let global = vec![
        GroupPlan { layers: vec![0, 1, 2, 3], bytes_per_token: 6 },
        GroupPlan { layers: vec![4, 5], bytes_per_token: 4 },
    ];
    let stage_layers = vec![vec![0, 1, 2, 3], vec![4, 5]];
    let worker_memories = vec![30_000, 30_000, 10_000, 10_000];
    (global, stage_layers, worker_memories, 2)
}

#[test]
fn the_whole_model_fits_to_the_least_stage_not_the_mean() {
    let (global, layers, mems, wps) = demo_world();
    let stages = project_stages(&global, &layers, &mems, wps);
    let fit = fit_max_model_len(&stages);
    // stage 0 holds 30_000/6 = 5_000; stage 1 holds 10_000/4 = 2_500.
    assert_eq!(fit, 2_500, "the least stage binds");
    // the mean-memory fit (20_000 / mean-bytes 5 = 4_000) would
    // overserve stage 1 by 1.6x.
    assert!(fit < 4_000, "never the mean: the mean fit overserves the least stage");
}

#[test]
fn every_stage_must_hold_one_request_of_the_fitted_length() {
    let (global, layers, mems, wps) = demo_world();
    let stages = project_stages(&global, &layers, &mems, wps);
    let fit = fit_max_model_len(&stages);
    assert!(check(&stages, fit).is_ok(), "the fitted length serves on every stage");
    let err = check(&stages, fit + 1).unwrap_err();
    assert_eq!(err.stage, 1, "the least stage is the one that cannot");
    assert_eq!(err.max_model_len, fit + 1);
}

#[test]
fn a_stage_holding_no_layer_of_a_kind_still_plans_and_binds() {
    let (global, layers, mems, wps) = demo_world();
    let stages = project_stages(&global, &layers, &mems, wps);
    let s1 = &stages[1];
    // the whole model's group structure projects onto stage 1 — group
    // A holds none of its layers there, yet the group is present.
    assert_eq!(s1.groups.len(), 2);
    assert!(s1.groups[0].layers.is_empty(), "no layer of that kind on this stage");
    // ...and the stage still BINDS the whole-model fit (2_500 here).
    assert_eq!(fit_max_model_len(&stages), 2_500);
}

#[test]
fn worker_configs_copy_their_stage() {
    let (global, layers, mems, wps) = demo_world();
    let stages = project_stages(&global, &layers, &mems, wps);
    let workers = worker_configs(&stages, wps);
    assert_eq!(workers.len(), stages.len() * wps);
    for (i, w) in workers.iter().enumerate() {
        assert_eq!(w, &stages[i / wps], "each worker is a copy of its stage's plan");
    }
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content (staged C+/B−), suggestion-only NotBenchable-by-domain — a serving memory-planning law (the win is a plan contract: which length the whole model may serve), no latency axis the validator prices (the Batch-136 annotation class). SOURCE: vllm-project/vllm @ a5fa251, Apache-2.0 — vllm/v1/core/kv_cache_planning.py, quotes byte-verified at the pin. THE ATOMS: (a) THE FIT-AND-CHECK SIGNATURE, verbatim: `def _fit_and_check_kv_cache_memory(builder: KVCacheConfigBuilder, vllm_config: VllmConfig, groups_per_stage: list[list[KVCacheGroup]], available_memory: list[int], after_warmup: bool = False) -> None:` with its docstring verbatim: `\"\"\"Fit max_model_len to available_memory of each pipeline stage when it` / `was set to -1, then check that every stage holds a request of that length.` / `\"\"\"`; (b) THE PER-STAGE PROJECTION, verbatim: `stage_layers = [frozenset(layers) for layers in layer_configs[::workers_per_stage]]` then `groups_per_stage = [` / `    [group.for_layers(layers) for group in global_kv_cache_groups]` / `    for layers in stage_layers` / `]` and `stage_memory = [` / `    min(chunk) for chunk in chunk_list(available_memory, workers_per_stage)` / `]` — the groups project PER STAGE by the stage's layers and a stage's budget is the MIN over its workers; (c) THE PLAN DOCSTRING'S STEPS, verbatim: `3. Project the groups onto each pipeline stage. The workers of a stage` / `   hold the same layers, so a stage plans with the least memory any of its` / `   workers has.` / `4. Handle auto-fit max_model_len and memory checks for each stage.`; (d) THE ADMISSION CHECK, verbatim: `raise ValueError(` / `    f\"To serve at least one request with the model's max seq len \"` / `    f\"({vllm_config.model_config.max_model_len}), \"` — a stage that cannot hold one request of the fitted length refuses the plan by name; (e) THE WHOLE-MODEL FACTS (tests/v1/core/test_kv_cache_planning.py, same pin — DISCLOSED: this comment lives in a TEST docstring, not source), verbatim: `def test_workers_share_the_whole_model_stages():` / `    \"\"\"The scheduler's config holds every layer and no tensors, each worker's` / `    its PP stage's layers and tensors, and all share the whole model's groups` / `    and stages, so whole-model facts read the same on every stage, even one` / `    holding no layer of some kind.\"\"\"`; (f) THE WORKER COPY, verbatim: `worker_configs = [copy(stage) for stage in stage_configs for _ in range(workers_per_stage)]` — worker configs are copied from their stage's config, never derived per worker. DISCLOSED NUANCES (both verified at the pin): the whole-model-facts comment lives in a test docstring (atom (e)); `_auto_fit_max_model_len` retains a stale param name `projected_groups_per_worker` though it now receives per-stage groups — the behavior is per-stage, the name is drift. THE LAW: a memory fit that binds a WHOLE-MODEL fact (max_model_len) must be fitted and checked against EVERY pipeline stage's memory — the stage's budget is the MIN over its workers, the groups project per stage by the stage's layers, and the check requires every stage to hold at least one request of the fitted length — never fit against a single stage, a mean or a global aggregate, never plan stages independently then join: the per-stage fit is the binding constraint, and a stage holding no layer of some kind still plans (and binds) with the whole model's group structure. REGIME: pipeline-parallel serving planners, multi-stage memory budgets, any whole-model admission sized against per-stage capacity. ANTI-REGIMES: fitting against the max or mean stage (a stage below the mean serves the fitted length until a request lands there and dies); planning stages independently then joining (no whole-model fact exists to check); a stage whose worker memories are unequal planning from the mean worker (the least worker is the stage's budget). ADJUDICATIONS: `exact-capacity-admission-planner` (entries_156) owns the per-frame admission batch computed to land EXACTLY (verified slots + evictable − reserved) — THIS owns the whole-model memory fit across pipeline stages — compose; `admission-tracker-cap-evicts-unprotected-first-else-skips` (entries_133) and `two-class-eviction-unleased-before-leased` (entries_133) own the KV-offload admission/eviction axes of the same family — the per-key/per-chunk plane beside this per-stage plane, compose cites; `kv-growth-demand-doubling` (entries_155) owns per-stream KV growth toward the context cap — adjacent (KV memory, different granularity: one stream's buffer vs the whole model's plan); the staged `gpu_27 vllm-wide planning owner` kin was DROPPED at T0 — entries_gpu_27 holds PrismML bitplane/scratch rules, no planning owner (kinship correction recorded). UPSTREAM: the source's own landed shape at the pin — decision content, never a PR. Fixture: fixtures/b525_perf_fixtures.rs — the fixture intent: a two-stage planner where stage 2 has less memory — the whole-model max_model_len fits to stage 2 (the least stage), not the mean; a configured length past stage 2's bound refuses typed naming the stage; a stage holding no layer of a kind still plans and still binds; worker configs copy their stage. Plan 501 / Batch 525 (the 12-14c delta-sweep staged pool REMAINDER, SL-17).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── SL-18's vllm half: the test operands backed like
        // production ──
        // Source: vllm @ 641ff04, Apache-2.0.
        PerfRule {
            rule_id: "test-operands-backed-like-production".to_string(),
            name: "A test exercising a hardware path whose access reaches past the logical operand extent backs its operands with real storage at the production access span — never bare views — or the test passes what production would fault".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// buggy_code: the test passes the operands straight into the bmm —
// bare logical views whose backing store is exactly the logical
// extent. The kernel's descriptor access reads up to 128 KiB past
// each operand's base however few rows are used, so the bare-view arm
// reads the POOL'S NEIGHBORS: the harness "passes" (no fault — the
// pool is bigger than the operand), but the bytes are foreign, and at
// an allocation boundary the same span faults the way production
// would.
#![allow(dead_code)]

pub const MIN_OPERAND_BYTES: usize = 128 * 1024;

/// a bare view: the logical extent only. Its backing store IS the
/// logical extent — nothing guarantees the production access span.
#[derive(Clone, Copy, Debug)]
pub struct BareView {
    pub base: usize,
    pub logical_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReadOutcome {
    /// every descriptor read stayed inside the operand's own storage.
    InBacking,
    /// a read escaped the operand's backing and landed in pool
    /// neighbors — masked: the harness cannot see it.
    EscapedIntoNeighbors { reached: usize, backing: usize },
    /// the escaped read ran past the allocation — the fault
    /// production would raise.
    Faulted { reached: usize, backing: usize },
}

/// the allocator's arena: bare views are carved back-to-back, so a
/// read past one operand's extent lands in the NEXT operand's bytes.
pub struct Pool {
    pub bytes: Vec<u8>,
    cursor: usize,
}

impl Pool {
    pub fn new(capacity: usize) -> Self {
        Self { bytes: vec![0u8; capacity], cursor: 0 }
    }

    /// THE DEFECT: the bare allocation — exactly the logical extent,
    /// no span padding.
    pub fn alloc_bare(&mut self, logical: usize) -> BareView {
        let base = self.cursor;
        self.cursor += logical;
        BareView { base, logical_bytes: logical }
    }

    pub fn write(&mut self, at: usize, bytes: &[u8]) {
        self.bytes[at..at + bytes.len()].copy_from_slice(bytes);
    }
}

/// the descriptor access: reads max(logical, MIN_OPERAND_BYTES) past
/// each base REGARDLESS of the row count — the hardware span law.
pub fn descriptor_read(pool: &Pool, op: &BareView) -> (Vec<u8>, ReadOutcome) {
    let reached = op.logical_bytes.max(MIN_OPERAND_BYTES);
    let end = (op.base + reached).min(pool.bytes.len());
    let bytes = pool.bytes[op.base..end].to_vec();
    let outcome = if op.base + reached > pool.bytes.len() {
        ReadOutcome::Faulted { reached, backing: op.logical_bytes }
    } else if reached > op.logical_bytes {
        ReadOutcome::EscapedIntoNeighbors { reached, backing: op.logical_bytes }
    } else {
        ReadOutcome::InBacking
    };
    (bytes, outcome)
}

#[test]
fn the_bare_view_passes_what_production_would_fault() {
    let mut pool = Pool::new(512 * 1024);
    let op0 = pool.alloc_bare(16);
    let op1 = pool.alloc_bare(16);
    pool.write(op1.base, &[0xAB; 16]); // the neighbor's values
    let (bytes, outcome) = descriptor_read(&pool, &op0);
    // THE DEFECT: no fault — the pool is bigger than the operand —
    // but the descriptor read the NEIGHBOR's bytes.
    assert_eq!(
        outcome,
        ReadOutcome::EscapedIntoNeighbors { reached: MIN_OPERAND_BYTES, backing: 16 }
    );
    assert!(bytes[16..32].iter().all(|&b| b == 0xAB), "the read escaped into operand 1");
    // at a tight allocation the same span faults outright.
    let small = Pool::new(64 * 1024);
    let op = small.alloc_bare(8);
    let (_, outcome) = descriptor_read(&small, &op);
    assert_eq!(outcome, ReadOutcome::Faulted { reached: MIN_OPERAND_BYTES, backing: 8 });
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the harness BACKS each operand with real storage at
// the production access span before the bmm — a fresh buffer of at
// least MIN_OPERAND_BYTES with the logical values copied in (the
// model of `operand(*shape).copy_(x)`) — so even a one-token layer's
// reads stay inside the operand's own backing; the purely-logical
// control accessor (no hardware span) needs no backing, which is the
// anti-regime.
#![allow(dead_code)]

pub const MIN_OPERAND_BYTES: usize = 128 * 1024;

#[derive(Clone, Copy, Debug)]
pub struct LogicalView {
    pub logical_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReadOutcome {
    /// every descriptor read stayed inside the operand's own storage.
    InBacking,
}

/// THE FIX: `operand(*shape).copy_(x)` — a real backing buffer sized
/// to the production access span, the logical values copied in.
pub struct BackedOperand {
    pub logical_bytes: usize,
    pub backing: Vec<u8>,
}

impl BackedOperand {
    pub fn from_logical(x: &LogicalView, values: &[u8]) -> Self {
        let span = x.logical_bytes.max(MIN_OPERAND_BYTES);
        let mut backing = vec![0u8; span];
        backing[..values.len()].copy_from_slice(values);
        Self { logical_bytes: x.logical_bytes, backing }
    }
}

/// the accessor is UNCHANGED — the same span law; the backed operand
/// CONTAINS every byte it reaches, so the reads are its own.
pub fn descriptor_read_backed(op: &BackedOperand) -> (Vec<u8>, ReadOutcome) {
    let reached = op.logical_bytes.max(MIN_OPERAND_BYTES);
    let bytes = op.backing[..reached].to_vec();
    (bytes, ReadOutcome::InBacking)
}

/// the CONTROL: a purely logical accessor reads exactly the logical
/// extent — no hardware span, no backing needed (the anti-regime).
pub fn logical_read(x: &LogicalView, storage: &[u8]) -> Vec<u8> {
    storage[..x.logical_bytes].to_vec()
}

#[test]
fn the_backed_operand_reads_only_its_own_storage() {
    let values: Vec<u8> = (1..=16).collect();
    let op = BackedOperand::from_logical(&LogicalView { logical_bytes: 16 }, &values);
    let (bytes, outcome) = descriptor_read_backed(&op);
    assert_eq!(outcome, ReadOutcome::InBacking, "the span stayed in the operand");
    assert_eq!(bytes.len(), MIN_OPERAND_BYTES);
    assert_eq!(&bytes[..16], &values[..], "the logical values are the operand's own");
    assert!(bytes[16..].iter().all(|&b| b == 0), "the span padding is the copy's own");
}

#[test]
fn even_a_one_token_layer_backs_the_full_span() {
    let values: Vec<u8> = (1..=16).collect();
    let op = BackedOperand::from_logical(&LogicalView { logical_bytes: 16 }, &values);
    // the sibling test's assertion shape: backed >= MIN_OPERAND_BYTES
    // however few rows are used.
    assert!(op.backing.len() >= MIN_OPERAND_BYTES, "backing must span the access");
}

#[test]
fn a_purely_logical_accessor_needs_no_backing() {
    let storage: Vec<u8> = (0..16).collect();
    let view = LogicalView { logical_bytes: 16 };
    let bytes = logical_read(&view, &storage);
    assert_eq!(bytes.len(), 16, "a logical accessor reads exactly the extent");
    assert_eq!(bytes, storage, "and nothing past it — no span to back");
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — a test-parity law (the Batch-136 taxonomy posture: the validator prices Rust deltas but the law is test-instrument honesty — a test that passes what production would fault). SOURCE: vllm-project/vllm @ 641ff04, Apache-2.0 — tests/models/inkling2/test_moe.py, quotes byte-verified at the pin. THE ATOMS: (a) THE BEFORE — the operands list passed straight into the TRT-LLM-gen bmm unbacked, verbatim: `out = bmm(` / `    act,` / `    swizzle(act_scale),` / `    row_scale,`; (b) THE AFTER — the same operands backed at the SM100 arm only, verbatim: `operands = [act, swizzle(act_scale), row_scale]` then `if use_sm100_kernels():` then `    # Backed like production's operands (see test_gemm_operands_span_128kib).` then `    operands = [` / `        x` / `        if x is None` / `        else bmm_module.operand(*x.shape, dtype=x.dtype, device=\"cuda\").copy_(x)` / `        for x in operands` / `    ]` — each operand becomes a real allocation with the logical values copied in; (c) THE SIBLING TEST'S RATIONALE, verbatim: `def test_gemm_operands_span_128kib(dist_init, monkeypatch, fmt: str):` / `    \"\"\"The expert GEMMs' TMA accesses can reach 128 KiB past each operand's` / `    base however few rows are used: even a one-token layer backs every` / `    operand and output of both GEMMs with that much memory.\"\"\"` and its assertion verbatim: `assert backed >= bmm_module.MIN_OPERAND_BYTES, (tensor.shape, backed)`. ROUTING NOTE (plan 501's consumed-face carve): the tensorfold `f9bf1a4` arm of this same law is the vllm dialect's sibling — its FACE half routed to plan 500's F3, carried on the CONSUMING-SIZE rider host `admission-tests-the-bound-the-admitted-mode-serves` (entries_45); THIS row owns the vllm `641ff04` law half. THE LAW: a test exercising a hardware path whose access pattern reaches BEYOND the logical operand extent (TMA descends 128 KiB past an operand's base regardless of row count) must BACK its operands with real storage at the production access span — never bare views or suballocated tensors — or the test passes what production would fault: the bare view may sit in a pool whose neighbors mask the out-of-bounds read (the harness sees no fault; the bytes are foreign), and at an allocation boundary the same span faults outright. REGIME: tests of DMA/TMA/async-copy kernels, descriptor-based access paths, any hardware accessor whose span is not the logical extent. ANTI-REGIMES: purely-logical kernels (no hardware access span — the control arm: a logical accessor needs no backing); tests already exercising the backing path (double-backing is harmless but noise); spans guaranteed within the logical extent by the kernel's own contract. ADJUDICATIONS: `admission-tests-the-bound-the-admitted-mode-serves` (entries_45) owns the tested-quantity-vs-consuming-size axis (its CONSUMING-SIZE rider: the test quantity must be the size the admitted mode CONSUMES, never a derivative) — the test-parity family's quantity half; THIS owns the operand-BACKING half (the test's storage must span what the hardware REACHES) — compose both directions; `benchmark-input-distribution-realism` (entries_98) owns the input-VALUES realism axis (zeros and uniform-random both lie) — THIS owns the input-STORAGE realism axis (the backing extent) — compose, the two realism axes of one test-honesty family; `whole-matrix-unpack-pass-rows-per-tile-gate` (gpu_148, verified real) owns the cross-grid unpack-amortization calculus — distinct axis, disclosed not cited as kin; `stream-drain-free-source-during-build` (gpu_04, verified real) owns build-time source drain for peak host memory — distinct axis, same disclosure. UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b525_perf_fixtures.rs — the fixture intent: a fake descriptor accessor reading MIN_OPERAND_BYTES past a logical extent — the bare-view arm reads pool neighbors (masked) or faults at the pool end, the backed arm reads only its own storage, a one-token layer still backs the full span (`backed >= MIN_OPERAND_BYTES`), plus the control that a purely-logical accessor needs no backing. Plan 501 / Batch 525 (the 12-14c delta-sweep staged pool REMAINDER, SL-18's vllm half).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
