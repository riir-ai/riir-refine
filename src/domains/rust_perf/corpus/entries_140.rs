//! Batch 474 tranche 1 — the PcificLtd/perence `rust_perf` batch (Plan 452
//! T1; Research 486). SEVEN rules, `entries_140`, all from ONE source:
//!
//! github.com/PcificLtd/perence — the from-scratch Rust + CUDA serving
//! engine for Qwen4-35B-A3B-NVFP4 + `DFlash2` @ pin
//! `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT — Pcific Marketplaces
//! Ltd; outbound-PR lane OPEN in principle, though this is a
//! from-scratch engine: the mined content is their own decisions, not
//! fix-shaped leads against a third party — the P113 fix-space check
//! mostly N/A; WIP-repo caveat: self-described "under active
//! architectural overhaul ... until V12 is tagged", so the PIN is
//! load-bearing; T0 shallow clone `.raw/perence` 2026-12-08, HEAD ==
//! pin VERIFIED by this lane before authoring).
//!
//! R1 `prefix-eviction-value-cost-per-page` (caching, the BENCHABLE
//! lead): score each eviction candidate by recompute VALUE PER PAGE —
//! hits × (full-sweep floor + per-token recompute + typed hand-pin
//! bonus) ÷ residency pages — evict the MINIMUM with the recency
//! tie-break, loop until just enough pages are freed. Three new axes:
//! per-page value normalization, the floor-amortization term (crossover
//! T ≈ 300 tokens: 15/T == 0.05; below it SHORT prefixes carry higher
//! per-page value; above it the score degenerates to LFU — the
//! pre-registered tie regime), and the partial-eviction loop. TWO
//! source flaws carried as the rule's own falsifiers: (F1) `hit_count` is
//! never decayed in the source — the caller owes per-epoch decay; (F2)
//! the "GDN bonus" is `auto.is_none()` at the sole caller — a hand-pin
//! stand-in, typed input, never claimed as accelerator-state pricing.
//! FOUR-arm pre-registered bench (value-density vs LFU-decayed — the
//! honest opponent per gate round 1 — plus LRU and B461 tail-first
//! control arms asserted in `make_input`); the tie clause is
//! pre-registered: a full tie folds R1 to a face on
//! `decayed-frequency-eviction-recency-tiebreak-route-protection`,
//! grade B+ → B, yield restated same commit.
//!
//! R3-R8 — the measurement-honesty family (corpus-ZERO before this
//! batch per the Research-486 dedup; every rule suggestion-only
//! NotBenchable-by-domain): R3 `censored-quantile-failures-as-infinity-
//! insufficient-n-typed` (failures enter the scored distribution as
//! +inf; a typed per-quantile sample floor; the ok-only survivor read
//! reported BESIDE, never instead); R4 `report-refuses-without-
//! preregistration-holm-family` (report/compare bail without the
//! manifest; fixed row ids 1:1 with the Holm-corrected family; the
//! family denominator printed with every verdict; the reasoning-effort
//! hard cap); R5 `harness-lag-canary-invalidates-the-run` (the load
//! generator measures ITS OWN scheduling lag and fail-closes run
//! validity — corpus-new axis: instrument health as a validity gate);
//! R6 `throttle-probe-tri-state-never-silent-zero` (an explicit
//! three-state probe reading so failed probe output is never silently
//! converted into "never throttled" 0x0 — the new-SINK cousin of sec
//! B422 `probe-unknown-tri-state`, adjudicated in-rule both directions);
//! R7 `hw-equiv-tost-crossover-abab-design-recommendation` (TOST on
//! medians via a deterministic bootstrap ratio CI + the competing-
//! compute allowlist + the crossover/ABAB design recommendation written
//! into the verdict — the fleet's cross-rig league adoptable); R8
//! `hash-chained-run-ledger-refuses-unverified-artifacts` (SHA-256
//! prev-hash run ledger + per-artifact digests; a report refuses any
//! run dir without a verified ledger entry; tamper bails name the
//! line) carrying the `side-file-cross-agreement-fail-closed` FACE
//! in-notes (two independently-written honesty records must agree;
//! a missing side-file is a fail-closed refusal — never a separate
//! rule).
//!
//! NOTHING INVENTED — every quote re-read at the clone at the pin
//! `72e5739f` by this authoring lane (T0 duty), every corpus claim a
//! live grep recorded in the rule notes.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table: seven rules' full context_notes
pub fn b474_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the per-page value eviction score (the batch lead). ──
        PerfRule {
            rule_id: "prefix-eviction-value-cost-per-page".to_string(),
            name: "an eviction policy over a prefix/page-structured cache → score each candidate by recompute VALUE PER PAGE — hits.max(1) × (fixed full-sweep floor + per-token recompute + typed hand-pin bonus) ÷ residency pages — and evict the MINIMUM (least valuable per page) with the recency tie-break, looping until exactly the pages a shortage needs are freed, never by recency or frequency alone; the caller decays the hit count per epoch (an undecayed frequency axis lets old-hot entries hang forever) and the pin bonus is a typed input, never derived-state pricing".to_string(),
            category: "caching".to_string(),
            buggy_code: r##"// THE DEFECT: victims ordered by a bare frequency scalar (LFU),
// recency tie-break. The policy cannot see residency or recompute
// cost: a long prefix holding 512 KV pages and a short one holding 4
// are ranked by the same number, so one shortage drops whole warm
// prefixes whose pages were cheap per page to sacrifice while short
// high-floor prefixes die at the same rank. And the hit count is a
// lifetime counter — never decayed — so an old-hot prefix hangs
// forever.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct PrefixPin {
    key: u64,
    tokens: usize,
    hits: u64,      // lifetime, never decayed (falsifier F1)
    last_used: u64,
}

/// THE DEFECT: frequency-only victim pick, LRU tie-break.
fn evict_victim<'a>(pool: &'a [PrefixPin]) -> Option<&'a PrefixPin> {
    pool.iter().min_by(|a, b| {
        a.hits
            .cmp(&b.hits)
            .then_with(|| a.last_used.cmp(&b.last_used))
    })
}

/// Evict WHOLE prefixes until enough pages are freed — no partial
/// eviction, so one shortage can drop every warm prefix at once.
fn evict_until(pool: &[PrefixPin], need_pages: usize, page_tokens: usize) -> Vec<u64> {
    let mut freed = 0usize;
    let mut out = Vec::new();
    let mut rest: Vec<&PrefixPin> = pool.iter().collect();
    while freed < need_pages {
        let Some(idx) = (0..rest.len())
            .min_by_key(|&i| {
                (rest[i].hits, u64::MAX - rest[i].last_used)
            })
        else {
            break;
        };
        let pin = rest.remove(idx);
        freed += pin.tokens.div_ceil(page_tokens);
        out.push(pin.key);
    }
    out
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: score each candidate by recompute VALUE PER PAGE —
// hits.max(1) × (full-sweep floor + per-token recompute + typed
// hand-pin bonus) ÷ residency pages — evict the MINIMUM with the
// recency tie-break, and loop until just enough pages are freed so
// one shortage no longer drops every warm prefix at once. The two
// source falsifiers are carried in the shape: (F1) the CALLER decays
// the hit count per epoch (decayed_hits below); (F2) the bonus rides
// a typed `hand_pinned` input — the source passes `auto.is_none()`
// at its sole caller, a hand-pin stand-in, never accelerator-state
// pricing.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct PrefixPin {
    tokens: usize,
    /// per-epoch hits, oldest first — the caller's decay duty (F1).
    epoch_hits: [u64; 4],
    last_used: u64,
    hand_pinned: bool, // F2: typed stand-in input
}

const FULL_SWEEP_FLOOR_MS: f64 = 15.0;
const PREFILL_MS_PER_TOK: f64 = 0.05;
const HAND_PIN_BONUS_MS: f64 = 25.0;
const PAGE_TOKENS: usize = 16;
const HIT_DECAY: f64 = 0.5;

fn decayed_hits(p: &PrefixPin) -> f64 {
    let (mut acc, mut w) = (0.0f64, 1.0f64);
    for e in (0..p.epoch_hits.len()).rev() {
        acc += p.epoch_hits[e] as f64 * w;
        w *= HIT_DECAY;
    }
    acc
}

/// Per-page recompute value: higher = more valuable to keep.
fn value_per_page(p: &PrefixPin) -> f64 {
    let pages = p.tokens.div_ceil(PAGE_TOKENS);
    if pages == 0 {
        return 0.0;
    }
    let bonus = if p.hand_pinned { HAND_PIN_BONUS_MS } else { 0.0 };
    let recompute_ms = FULL_SWEEP_FLOOR_MS + PREFILL_MS_PER_TOK * p.tokens as f64 + bonus;
    (decayed_hits(p).max(1.0) * recompute_ms) / pages as f64
}

/// Evict the least-valuable-per-page prefix; recency breaks ties.
fn evict_victim<'a>(pool: &'a [PrefixPin]) -> Option<&'a PrefixPin> {
    pool.iter().min_by(|a, b| {
        let sa = value_per_page(a);
        let sb = value_per_page(b);
        sa.total_cmp(&sb)
            .then_with(|| a.last_used.cmp(&b.last_used))
    })
}"##
                .to_string(),
            context_notes: Some("GRADE: BENCHABLE-lead — the batch's GOAT candidate; the timed pair is LFU-decayed (the honest opponent per gate round 1) vs the per-page value score, with TWO deterministic control arms (LRU, B461 tail-first) executed + asserted in make_input; the long-T LFU-tie cell is DISCLOSED, never asserted — the tie clause is pre-registered: a full tie folds R1 to a FACE on decayed-frequency-eviction-recency-tiebreak-route-protection, grade B+ -> B, yield restated in Plan 452 the same commit. SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT — Pcific Marketplaces Ltd; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat: 'under active architectural overhaul ... until V12 is tagged' — mining re-clones AT the pin). THE SOURCE FORM (crates/qwen4-server/src/adaptive_ecu.rs:415-432, verbatim structure): doc 'Cost-aware prefix eviction score: higher score means more valuable to keep in KV cache. / Accounts for hit frequency, full-sweep floor + compute recompute time, and GDN state cost.' — `pub fn prefix_eviction_value(hit_count: u64, cached_tokens: usize, page_count: usize, floor_ms: f64, prefill_ms_per_tok: f64, has_gdn_checkpoint: bool) -> f64` with `if page_count == 0 { return 0.0; }` / `let gdn_bonus_ms = if has_gdn_checkpoint { 25.0 } else { 0.0 };` / `let recompute_ms = floor_ms + prefill_ms_per_tok * cached_tokens as f64 + gdn_bonus_ms;` / `((hit_count.max(1) as f64) * recompute_ms) / page_count as f64`. SOLE CALLER (crates/qwen4-server/src/gpu_engine.rs:4688-4725, `evict_lru_shared_prefix`), doc verbatim: 'Unpins the lowest-value shared prefix scored by `adaptive_ecu::prefix_eviction_value` / (hit frequency x recompute cost per KV page, tie-broken by LRU); `false` when nothing is / pinned. Callers loop only until they have the pages they need, so one KV shortage no longer / drops every warm prefix at once.' — constants floor_ms = 15.0, prefill_ms_per_tok = 0.05, `page_count = a.tokens.div_ceil(KV_PAGE_TOKENS)`, selection `min_by(score)` over `sa.total_cmp(&sb).then_with(|| a.last_used.cmp(&b.last_used))` (the LRU tie-break). THE THREE NEW AXES (the transcription content, none owned in the corpus): (a) per-page VALUE normalization of eviction candidates — recompute cost (incl. a typed fixed floor) divided by residency pages, not a recency/frequency/protection axis; (b) the floor-amortization term — score = hits · P · (15/T + 0.05)/16 with P = page tokens, so at T < ~300 the 15 ms full-sweep floor dominates per-page value (the crossover 15/T == 0.05 sits at T == 300) and SHORT prefixes carry higher per-page value, protected at equal hits; at T >> 300 the floor amortizes away and score ≈ hits · 0.8-0.9 — value-density DEGENERATES to hit-frequency (LFU), which decayed-frequency-eviction-recency-tiebreak-route-protection already owns (the bench discloses the long-T cell, never claims it); (c) the min-by + partial-eviction loop — callers evict exactly the pages a shortage needs, keeping the rest warm ('one KV shortage no longer drops every warm prefix at once'). THE TWO FALSIFIERS (the source's own flaws, carried in-rule per gate round 1 condition 3): (F1) hit_count is NEVER decayed anywhere in the source (touch_prefix saturating-increments a lifetime counter) — an LFU-style score lets an old-hot prefix hang forever; the CALLER owes per-epoch decay (the bench's honest-opponent arm carries the decay; the fixture pins the phase-shift cell where a hot prefix goes cold and the undecayed score keeps it ranked above the warm one). (F2) the doc's 'GDN state cost' is NOT accelerator-state pricing — the sole caller passes `has_gdn_checkpoint = a.auto.is_none()` (was this prefix hand-pinned), so the 25 ms bonus is a hand-pin stand-in; the transcription carries a typed `pinned: bool` input and the rule NEVER claims GDN-state pricing. THE PRE-REGISTERED BENCH (Plan 452 T1 gate condition 1): buggy = LFU-decayed (sum of per-epoch hits decayed by epoch age, LRU tie-break — the honest opponent implementing the decay the source lacks), fixed = value-density (the formula above over the typed pinned input); BOTH arms build their score tables ONCE outside the eviction loop with the same candidate-scan shape (the SELECTION is the axis, never table-building); deterministic control arms lru (plain last_used incumbent, position-order page take) and tail_first (the B461 mapping: each victim's TAIL pages first, heads survive — partial eviction protecting the head pages every lookup traverses) executed + asserted in make_input; make_input asserts (i) G1 parity — every arm frees the SAME total page count and serves every replay lookup; (ii) the control-axis regime fact — value-density hit count >= LRU hit count on the straddling mix (deterministic seed); (iii) the long-T LFU-tie cell PRINTED (the tie is the expected regime there). The replay carries a recompute FOLD over a key table on every miss (the B461 mechanism that turns the hit-rate split into the time axis); input = prefixes with tokens spanning the T≈300 crossover (SHORT 64-191 / MID 256-511 / LONG 2048-8192), per-epoch hit counts, last_used, pinned flags; replay traffic weighted toward short prefixes (the serving regime the model prices: the shared system prompt is re-appended on every request, long shared prefixes serve fewer, shorter-overlap requests); sizes [256, 1024, 4096]; one fixed LCG; zero-alloc steady state (RefCell scratch, the B461 harness shape). REGIME: prefix/page-structured caches (KV prefix caches, prompt caches, block pools) where eviction frees pages, recompute cost varies per entry, and partial eviction can keep the rest warm. ANTI-REGIMES: uniform-length entries (no length spread — the floor term is a constant and value-density IS frequency; the long-T tie regime); caches where residency is not page-normalizable (per-object values, no page granularity); workloads where past hits genuinely predict future traffic across every length class (frequency is then sufficient — the disclosed tie); a caller that will not decay the hit count (F1 — the frequency axis rots; decay it or drop the term). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'prefix_eviction_value|per-page value|value.density' ZERO owners; 'recompute cost' ZERO in corpus; the eviction-owner set adjudicated IN-RULE: decayed-frequency-eviction-recency-tiebreak-route-protection (kernel_opt entries_gpu_10) owns the DECAYED-FREQUENCY axis with route protection — at long T value-density IS decayed-LFU (compose cite never merge; the new axes are the per-page normalization + floor amortization + the typed pinned bonus + the partial-eviction loop); evict-running-request-tail-first-protect-prefix (entries_129 R4) owns the TAIL-FIRST page ORDER within a victim (the tail_first control arm's law — compose); two-class-eviction-unleased-before-leased (entries_133 R8) owns the retention CLASS scan (compose); admission-tracker-cap-evicts-unprotected-first-else-skips (entries_133 R7) owns offer-scoped protection exclusion (compose); the 'hit frequency' prose hits (entries_06/28/35/66/135) are recency/hit-rate prose — NONE scores eviction by recompute-cost × hits ÷ residency. UPSTREAM: PRESENT at the pin — the engine's own landed decision, decision content, never a PR lead (from-scratch engine; the P113 fix-space check mostly N/A). Fixture: b474_perf_fixtures.rs f474_r1a-r1e (the four-arm G1 parity, the control-axis regime facts, the long-T tie disclosure, the F1 phase-shift falsifier, the bench-pair fold rehearsal). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(prefix_eviction_value_bench_spec()),
        },
        // ── R3 — the censored quantile + the typed sample floor. ───────
        PerfRule {
            rule_id: "censored-quantile-failures-as-infinity-insufficient-n-typed".to_string(),
            name: "a percentile claimed over a latency/score distribution a workload can FAIL → censor failures into the scored distribution as +inf (a NaN latency is a failure too), guard every quantile with a typed insufficient-n floor that scales with extremity (p <= 0.5 needs 20 samples; p99 needs ceil(10/(1-p))), and compute the ok-only survivor read BESIDE the censored read — both reported, never folded one into the other, and never the survivor read alone as the headline".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r##"// THE DEFECT: the percentile is computed over the samples that
// happened to succeed — dropped requests silently vanish from the
// denominator, so a run that failed half its requests reports a FAST
// p99; and nothing refuses a thin sample set, so a 12-sample "p99"
// is a single order statistic wearing a tail claim.
#![allow(dead_code)]

fn percentile_ok_only(samples: &[(f64, bool)], p: f64) -> f64 {
    let mut ok: Vec<f64> = samples
        .iter()
        .filter(|&&(_v, ok)| ok)
        .map(|&(v, _)| v)
        .collect();
    ok.sort_by(|a, b| a.total_cmp(b));
    // no floor, no censoring: the failures are gone from the claim
    let idx = ((ok.len() as f64) * p).ceil().max(1.0) as usize - 1;
    ok[idx.min(ok.len() - 1)]
}

/// Even the "honest-looking" variant maps a failed request to a zero
/// latency — the failure is now a FAST sample, the p99 reads better
/// than the truth by construction.
fn percentile_zero_filled(samples: &[(f64, bool)], p: f64) -> f64 {
    let mut vals: Vec<f64> = samples
        .iter()
        .map(|&(v, ok)| if ok { v } else { 0.0 })
        .collect();
    vals.sort_by(|a, b| a.total_cmp(b));
    let idx = ((vals.len() as f64) * p).ceil().max(1.0) as usize - 1;
    vals[idx.min(vals.len() - 1)]
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: failures enter the scored distribution as +inf (censoring
// — 'failed requests = +inf'), every quantile carries a typed
// insufficient-n floor that scales with extremity ('p <= 0.5 => 20,
// else ceil(10 / (1 - p))'), and the ok-only survivor read is
// computed BESIDE the censored read and reported beside it — the two
// numbers are different claims ('what did the service deliver,
// failures priced at the worst value' vs 'what did the completions
// look like'), never one folded into the other.
#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq)]
enum QuantileResult {
    Value {
        censored: f64,
        uncensored_ok_only: Option<f64>,
        n: usize,
    },
    InsufficientN {
        n: usize,
        required: usize,
    },
}

fn min_samples_for_quantile(p: f64) -> usize {
    if p <= 0.5 {
        20
    } else {
        (10.0 / (1.0 - p)).ceil() as usize
    }
}

fn empirical_quantile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let idx = ((sorted.len() as f64) * p).ceil().max(1.0) as usize - 1;
    sorted[idx.min(sorted.len() - 1)]
}

fn censored_quantile(samples: &[(f64, bool)], p: f64) -> QuantileResult {
    let required = min_samples_for_quantile(p);
    if samples.len() < required {
        return QuantileResult::InsufficientN {
            n: samples.len(),
            required,
        };
    }
    let mut censored_vals: Vec<f64> = samples
        .iter()
        .map(|&(v, ok)| if ok && v.is_finite() { v } else { f64::INFINITY })
        .collect();
    censored_vals.sort_by(|a, b| a.total_cmp(b));
    let censored = empirical_quantile(&censored_vals, p);
    let mut ok_vals: Vec<f64> = samples
        .iter()
        .filter(|&&(v, ok)| ok && v.is_finite())
        .map(|&(v, _)| v)
        .collect();
    ok_vals.sort_by(|a, b| a.total_cmp(b));
    let uncensored_ok_only = if ok_vals.is_empty() {
        None
    } else {
        Some(empirical_quantile(&ok_vals, p))
    };
    QuantileResult::Value {
        censored,
        uncensored_ok_only,
        n: samples.len(),
    }
}"##
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — measurement-honesty decision content (the win is a truthful percentile under failures; no time axis the validator can host honestly — the dial9/Batch-136 annotation class). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat until V12 is tagged). THE LAW, verbatim at the pin (benchmarks/pcific-bench/src/metrics.rs): :264 '/// Pre-registered minimum sample size per quantile: `p <= 0.5 => 20`, else `ceil(10 / (1 - p))`.' + :294 '/// Computes censored quantile (failed requests = `+inf`) with `INSUFFICIENT_N` guard.' — `QuantileResult::{Value { censored, uncensored_ok_only, n }, InsufficientN { n, required }}`; the censoring map `if ok && v.is_finite() { v } else { f64::INFINITY }` (a NaN latency is a FAILURE, not a sample), sort by total_cmp, the empirical quantile over the censored series; and the ok-only survivor read computed BESIDE (`uncensored_ok_only: Option<f64>`, None when nothing completed) — never instead. README.md:9: 'Censored quantiles (failures = `+inf`), quantile minimum sample-size guards (`INSUFFICIENT_N` below `ceil(10 / (1 - p))`)'; docs/BENCHMARKS.md:7 files the family under 'anti-cherry-picking statistics (censored quantiles, 10,000-resample bootstrap confidence intervals, Holm-Bonferroni correction, and a hash-chained `ledger.jsonl`)'. THE ATOM: a percentile over a latency/score distribution is a SERVICE claim — dropped requests are part of the service, and a percentile that silently excludes them reads FASTER than the truth (the tamper arm's ok-only headline; the zero-filled variant is worse — the failure becomes a FAST sample); meanwhile a tail percentile from a thin denominator is a single order statistic wearing a claim, so the typed floor refuses per-quantile and SCALES with extremity (p <= 0.5 needs 20; p99 needs ceil(10/0.01) = 1000 — tail claims price their own evidence). The floor and the ceil-index empirical form compose: with n >= 1000 at p99 the ceil index cannot degenerate to the max read (the percentile-index max-read trap lives in the small-n regime the floor refuses). The two reads are DIFFERENT claims and both ship: censored = 'what did the service deliver, failures priced at the worst possible value'; survivor = 'what did the requests that completed look like'. Research 486 lane intel 3(b) is the fleet adoptable: 'a run with dropped requests currently reads as a slow p99; the honest machinery exists and is transcribed' — end-to-end/league verdict reads are the named consumers. RUST SHAPE: samples as (value, ok) pairs; a typed enum verdict (Value with both reads / InsufficientN with n + required); no silent fallback, no zero-fill, no ok-only headline. REGIME: serving benchmarks, SLO dashboards, chaos/e2e verdict reads — any percentile claimed over a workload that can drop requests. ANTI-REGIMES: distributions with no failure mode by contract (a compile-time-only benchmark — censoring is inert but the floor still applies to any claim made); collection-only telemetry where no claim is made (the floor gates CLAIMS, not collection); medians over huge denominators where censoring cannot move the read (keep the floor anyway — it is per-quantile and cheap). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'censored' ZERO owners; 'INSUFFICIENT_N' zero; the 'insufficient' hits are prose (entries_133:924 'insufficient class counts' in the two-class eviction rule, entries_21/47/48/84 'Insufficient(ly)' prose) — none owns a censored-quantile or a typed per-quantile sample floor; the percentile-INDEX machinery (the max-read trap) lives in katgpt-rs scripts outside this corpus. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. T0b PINNING TESTS: tests/stats_and_validators.rs imports censored_quantile into its statistics battery (the function quotes above ARE the read witnesses this window; the battery's specific quantile arms were not separately read this window — disclosed). Fixture: b474_perf_fixtures.rs f474_r3a-r3d (censored + survivor both reported with failures priced at +inf, the typed floor + its p99 scaling, survivor-beside-not-instead, the ok-only-as-headline tamper). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the preregistration gate + the Holm family. ───────────
        PerfRule {
            rule_id: "report-refuses-without-preregistration-holm-family".to_string(),
            name: "a benchmark REPORT or COMPARE command → bail before any rendering when the preregistration manifest is absent, verify the manifest against the run config field-for-field, render FIXED row ids aligned 1:1 with the pre-registered primary family, apply Holm-Bonferroni step-down across the primary p-values (a non-significant primary Win/Loss demotes to Tie, transparently), print the family denominator ('how many of the pre-registered rows were actually tested') with every verdict, and hard-cap the sensitive tuning knobs ('must be low or medium, never high or omitted') — exploratory rows exist beside the family, labeled exploratory, never gated by it".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r##"// THE DEFECT: the report renders whatever runs sit on disk — no
// manifest, no row pinning, no multiplicity control, no disclosure of
// how many of the claimed rows were even tested. Twenty metrics were
// measured and the report headlines the five that crossed 0.05; the
// knob that most moves the numbers is free; and nothing distinguishes
// a pre-registered claim from a post-hoc scan.
#![allow(dead_code)]

struct RawRow {
    id: &'static str,
    p_value: Option<f64>,
    better: bool,
}

fn render_report_unguarded(runs: &[&str], rows: &[RawRow]) -> String {
    let mut md = String::from("# Scoreboard\n");
    for row in rows {
        // cherry-pick surface: whichever rows crossed render as WIN
        let verdict = match row.p_value {
            Some(p) if p < 0.05 && row.better => "WIN",
            Some(_) => "—",
            None => "n/a",
        };
        md.push_str(&format!("| {} | {} |\n", row.id, verdict));
    }
    md.push_str(&format!("runs: {}\n", runs.len()));
    md
}

/// The tuning knob the report should cap is a free parameter.
fn request_effort_default_high() -> &'static str {
    "high"
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: report/compare BAIL without the manifest ('preregistration
// manifest not found at {} (pass --preregistration <path>)'), verify
// the manifest against the config ('preregistration.json template
// {} diverges from config.rs default'), render FIXED row ids 1:1 with
// the pre-registered family, apply Holm-Bonferroni step-down across
// the primary p-values (a non-significant primary Win/Loss demotes to
// Tie), and print the family denominator with every verdict:
// 'Holm-Bonferroni primary family: tested={tested}/{total}'. The
// sensitive knob is hard-capped: effort 'must be low or medium (never
// high or omitted)'. Exploratory rows render beside the family,
// labeled exploratory — the gate guards the CLAIM, never the scan.
#![allow(dead_code)]

struct Manifest {
    primary_rows: Vec<&'static str>,
    templates: Vec<(&'static str, &'static str)>, // (category, effort)
}

struct RawRow {
    id: &'static str,
    p_value: Option<f64>,
    better: bool,
}

fn verify_config_matches(cfg: &[(&'static str, &'static str)], m: &Manifest) -> Result<(), String> {
    for (cat, effort) in &m.templates {
        let got = cfg
            .iter()
            .find(|(c, _)| c == cat)
            .map(|(_, e)| *e)
            .ok_or_else(|| format!("missing category template '{cat}'"))?;
        if got != *effort {
            return Err(format!("preregistration.json template '{cat}' diverges from config default"));
        }
        if *effort != "low" && *effort != "medium" {
            return Err(format!(
                "category '{cat}' has forbidden reasoning_effort '{effort}'; \
                 must be 'low' or 'medium' (never 'high' or omitted)"
            ));
        }
    }
    Ok(())
}

fn apply_holm_bonferroni(p_values: &[f64], alpha: f64) -> Vec<bool> {
    let m = p_values.len();
    let mut indexed: Vec<(usize, f64)> = p_values.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut significant = vec![false; m];
    for (rank, &(orig_idx, p)) in indexed.iter().enumerate() {
        let thresh = alpha / ((m - rank) as f64);
        if p <= thresh {
            significant[orig_idx] = true;
        } else {
            break;
        }
    }
    significant
}

fn render_report(
    runs: &[&str],
    prereg: Option<&Manifest>,
    cfg: &[(&'static str, &'static str)],
    rows: &[RawRow],
) -> Result<String, String> {
    let m = prereg
        .ok_or_else(|| "preregistration manifest not found (pass --preregistration <path>)".to_string())?;
    verify_config_matches(cfg, m)?;
    // primary rows in FIXED id order, 1:1 with the family
    let mut primary_p: Vec<f64> = Vec::new();
    let mut primary_idx: Vec<usize> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if m.primary_rows.contains(&row.id) {
            if let Some(p) = row.p_value {
                primary_p.push(p);
                primary_idx.push(i);
            }
        }
    }
    let holm = apply_holm_bonferroni(&primary_p, 0.05);
    let mut md = String::from("# Scoreboard\n");
    for row in rows {
        let verdict = if m.primary_rows.contains(&row.id) {
            let pos = primary_idx
                .iter()
                .position(|&i| rows[i].id == row.id);
            match (row.p_value, pos.map(|p| holm[p])) {
                (Some(p), Some(true)) if row.better && p < 0.05 => "WIN (primary, Holm-adjusted)",
                (Some(_), Some(false)) => "TIE", // non-significant primary demotes
                _ => "primary",
            }
        } else {
            "exploratory" // labeled, never gated by the family
        };
        md.push_str(&format!("| {} | {} |\n", row.id, verdict));
    }
    let total = m.primary_rows.len();
    md.push_str(&format!(
        "Holm-Bonferroni primary family: tested={}/{}\n",
        primary_p.len(),
        total
    ));
    md.push_str(&format!("runs: {}\n", runs.len()));
    Ok(md)
}"##
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — measurement-honesty decision content (the win is a claim bound to its pre-registered family; no time axis the validator can host — the dial9/Batch-136 annotation class). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat until V12). THE LAW, verbatim at the pin: BOTH the Report (benchmarks/pcific-bench/src/config.rs:1183-1188) and the Compare (:1213-1218) subcommands bail BEFORE any rendering — 'preregistration manifest not found at {} (pass --preregistration <path>)' — and both then run `verify_config_matches_preregistration(&val)` (:1191/:1221), whose template half bails 'preregistration.json template \\'{key}\\' diverges from config.rs default' (config.rs:482). The headline rows are FIXED ids: report.rs:419 '/// Fixed row IDs aligned 1:1 with `preregistration.json`\\'s `primary_win_rows_holm_corrected`.' The multiplicity control: metrics.rs:524 '/// Holm-Bonferroni step-down multiplicity filter across pre-registered primary WIN rows.' — `apply_holm_bonferroni` sorts ascending, threshold alpha/(m - rank), stops at the first non-significant p (step-down), and report.rs:1577-1599 applies it 'transparently across evaluated primary rows', DEMOTING a non-significant primary Win/Loss verdict to Tie before render. The disclosure: report.rs:1685 prints 'Holm-Bonferroni primary family: tested={tested_primary}/{total_preregistered_primary}' with EVERY scoreboard (the denominator of the family actually evaluated against the family pre-registered — the in-tree test asserts the line: mock_engine_e2e.rs:959 `assert!(md.contains(\"Holm-Bonferroni primary family: tested=\"))`). The knob cap: config.rs:421-423 'category \\'{key}\\' has forbidden reasoning_effort \\'{other}\\'; must be \\'low\\' or \\'medium\\' (never \\'high\\' or omitted)' — and the omitted case refuses too (:413-417 'is missing required string field \\'reasoning_effort\\' (never omit)'). The anti-regime is in the same design: DESIGN.md:175 'all other rows are labeled `exploratory`' — the gate guards the CLAIM surface, never the scanning surface. THE ATOM: a WIN claim without a pre-registered family is selection power wearing a p-value — the report that renders whatever crossed 0.05 headlines the best of however many were measured, and the reader cannot tell a confirmed row from a surviving one; the preregistration gate binds the row set BEFORE the data, Holm prices the multiplicity, and the tested/total denominator DISCLOSES how much of the family the run could even test (a partial family is a weaker claim and says so). The vendor-authors-its-own-rows caveat (Research 486 honest caveat 6) is mitigated IN this design and carried in the transcription: the row set is fixed and visible, the denominator is printed, and the source's own exp-046 headline rows published LOSSES on exactly those rows. RUST SHAPE: the command entry checks the manifest FIRST (bail before any I/O beyond reading it), config-vs-manifest verification second, fixed-id rendering, the step-down filter over primary p-values only, the denominator line in every verdict artifact. REGIME: benchmark reports, A/B scoreboards, leaderboard claims — any artifact that turns many measured comparisons into headline wins. ANTI-REGIMES: exploratory scanning (no gate there — label the rows exploratory); single-comparison reports with no family (Holm over m=1 is plain alpha — still keep the gate + denominator: tested=1/1); dashboards that only monitor (no WIN claims, nothing to pre-register). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'holm|bonferroni|preregist' ZERO owners across all three domains (re-confirms the Research-486 coordinator grep) — the whole family is corpus-new; the nearest kin are calibration-gate-shaped: katgpt-rs calibration-gate skill (pre-registered bars for CALIBRATION surfaces, a different surface — cited in Research 486, outside the corpus) and sec consent-digest-bound-approval (the digest-bound approval shape — an approval bound to its snapshot, not a claim bound to its family; adjacent, compose cite). UPSTREAM: PRESENT at the pin, decision content, never a PR lead. T0b PINNING TESTS: tests/stats_and_validators.rs:334-336 — `apply_holm_bonferroni(&[0.001, 0.015, 0.04, 0.20], 0.05)` == `vec![true, true, false, false]` (the step-down vector, mirrored in the fixture); mock_engine_e2e.rs:959 (the denominator line) + :1202 ('WIN (primary, Holm-adjusted)' rendered). Fixture: b474_perf_fixtures.rs f474_r4a-r4e (the missing-manifest refusal, the config-mismatch refusal, the step-down ordering on the source's own vector, the denominator disclosure + the demote-to-Tie, the unguarded-render tamper + the effort cap). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the harness lag canary validity gate. ─────────────────
        PerfRule {
            rule_id: "harness-lag-canary-invalidates-the-run".to_string(),
            name: "a benchmark load generator → a 1 ms periodic-wakeup canary runs BESIDE the workload measuring the generator's OWN scheduling lag, the run summary carries a typed LagReport (canary p99 + dispatch p99 + valid + invalid_reason), and the run is INVALID — typed reason stamped, numbers marked — when max(canary p99, dispatch p99) crosses the published ceiling: the instrument's health is a run-validity gate, because a lagging generator corrupts the numbers it produces while looking like a slow service".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r##"// THE DEFECT: the generator measures the workload and never
// itself. The box's scheduler stalls (a competing build, a GC pause,
// a busy event loop) delay the generator's own wakeups AND its
// request dispatches — the produced latencies inflate — and the
// report prints the p99s unconditionally as if the harness had been
// healthy. Nothing in the artifact can answer "was the instrument
// sane when these numbers were made?"
#![allow(dead_code)]

struct RunSummaryBuggy {
    p99_ms: f64,
    requests: usize,
}

fn summarize_buggy(latencies_ms: &[f64]) -> RunSummaryBuggy {
    let mut s = latencies_ms.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let idx = ((s.len() as f64) * 0.99).ceil().max(1.0) as usize - 1;
    RunSummaryBuggy {
        p99_ms: s[idx.min(s.len() - 1)],
        requests: latencies_ms.len(),
    }
}

/// The stall is invisible: the harness cannot even SAY whether its
/// own dispatch loop kept up.
fn dispatch(_req: usize) -> f64 {
    0.0 // no self-measurement exists
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: a 1 ms periodic wakeup canary measures the generator's
// OWN scheduling lag beside the workload; the summary carries a typed
// LagReport — canary_samples, canary_lag_p99_ms, dispatch_lag_p99_ms,
// valid, invalid_reason — and the run is INVALID (typed
// 'CLIENT_SCHEDULING_LAG_EXCEEDED') when max(canary p99, dispatch
// p99) crosses the published ceiling. Both p99s are stamped into the
// artifact either way: the reader sees the numbers AND the verdict
// on the instrument that made them.
#![allow(dead_code)]

const CLIENT_LAG_MAX_P99_MS: f64 = 5.0;

struct LagReport {
    canary_samples: usize,
    canary_lag_p99_ms: f64,
    dispatch_lag_p99_ms: f64,
    valid: bool,
    invalid_reason: Option<String>,
}

fn p99_ms(ns: &[u64]) -> f64 {
    let mut ms: Vec<f64> = ns.iter().map(|&n| n as f64 / 1_000_000.0).collect();
    ms.sort_by(|a, b| a.total_cmp(b));
    if ms.is_empty() {
        0.0
    } else {
        let idx = ((ms.len() as f64) * 0.99).ceil().max(1.0) as usize - 1;
        ms[idx.min(ms.len() - 1)]
    }
}

fn stop_and_summarize(canary_ns: &[u64], dispatch_ns: &[u64]) -> LagReport {
    let canary_lag_p99_ms = p99_ms(canary_ns);
    let dispatch_lag_p99_ms = p99_ms(dispatch_ns);
    let max_lag = canary_lag_p99_ms.max(dispatch_lag_p99_ms);
    let valid = max_lag <= CLIENT_LAG_MAX_P99_MS;
    let invalid_reason = if valid {
        None
    } else {
        Some("CLIENT_SCHEDULING_LAG_EXCEEDED".to_string())
    };
    LagReport {
        canary_samples: canary_ns.len(),
        canary_lag_p99_ms,
        dispatch_lag_p99_ms,
        valid,
        invalid_reason,
    }
}

/// The workload summary carries the canary verdict beside the p99s.
struct RunSummary {
    p99_ms: f64,
    requests: usize,
    lag_report: LagReport,
}"##
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — measurement-honesty decision content (the win is a run marked invalid when its instrument lagged; no time axis the validator can host — the dial9/Batch-136 annotation class). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat until V12). THE LAW, verbatim at the pin (benchmarks/pcific-bench/src/loadgen.rs): :44 `pub const CLIENT_LAG_MAX_P99_MS: f64 = 5.0;` — the published ceiling; :128 '/// 1 ms periodic wakeup canary that detects client-side Tokio/OS scheduling stalls.' — the monitor schedules a wake every 1 ms, records `actual.saturating_duration_since(expected)`, and its p99 rides beside the dispatch-lag p99 (measured per dispatched request); the typed verdict (:189-195): `let max_lag = canary_lag_p99_ms.max(dispatch_lag_p99_ms); let valid = max_lag <= CLIENT_LAG_MAX_P99_MS;` with `invalid_reason = Some(\"CLIENT_SCHEDULING_LAG_EXCEEDED\".to_string())` on breach; the report struct (:119-126) carries `LagReport { canary_samples, canary_lag_p99_ms, dispatch_lag_p99_ms, valid, invalid_reason }` and is STAMPED into the run stats (:678 `pub lag_report: LagReport,`); the failure arm reuses the reason (:2022 `.unwrap_or_else(|| \"CLIENT_SCHEDULING_LAG_EXCEEDED\".to_string()))`. CORPUS-NEW AXIS (the transcription's claim): instrument HEALTH as a run-VALIDITY gate — the load generator itself is monitored, and a lagging generator invalidates the numbers it produced, because a stalled harness inflates every latency it records while reading as a slow SERVICE; the artifact must be able to answer 'was the instrument sane when these numbers were made'. THE FLEET COMPOSE (cited, never merged): riir-reflex's mid-run load watch samples load through the run and prints `load_mid_run_max=` but only LABELS by default — `REFLEX_LOAD_WATCH_STRICT=1` promotes a breach to exit 2, and THAT strict arm is this law's fleet instance; the permissive default is the labeling posture the reflex box chose for its shared-box reality (the rule names both postures; adopting the gate on a shared box is the calibration-gate-style call, the reflex doc says so). THE ATOM: a measurement pipeline is itself a workload on the box it measures; without a self-probe, harness-induced inflation is indistinguishable from service slowness in the artifact — the canary converts 'unknown instrument health' into a typed verdict stamped beside the numbers, and the ceiling is PUBLISHED (a constant, not a judgment call after the fact). RUST SHAPE: a stop-and-summarize over the canary's recorded wake deltas + the per-request dispatch deltas; both p99s computed by the same empirical form; validity = max of the two against the published constant; the typed reason string; the report struct carried into the run artifact. REGIME: open-loop load generators, latency harnesses, driver processes that schedule their own work on the box under test. ANTI-REGIMES: closed-form or hardware-timed measurement (no scheduling surface to probe); a generator on dedicated hardware with a real-time scheduler (the canary is cheap insurance — keep it, but the ceiling rarely fires); external orchestration that already health-checks the driver from OUTSIDE (then the canary is the second witness — keep both, they fail differently). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'lag canary|scheduling lag|CLIENT_SCHEDULING' ZERO owners (the 'lag' hits are flag-arming vocabulary — kernel_opt entries_gpu_16 'lag_armed' — and the 'canary' hits are gate canaries, a different sense); entries_79 wall-clock-ungated-shared-ci-noise-floor owns the SHARED-CI NOISE-FLOOR axis (an empty-change baseline pins the floor the wall clock cannot judge — the box-side sibling; THIS owns the INSTRUMENT-SIDE self-probe; compose cite never merge); entries_08 aa-control-prices-the-fidelity-instrument owns the FIDELITY-INSTRUMENT pricing axis (an A/A control prices what the measuring instrument can resolve — compose: the canary is the instrument's own A/A row, run-scoped); the reflex mid-run load watch (outside the corpus) is the labeling twin, its STRICT arm this law's fleet instance. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. T0b PINNING TESTS: the loadgen battery was grep-read this window (the LagMonitor/LagReport functions above ARE the read witnesses; the dedicated in-tree canary tests were not separately read — disclosed). Fixture: b474_perf_fixtures.rs f474_r5a-r5d (the healthy run valid with both p99s present, the lagged canary invalidating with the typed reason, the dispatch-side lag alone invalidating, the validity-implied-from-silence tamper). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the throttle tri-state probe reading. ─────────────────
        PerfRule {
            rule_id: "throttle-probe-tri-state-never-silent-zero".to_string(),
            name: "a probe whose output can be unsupported, empty, or failed (a telemetry counter, a capability register, a hardware sensor) → an explicit three-state reading — Parsed(values) / NotSupported / ProbeFailed(reason) — with the DEFAULT the loud not-probed state, so `[N/A]` / `[Not Supported]` / empty / failed probe output is NEVER silently converted into the zero value ('never throttled' 0x0); every consumer matches all three arms and the failed probe reports its reason, never a number".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r##"// THE DEFECT: the probe parse maps everything it cannot understand
// to "no reasons" — the zero value. '[Not Supported]', '[N/A]',
// an empty read, a failed subprocess: all become the same silent
// 'never throttled' 0x0, and the report certifies a healthy clock
// on a machine whose telemetry never answered.
#![allow(dead_code)]

#[derive(Debug, Default, Clone, PartialEq)]
struct ThrottleReasons {
    reasons: Vec<&'static str>,
}

fn parse_throttle_buggy(raw: &str) -> ThrottleReasons {
    let mut out = ThrottleReasons::default();
    for token in raw.split_whitespace() {
        // every non-reason token — including the unsupported markers —
        // silently produces the ZERO: "never throttled"
        match token {
            "active" => out.reasons.push("active"),
            "thermal" => out.reasons.push("thermal_sw"),
            _ => {}
        }
    }
    out
}

fn report_throttle(r: &ThrottleReasons) -> String {
    if r.reasons.is_empty() {
        "throttle flags: 0x0 (never throttled)".to_string()
    } else {
        format!("throttle flags: {:?}", r.reasons)
    }
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: 'Explicit three-state throttle reading so [N/A] /
// [Not Supported] / empty / failed probe output is NEVER silently
// converted into 0x0 ("never throttled").' The enum carries all three
// states; the DEFAULT is the loud not-probed state carrying its
// reason; consumers match every arm — a named NotSupported says the
// counter does not exist on this platform, a ProbeFailed says the
// probe itself died and names why, and only a Parsed reading may
// claim "never throttled".
#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq, Eq)]
enum ThrottleReading {
    Parsed(Vec<&'static str>),
    NotSupported,
    ProbeFailed(&'static str),
}

impl Default for ThrottleReading {
    fn default() -> Self {
        // the loud zero: not probed, never "never throttled"
        ThrottleReading::ProbeFailed("throttle telemetry not probed")
    }
}

fn parse_throttle(raw: &str, probe_ok: bool) -> ThrottleReading {
    if !probe_ok {
        return ThrottleReading::ProbeFailed("telemetry probe exited non-zero");
    }
    match raw.trim() {
        "[Not Supported]" => ThrottleReading::NotSupported,
        "" | "[N/A]" => ThrottleReading::ProbeFailed("empty throttle read"),
        s => {
            let reasons: Vec<&'static str> = s
                .split_whitespace()
                .filter_map(|t| match t {
                    "active" => Some("active"),
                    "thermal" => Some("thermal_sw"),
                    _ => None,
                })
                .collect();
            ThrottleReading::Parsed(reasons)
        }
    }
}

fn report_throttle(r: &ThrottleReading) -> String {
    match r {
        ThrottleReading::Parsed(reasons) if reasons.is_empty() => {
            "throttle flags: 0x0 (never throttled)".to_string() // only a PARSED empty
        }
        ThrottleReading::Parsed(reasons) => format!("throttle flags: {reasons:?}"),
        ThrottleReading::NotSupported => {
            "throttle telemetry: not supported on this platform".to_string()
        }
        ThrottleReading::ProbeFailed(why) => format!("throttle telemetry: PROBE FAILED ({why})"),
    }
}"##
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — measurement-honesty decision content (the win is a probe failure that stays a probe failure; the dial9/Batch-136 annotation class). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat until V12). THE LAW, verbatim at the pin (benchmarks/pcific-bench/src/telemetry.rs:727-741): '/// Explicit three-state throttle reading so `[N/A]` / `[Not Supported]` / empty / failed probe / /// output is NEVER silently converted into `0x0` (\"never throttled\").' — `enum ThrottleReading { Parsed(ThrottleReasons), NotSupported, ProbeFailed(String) }` with `impl Default` = `Self::ProbeFailed(\"throttle telemetry not probed\".to_string())` — the DEFAULT is the loud not-probed state carrying its reason, never the zero. MANDATORY ADJUDICATION (in-rule, both directions, per the brief): sec probe-unknown-tri-state (B422, sec corpus.rs) owns the TRI-STATE SHAPE over a SECURITY decision's probe — its Unknown collapsed into the negative arm fails a permission check closed; THIS is the same tri-state law over a MEASUREMENT claim's probe — a probe failure collapsed into the ZERO silently asserts the healthy value ('never throttled' 0x0). SAME LAW, OPPOSITE SINK: B422's failure direction is fail-closed-on-unknown for an authority decision; this rule's failure direction is fail-LOUD-on-unknown for a reported number — the collapsed zero is a FALSE HEALTH claim, not a granted permission. Compose cite both directions, never merge: a security gate adopting this rule's Parsed/NotSupported/ProbeFailed shape still answers B422's question (what does Unknown DO) and vice versa. Additional composes: capacity-exceeded-silent-fallback-not-refusal (sec corpus.rs, B330 — a silent fallback fabricating a healthy answer; the zero-collapse is its probe-shaped twin) and calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (entries_99, B412 — a zero that is not a measurement but a frozen clock, refused not celebrated; the unprobed zero is the same not-a-measurement). THE ATOM: a probe that did not answer carries NO information about the value — mapping its output to the zero value fabricates the healthiest possible reading (never throttled / never degraded / capability present); the three-state type makes the not-answered states first-class and the default the LOUD one, so an unprobed report is visibly unprobed and a parsed zero is the only road to the healthy claim. RUST SHAPE: the enum with the reason-carrying failed arm; Default = ProbeFailed with a static reason; the consumer matches all three arms and renders the state, never a bare number. REGIME: hardware/OS telemetry probes (throttle counters, capability registers, sensor reads, sysctl-style reads) whose output channels mix values with unsupported markers; any benchmark artifact that reports a counter's absence as zero. ANTI-REGIMES: probes whose absence genuinely means the zero (a counter that is architecturally constant-zero — then say THAT in the type, still never a silent parse fallback); best-effort dashboards where the reader knows the probe is best-effort (keep the state anyway — the rendering is the disclosure); write paths that must not fail on a missing counter (consume as_raw()/as_parsed() with an explicit default decision, never the parse-layer zero). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'throttle' hits are incidental — entries_106 'clock throttle' thermal prose, entries_130 ThrottledDropPolicy (drop-rate throttling, a different sense), entries_99 'throttled' prose; 'tri-state|tri state' owners: sec probe-unknown-tri-state (the adjudicated cousin, above) — rust_perf has no tri-state probe owner; 'never silently|silent zero' kin cited above. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. T0b PINNING TESTS: the telemetry parse surface was read at the pin this window (the enum + Default above ARE the read witnesses; the in-tree throttle-reading tests were not separately read — disclosed). Fixture: b474_perf_fixtures.rs f474_r6a-r6d (the parsed reading passes through, NotSupported stays named, the ProbeFailed default is the loud not-probed state, the failed-probe-reads-as-0x0 tamper). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the hardware-equivalence TOST + design recommendation. ─
        PerfRule {
            rule_id: "hw-equiv-tost-crossover-abab-design-recommendation".to_string(),
            name: "a cross-machine comparison claimed equivalent → gate it on a Two-One-Sided-Test over the MEDIANS via a deterministic bootstrap ratio CI (thousands of seeded resamples, CI at the 5/95 percentiles, equivalent iff the whole CI sits inside the caller's equivalence bounds), screen competing compute against a named disallow process list, and carry the recommended MEASUREMENT DESIGN in the verdict itself ('crossover (A on node-a / B on node-b, then swap) or same-node interleaved ABAB') — never declare equivalence from point estimates alone, and never leave the design that would have made the comparison sound unstated".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r##"// THE DEFECT: "equivalent hardware" is declared from two point
// estimates — the medians land within 3% of each other, the box is
// stamped equivalent, and the cross-rig verdict rides on it. No
// spread: two noisy samples with wildly overlapping distributions
// pass; a tight CI that straddles the bound passes; and nothing
// screens the box for competing compute while it measured.
#![allow(dead_code)]

struct BoxClaimBuggy {
    median_gb_s: f64,
}

fn boxes_equivalent_buggy(a: &BoxClaimBuggy, b: &BoxClaimBuggy) -> bool {
    // point estimate only: no dispersion, no CI, no process screen
    let mean = 0.5 * (a.median_gb_s + b.median_gb_s);
    ((a.median_gb_s - b.median_gb_s).abs() / mean) < 0.03
}

fn run_workload() -> f64 {
    0.0 // no design guidance exists for HOW the boxes should be measured
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: 'Two One-Sided Tests (TOST) on medians using 90% bootstrap
// ratio CI against [low_bound, high_bound] (equivalent to two
// alpha=0.05 one-sided tests; tails excluded per hardware-equivalence
// protocol).' Thousands of DETERMINISTIC seeded resamples; the ratio
// CI at the 5/95 percentiles; equivalent iff lo >= low_bound AND
// hi <= high_bound — the bounds live at the CALLER ([0.97, 1.03] for
// the STREAM triad). Competing compute is screened against a named
// disallow list ('stress-ng', 'ffmpeg', ...), and the verdict carries
// the recommended DESIGN: 'crossover (A on node-a / B on node-b, then
// swap) or same-node interleaved ABAB'. A failed TOST reports its CI:
// 'STREAM median TOST failed [0.97, 1.03]: 90% ratio CI = [lo, hi]'.
#![allow(dead_code)]

struct TostResult {
    median_a: f64,
    median_b: f64,
    ratio_ci_90: (f64, f64),
    equivalent: bool,
}

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

fn median_of(mut v: Vec<f64>) -> f64 {
    v.sort_by(|x, y| x.total_cmp(y));
    let idx = ((v.len() as f64) * 0.50).ceil().max(1.0) as usize - 1;
    v[idx.min(v.len() - 1)]
}

fn tost_median_equivalence(
    a: &[f64],
    b: &[f64],
    low_bound: f64,
    high_bound: f64,
    seed: u64,
) -> TostResult {
    let median_a = median_of(a.to_vec());
    let median_b = median_of(b.to_vec());
    let mut rng = seed ^ 0x7057_E001; // the domain-mixed seed
    let resamples = 4_000usize;
    let mut ratios = Vec::with_capacity(resamples);
    for _ in 0..resamples {
        let ma = median_of(
            (0..a.len())
                .map(|_| a[(lcg(&mut rng) as usize) % a.len()])
                .collect(),
        );
        let mb = median_of(
            (0..b.len())
                .map(|_| b[(lcg(&mut rng) as usize) % b.len()])
                .collect(),
        );
        ratios.push(if mb.abs() < 1e-12 { 1.0 } else { ma / mb });
    }
    ratios.sort_by(|x, y| x.total_cmp(y));
    let q = |p: f64| -> f64 {
        let idx = ((ratios.len() as f64) * p).ceil().max(1.0) as usize - 1;
        ratios[idx.min(ratios.len() - 1)]
    };
    let (lo, hi) = (q(0.05), q(0.95));
    TostResult {
        median_a,
        median_b,
        ratio_ci_90: (lo, hi),
        equivalent: lo >= low_bound && hi <= high_bound,
    }
}

const DISALLOWED_HEAVY_PROCS: [&str; 8] = [
    "stress-ng",
    "stress",
    "ffmpeg",
    "blender",
    "xmrig",
    "hashcat",
    "llama-server",
    "python3-train",
];

fn check_process_allowlist(observed: &[&str]) -> (bool, Vec<&'static str>) {
    let mut flagged = Vec::new();
    for p in observed {
        let base = p.rsplit('/').next().unwrap_or(p).to_ascii_lowercase();
        if let Some(d) = DISALLOWED_HEAVY_PROCS.iter().find(|d| *d == &base.as_str()) {
            flagged.push(*d);
        }
    }
    (flagged.is_empty(), flagged)
}

/// The verdict carries the design that makes the comparison sound.
const RECOMMENDED_DESIGN: &str =
    "crossover (A on node-a / B on node-b, then swap) or same-node interleaved ABAB";"##
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — measurement-honesty decision content (the win is an equivalence claim priced by a CI + a named design; the dial9/Batch-136 annotation class). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat until V12). THE LAW, verbatim at the pin (benchmarks/pcific-bench/src/telemetry.rs): :438-439 '/// Two One-Sided Tests (TOST) on medians using 90% bootstrap ratio CI against `[low_bound, high_bound]` / /// (equivalent to two alpha=0.05 one-sided tests; tails excluded per hardware-equivalence protocol).' — `tost_median_equivalence(a, b, low_bound, high_bound, seed)` with `DeterministicRng::from_domain(seed ^ 0x7057_E001, \"tost\", 0)` (:454), `let resamples = 4_000usize;` (:455), per-resample medians of the resampled pair, the ratio CI at the 5/95 percentiles (:476-477), `let equivalent = lo >= low_bound && hi <= high_bound;` (:478); the BOUNDS LIVE AT THE CALLER: :654 `let tost_stream = tost_median_equivalence(&samples_a, &samples_b, 0.97, 1.03, PUBLIC_SEED);` — the STREAM triad band [0.97, 1.03]; a failure is reported with its CI (:659-661 'STREAM median TOST failed [0.97, 1.03]: 90% ratio CI = [{:.4}, {:.4}]'). The compute screen: check_process_allowlist (:490-510) — 'Disallow competing GPU/CPU compute workloads that would bias hardware equivalence' over DISALLOWED_HEAVY_PROCS [stress-ng, stress, ffmpeg, blender, xmrig, hashcat, llama-server, python3-train]; a flag adds its reason to the verdict (:664-668). The DESIGN RECOMMENDATION rides in the artifact itself (:622-624): `recommended_design: \"crossover (A on node-a / B on node-b, then swap) or same-node interleaved ABAB\"` — and the verdict carries it through (:675 `recommended_design: a.recommended_design.clone()`). THE ATOM: 'equivalent' is a claim about a DISTRIBUTION, not two points — point estimates inside a band say nothing about whether the CI sits inside it (two noisy samples' medians can match while their spread exits the bounds; the tamper arm is exactly that case), so the equivalence verdict is the CI test; the bootstrap is DETERMINISTIC (a domain-mixed seed) so the verdict replays bit-identically; the compute screen names its disallow list (a pinned roster, not a heuristic); and the artifact CARRIES the design recommendation — the fix for a failed equivalence is stated where the failure is reported (crossover or same-node interleaved ABAB), not left for the reader to invent. FLEET ADOPTABLE (Research 486 lane intel 3(a)): cross-rig league cells — same-box interleaving is already adopted in the fleet (i1296); CROSS-RIG equivalence gating (TOST + allowlist + fingerprint) + the crossover/ABAB design row is the delta this rule carries. RUST SHAPE: sort + median per resample over a seeded LCG; percentile CI by the same empirical form; the typed verdict carrying medians + CI + equivalent; the allowlist as a pinned const table; the design recommendation as a constant riding the verdict struct. REGIME: cross-rig benchmarking, hardware-equivalence gates, league fairness manifests, any 'these two boxes are comparable' precondition. ANTI-REGIMES: same-box A/B (pairing/interleaving is the right tool there — the recommendation names it as the alternative design, not a substitute for it); single-box runs with no equivalence claim (nothing to gate); equivalence bands so wide the CI always fits (the gate is then decorative — pick the band from what the downstream claim needs). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'tost|two-one-sided|hw-equiv|hardware-equiv' ZERO owners; 'crossover|ABAB' hits are kernel-DISPATCH crossover prose (kernel_opt entries_gpu_06/07 — the autotune crossover point, a different sense); the measurement-scheduling kin: kernel_opt entries_gpu_39 sustained-load-drift-interleave-protocol owns the INTERLEAVE PROTOCOL for drift on one box (compose — THIS owns the cross-rig EQUIVALENCE gate + the design recommendation, that the within-box schedule); entries_96 score-is-lower-median-pair-never-mean owns the PAIRED-SCORE selection axis (lower-median-pair across prompt pairs — compose: that scores one comparison, this gates the MACHINES before any comparison); entries_108 measured-simulated-modelled-label-per-number owns the LABEL axis (every number named measured/simulated/modelled — compose; this rule's verdict labels the MACHINES). UPSTREAM: PRESENT at the pin, decision content, never a PR lead. T0b PINNING TESTS: the TOST/allowlist/design functions read at the pin this window (the quotes above ARE the read witnesses; the in-tree hardware-equivalence tests were not separately read — disclosed). Fixture: b474_perf_fixtures.rs f474_r7a-r7d (the equivalent pair passes inside the band, the non-equivalent pair fails typed with its CI, the deterministic seed replay bit-identical, the point-estimate-only tamper — medians inside the band while the CI exits it). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8 — the hash-chained run ledger. ──────────────────────────
        PerfRule {
            rule_id: "hash-chained-run-ledger-refuses-unverified-artifacts".to_string(),
            name: "a benchmark suite's run artifacts → every run dir is appended to a hash-chained ledger (each entry carries the previous entry's hash — GENESIS at the head — plus per-artifact SHA-256 digests), and the REPORT refuses any run directory without a matching verified ledger entry carrying non-empty digests; a broken prev-hash chain, a recomputed-hash mismatch, or an artifact digest mismatch bails NAMING THE LINE ('ledger chain broken at line N', 'ledger tamper detected at line N', 'artifact tamper detected for run …') — unverified artifacts never render, and two independently-written honesty side-files must agree (the fail-closed cross-agreement face) or the run is invalid".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r##"// THE DEFECT: the report loads whatever run directories sit under
// runs/ — no integrity binding anywhere. An artifact edited after the
// fact, a directory copied in from another campaign, a truncated
// method card: all render as headline numbers. Nothing can answer
// "were these the bytes the run produced?"
#![allow(dead_code)]

struct RunCard {
    run_id: String,
    valid: bool,
}

fn load_run_dir_buggy(runs_root: &str, dir_name: &str) -> RunCard {
    // any directory renders; there is no ledger to consult
    let _ = runs_root;
    RunCard {
        run_id: dir_name.to_string(),
        valid: true, // trust-on-sight
    }
}

/// Side-files are read independently and never cross-checked: the
/// card says valid, the thermal summary (unwritten) says nothing.
fn headline(card: &RunCard) -> String {
    format!("run {} valid={}", card.run_id, card.valid)
}"##
                .to_string(),
            fixed_code: r##"// THE LAW: append-only ledger, hash-chained — each entry's payload
// includes the PREVIOUS entry's hash ('GENESIS' at the head) plus
// per-artifact digests; verification walks the chain (prev_hash
// mismatch: 'ledger chain broken at line {n}: prev_hash mismatch'),
// recomputes each entry hash ('ledger tamper detected at line {n}:
// entry_hash mismatch'), and checks each recorded artifact's digest
// ('artifact tamper detected for run \\'{run}\\': {file} SHA-256
// mismatch'). The report REFUSES any run dir without a matching
// verified entry ('run directory {} has no matching entry in {};
// refusing unverified run artifacts') and refuses entries whose
// required digests are EMPTY. The FACE (same family, in-notes): two
// independently-written honesty side-files must AGREE — a card that
// says valid while the thermal summary says run_valid=false is a
// typed reason, a missing side-file is a fail-closed refusal — never
// silently reconciled.
#![allow(dead_code)]

struct LedgerEntry {
    run_id: String,
    requests_digest: u64, // the modeled per-artifact digest
    card_digest: u64,
    prev_hash: u64,
    entry_hash: u64,
}

const GENESIS: u64 = 0x6E95_705E_5151_5151; // "GENESIS" modeled

fn digest(bytes: &[u8]) -> u64 {
    // FNV-1a stand-in for the source's SHA-256: the LAW is the chain
    // + refusal mechanics, never the hash choice
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn entry_hash_of(e: &LedgerEntry) -> u64 {
    let mut buf = Vec::new();
    buf.extend_from_slice(e.run_id.as_bytes());
    buf.extend_from_slice(&e.requests_digest.to_le_bytes());
    buf.extend_from_slice(&e.card_digest.to_le_bytes());
    buf.extend_from_slice(&e.prev_hash.to_le_bytes());
    digest(&buf)
}

fn append_entry(ledger: &mut Vec<LedgerEntry>, run_id: &str, rd: u64, cd: u64) -> LedgerEntry {
    let prev = ledger.last().map(|e| e.entry_hash).unwrap_or(GENESIS);
    let e = LedgerEntry {
        run_id: run_id.to_string(),
        requests_digest: rd,
        card_digest: cd,
        prev_hash: prev,
        entry_hash: 0,
    };
    let mut e = e;
    e.entry_hash = entry_hash_of(&e);
    ledger.push(e.clone());
    e
}

fn verify_chain(ledger: &[LedgerEntry]) -> Result<(), String> {
    let mut expected_prev = GENESIS;
    for (idx, e) in ledger.iter().enumerate() {
        if e.prev_hash != expected_prev {
            return Err(format!("ledger chain broken at line {}: prev_hash mismatch", idx + 1));
        }
        if e.entry_hash != entry_hash_of(e) {
            return Err(format!("ledger tamper detected at line {}: entry_hash mismatch", idx + 1));
        }
        expected_prev = e.entry_hash;
    }
    Ok(())
}

fn load_run_dir<'a>(
    dir_name: &str,
    artifact_bytes: &[u8],
    ledger: &'a [LedgerEntry],
) -> Result<&'a LedgerEntry, String> {
    let Some(entry) = ledger.iter().rev().find(|e| e.run_id == dir_name) else {
        return Err(format!(
            "run directory {dir_name} has no matching entry in ledger.jsonl; \
             refusing unverified run artifacts"
        ));
    };
    if entry.requests_digest == 0 || entry.card_digest == 0 {
        return Err(format!(
            "ledger entry for {dir_name} is missing required requests/method_card digests"
        ));
    }
    if digest(artifact_bytes) != entry.requests_digest {
        return Err(format!(
            "artifact tamper detected for run '{dir_name}': requests.jsonl SHA-256 mismatch"
        ));
    }
    Ok(entry)
}

/// THE FACE: side-file cross-agreement, fail closed.
fn side_file_reasons(
    card_valid: bool,
    card_comparable: Option<bool>,
    thermal: Option<(bool, bool)>, // (run_valid, comparable)
) -> Vec<String> {
    let mut reasons = Vec::new();
    match thermal {
        Some((run_valid, comparable)) => {
            if card_comparable == Some(false) && comparable {
                reasons.push(
                    "thermal_summary.json disagrees with method_card.json thermal_comparable=false"
                        .to_string(),
                );
            }
            if card_valid && !run_valid {
                reasons.push(
                    "thermal_summary.json run_valid=false disagrees with method_card.json valid=true"
                        .to_string(),
                );
            }
        }
        None => reasons.push("thermal_summary.json missing (fail closed)".to_string()),
    }
    reasons
}"##
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — measurement-honesty decision content (the win is an artifact that cannot render without its provenance; the dial9/Batch-136 annotation class). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 shallow clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane; WIP-repo caveat until V12). THE LAW, verbatim at the pin (benchmarks/pcific-bench/src/metrics.rs): the append (:732-747) chains — `prev_hash` = the LAST entry's `entry_hash` read back off the ledger file, or `\"GENESIS\".to_string()` when the ledger does not exist; `LedgerPayload` carries per-artifact SHA-256 digests (requests/method_card/thermal_summary/thermal_telemetry_csv/runtime_parity_report) and the entry hash is computed over the canonical payload; verification (:850-891) walks the chain — prev mismatch: `bail!(\"ledger chain broken at line {}: prev_hash mismatch\", idx + 1)` (:867-870); recomputed-hash mismatch: `bail!(\"ledger tamper detected at line {}: entry_hash mismatch\", idx + 1)` (:887-890); per-artifact (:826-848): a recorded non-empty digest re-hashes the file on disk — `bail!(\"artifact tamper detected for run \\'{run_id}\\': {file_name} SHA-256 mismatch\")` (:845). The report-side gate (report.rs:1256-1273): a run dir whose name has no matching verified entry — `bail!(\"run directory {} has no matching entry in {}; refusing unverified run artifacts\")` (:1259-1263) — and an entry whose required digests are empty — `bail!(\"ledger entry for {} in {} is missing required requests/method_card SHA-256 digests\")` (:1268-1272). THE FACE (recorded here per the brief, never a separate rule): `side-file-cross-agreement-fail-closed` — report.rs:227-265: when method_card.json and thermal_summary.json DISAGREE the disagreement is pushed as a typed reason ('thermal_summary.json disagrees with method_card.json thermal_comparable=false' :236-238; 'thermal_summary.json run_valid=false disagrees with method_card.json valid=true' :241-243), a MISSING side-file is a fail-closed refusal ('thermal_summary.json missing (fail closed)' :248; 'runtime_parity_report.json missing (fail closed)' :260), and the cross-host parity layer fails closed on unspecified fields the same way (parity.rs ~1185: 'mem_available_mib MUST be Present on both hosts (fail closed)') — two independently-written honesty records must AGREE or the run is invalid, never silently reconciled. THE ATOM: a number without provenance is a rumor — the ledger binds each run's artifacts to a hash chain at WRITE time (prev-hash chaining makes retroactive edits detectable anywhere in the history, per-artifact digests make byte edits detectable), and the report-side gate closes the OTHER half: artifacts that never entered the chain cannot render at all ('refusing unverified run artifacts'); empty digests refuse because an entry that digested nothing proved nothing. The face adds the semantic half: even chained artifacts can contradict each OTHER, and two independently-written honesty records (the method card vs the thermal summary) must agree or the disagreement is the verdict. RUST SHAPE: append computes prev from the last entry or the GENESIS sentinel, the payload hash over canonical bytes; the verifier walks prev-hash then re-computed hash then per-artifact digests, bailing with the line number; the loader refuses unverified dirs and empty digests before reading; the side-file reader produces typed disagreement reasons, missing = fail-closed. REGIME: benchmark suites, experiment logs, campaign artifacts — any multi-run record whose numbers outlive the machine that made them; dual-box campaigns where a report aggregates runs from both boxes. ANTI-REGIMES: single-shot artifacts consumed in-process at creation (the chain adds nothing over the bytes in hand); append-only logs that only need crash-tail integrity (a torn-tail trim law owns that — a different guarantee); archives whose threat model is media rot (checksums without the chain — the chain's prev-hash half is for adversarial/retroactive edits). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'prev_hash|ledger chain|run ledger' ZERO owners ('ledger' corpus hits are WAL/xlog write-path prose — a different ledger sense); the 'unverified' hits are other axes — sec UNVERIFIED_CHECKPOINT_ENV (an untrusted-checkpoint execution cap), entries_46 unverified-rows-route-zero-experts (GPU routing), entries_06 unverified_vote (the fix-credit oracle-quiet gate — measurement-adjacent but a CREDIT gate over applied edits, not artifact provenance); compose cites: entries_70 untrusted-download-verify-then-atomic-install (verify at INTAKE — one artifact at install time; THIS verifies at REPORT time across a whole campaign's history: different axis, compose both directions) and sec consent-digest-bound-approval (B422 — an approval digest-bound to its snapshot; the ledger is the campaign-shaped sibling: many snapshots, chained, with the report as the enforcer). UPSTREAM: PRESENT at the pin, decision content, never a PR lead. T0b PINNING TESTS: the ledger/verify/report-gate functions read at the pin this window (the quotes above ARE the read witnesses); the in-tree ledger battery imports the verify fns (tests/stats_and_validators.rs) — the battery's specific tamper arms were not separately read — disclosed. Fixture: b474_perf_fixtures.rs f474_r8a-r8e (the chain verifies, the prev-hash break bails naming the line, the tamper bails naming the line, the unverified run dir + the empty-digest refusals, the side-file disagreement face + the all-agree pass). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// R1's pre-registered bench spec: the timed pair is LFU-decayed (the
/// honest opponent) vs the per-page value score; the LRU and B461
/// tail-first arms ride as deterministic control cells inside
/// `make_input`. Both timed arms build their score tables ONCE outside
/// the eviction loop with the same candidate-scan shape — the
/// SELECTION is the axis, never table-building — and the replay folds
/// a key table on every miss (the B461 mechanism that turns the
/// hit-rate split into the time axis). Zero-alloc steady state
/// (`RefCell` scratch), one fixed LCG.
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn prefix_eviction_value_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1_024, 4_096],
        harness: r#"
use std::cell::RefCell;

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

const PAGE_TOKENS: usize = 16;
const FLOOR_MS: f64 = 15.0;
const RATE_MS_PER_TOK: f64 = 0.05;
const PIN_BONUS_MS: f64 = 25.0;
const HIT_DECAY: f64 = 0.5;
const EPOCHS: usize = 4;

pub struct Input {
    tokens: Vec<u32>,
    hits: Vec<[u64; EPOCHS]>,
    last_used: Vec<u32>,
    pinned: Vec<bool>,
    /// prefix i's pages sit at off[i]..off[i+1] in the flat residency
    off: Vec<u32>,
    total_pages: usize,
    /// replay: (prefix, requested overlap in tokens)
    lookups: Vec<(u32, u32)>,
    table: Vec<u64>,
    mask: u64,
    need_pages: usize,
    resident: RefCell<Vec<bool>>,
    order: RefCell<Vec<u32>>,
    scores: RefCell<Vec<f64>>,
}

#[inline]
fn pages_of(tokens: usize) -> usize {
    tokens.div_ceil(PAGE_TOKENS)
}

/// Replay traffic weight: the SHORT shared system prompts are
/// re-appended on every request (the serving regime the model
/// prices); long shared prefixes serve fewer, shorter-overlap
/// requests. Disclosed model, fixed before any run.
fn traffic_weight(tokens: usize) -> u32 {
    if tokens <= 192 {
        6
    } else if tokens <= 512 {
        3
    } else {
        1
    }
}

pub fn make_input(n: usize) -> Input {
    let mut s: u64 = 0xB474_5EED_0000_0001;
    let mut tokens = Vec::with_capacity(n);
    let mut hits = Vec::with_capacity(n);
    let mut last_used = Vec::with_capacity(n);
    let mut pinned = Vec::with_capacity(n);
    let mut off = Vec::with_capacity(n + 1);
    off.push(0u32);
    let mut total_pages = 0usize;
    for _ in 0..n {
        // length classes straddling the T ~= 300 crossover (the floor
        // 15 ms == the rate 0.05 ms/tok at T == 300)
        let class = lcg(&mut s) % 10;
        let t = match class {
            0..=3 => 64 + (lcg(&mut s) % 128) as u32,
            4..=6 => 256 + (lcg(&mut s) % 256) as u32,
            _ => [2048u32, 4096, 8192][(lcg(&mut s) % 3) as usize],
        };
        tokens.push(t);
        // weak per-epoch hits (the frequency signal is mostly noise
        // against the value axis; the floor term decides at equal hits)
        let base = 1 + lcg(&mut s) % 3;
        let mut h = [0u64; EPOCHS];
        for e in 0..EPOCHS {
            h[e] = base + (lcg(&mut s) % 2) as u64;
        }
        hits.push(h);
        last_used.push((lcg(&mut s) % 1_000_000) as u32);
        pinned.push(lcg(&mut s) % 100 < 10);
        total_pages += pages_of(t as usize);
        off.push(total_pages as u32);
    }
    let mut lookups = Vec::with_capacity(n * 6);
    for (i, &t) in tokens.iter().enumerate() {
        for _ in 0..traffic_weight(t as usize) {
            // requested overlap: capped at 256 tokens — a request
            // traverses the shared head it reuses
            let max_len = (t as usize).min(256);
            let len = 16 + (lcg(&mut s) as usize % max_len);
            lookups.push((i as u32, len as u32));
        }
    }
    let mut table = vec![0u64; 1 << 16];
    let mut s2: u64 = 0x4740_BEEF_CAFE_F00D;
    for cell in table.iter_mut() {
        s2 = lcg(&mut s2);
        *cell = s2;
    }
    let need_pages = total_pages * 35 / 100;
    let input = Input {
        tokens,
        hits,
        last_used,
        pinned,
        off,
        total_pages,
        lookups,
        table,
        mask: (1u64 << 16) - 1,
        need_pages,
        resident: RefCell::new(vec![true; total_pages]),
        order: RefCell::new(Vec::with_capacity(n)),
        scores: RefCell::new(Vec::with_capacity(n)),
    };
    // ── the deterministic control cells: all FOUR arms run once here ──
    let (ep, es, eh, ef, el) = arm::run(&input, arm::Policy::ValueDensity);
    let (lp, ls, lh, lf, _ll) = arm::run(&input, arm::Policy::Lru);
    let (fp, fs, fh, ff, _fl) = arm::run(&input, arm::Policy::LfuDecayed);
    let (tp, ts, th, tf, _tl) = arm::run(&input, arm::Policy::TailFirst);
    // G1 parity: every arm frees the SAME total page count and serves
    // every replay lookup.
    assert_eq!(ep, input.need_pages, "value-density eviction parity");
    assert_eq!(lp, input.need_pages, "lru eviction parity");
    assert_eq!(fp, input.need_pages, "lfu-decayed eviction parity");
    assert_eq!(tp, input.need_pages, "tail-first eviction parity");
    assert_eq!(es, ls, "value/lru served parity");
    assert_eq!(es, fs, "value/lfu served parity");
    assert_eq!(es, ts, "value/tail served parity");
    // the control-axis regime fact (pre-registered, deterministic):
    // per-page value normalization keeps the short prefixes the replay
    // hammers, so its hit count never loses to the recency incumbent.
    assert!(
        eh >= lh,
        "value-density hits {eh} < lru hits {lh} (control-axis regime fact)"
    );
    println!(
        "b474 controls n={}: need={} pages/{} total | hits v/l/f/t = {}/{}/{}/{} | folds v/l/f/t = {}/{}/{}/{}",
        n, input.need_pages, input.total_pages, eh, lh, fh, th, ef, lf, ff, tf
    );
    // the long-T LFU-tie cell, DISCLOSED (never asserted — at T >> 300
    // the floor term amortizes away and value-density is expected to
    // TIE hit-frequency on the long-only lookups; the tie clause is
    // pre-registered in the rule text).
    let long_lookups = input
        .lookups
        .iter()
        .filter(|(p, _)| input.tokens[*p as usize] >= 2048)
        .count() as u64;
    println!(
        "b474 long-T tie cell n={}: long lookups {} | long hits value/lfu = {}/{} ({:.3} vs {:.3})",
        n,
        long_lookups,
        el,
        _fl,
        el as f64 / long_lookups.max(1) as f64,
        _fl as f64 / long_lookups.max(1) as f64
    );
    input
}

/// The shared replay: walk each lookup's requested overlap; all-resident
/// = hit, any-missing = recompute (a real fold over the key table — the
/// modeled proxy for serving-side recompute that makes the hit-rate
/// split a time axis). Returns (evicted_pages, served, hits, fold, long_hits).
fn replay(inp: &Input, resident: &[bool]) -> (u64, u64, u64, u64) {
    let mut served = 0u64;
    let mut hits = 0u64;
    let mut long_hits = 0u64;
    let mut fold = 0u64;
    for &(p, len) in &inp.lookups {
        let pi = p as usize;
        let need = (len as usize).div_ceil(PAGE_TOKENS);
        let start = inp.off[pi] as usize;
        let mut hit = true;
        for k in 0..need {
            if !resident[start + k] {
                hit = false;
                break;
            }
        }
        served += 1;
        if hit {
            hits += 1;
            if inp.tokens[pi] >= 2048 {
                long_hits += 1;
            }
        } else {
            // the recompute fold: rebuild the requested overlap
            for k in 0..need {
                let idx = ((start as u64 + k as u64) & inp.mask) as usize;
                fold = fold.wrapping_add(inp.table[idx]);
            }
        }
    }
    (served, hits, fold, long_hits)
}

mod arm {
    use super::*;

    #[derive(Clone, Copy, PartialEq)]
    pub enum Policy {
        Lru,
        LfuDecayed,
        ValueDensity,
        TailFirst,
    }

    pub fn run(inp: &Input, policy: Policy) -> (usize, u64, u64, u64, u64) {
        let n = inp.tokens.len();
        let mut resident = inp.resident.borrow_mut();
        for r in resident.iter_mut() {
            *r = true;
        }
        let mut order = inp.order.borrow_mut();
        order.clear();
        order.extend(0..n as u32);
        let mut scores = inp.scores.borrow_mut();
        scores.clear();
        // the score table: ONE pass over prefixes, the same loop shape
        // in every arm — the SELECTION is the axis, never table-building.
        match policy {
            Policy::Lru | Policy::TailFirst => {
                scores.extend((0..n).map(|_| 0.0));
            }
            Policy::LfuDecayed => {
                for h in &inp.hits {
                    let (mut acc, mut w) = (0.0f64, 1.0f64);
                    for e in (0..EPOCHS).rev() {
                        acc += h[e] as f64 * w;
                        w *= HIT_DECAY;
                    }
                    scores.push(acc);
                }
            }
            Policy::ValueDensity => {
                for i in 0..n {
                    let pages = pages_of(inp.tokens[i] as usize);
                    if pages == 0 {
                        scores.push(0.0);
                        continue;
                    }
                    let bonus = if inp.pinned[i] { PIN_BONUS_MS } else { 0.0 };
                    let recompute =
                        FLOOR_MS + RATE_MS_PER_TOK * inp.tokens[i] as f64 + bonus;
                    let hits_total: u64 = inp.hits[i].iter().sum();
                    scores.push((hits_total.max(1) as f64 * recompute) / pages as f64);
                }
            }
        }
        // the selection: ascending score, LRU tie-break — the SAME sort
        // call in every arm.
        order.sort_unstable_by(|&a, &b| {
            let (ia, ib) = (a as usize, b as usize);
            scores[ia]
                .total_cmp(&scores[ib])
                .then_with(|| inp.last_used[ia].cmp(&inp.last_used[ib]))
        });
        // evict EXACTLY the pages a shortage needs (G1 parity across
        // arms); whole-prefix arms take a victim's pages in position
        // order (head first — the request-blind incumbent mechanic);
        // the tail-first arm takes them tail first (heads survive).
        let mut remaining = inp.need_pages;
        let head_first = policy != Policy::TailFirst;
        for &p in order.iter() {
            if remaining == 0 {
                break;
            }
            let start = inp.off[p as usize] as usize;
            let end = inp.off[p as usize + 1] as usize;
            let take = (end - start).min(remaining);
            if head_first {
                for k in 0..take {
                    resident[start + k] = false;
                }
            } else {
                for k in 0..take {
                    resident[end - 1 - k] = false;
                }
            }
            remaining -= take;
        }
        let (served, hits, fold, long_hits) = replay(inp, &resident);
        std::hint::black_box(fold);
        (inp.need_pages - remaining, served, hits, fold, long_hits)
    }
}

pub fn run_buggy(input: &Input) {
    let (_e, served, _h, _f, _hl) = arm::run(input, arm::Policy::LfuDecayed);
    std::hint::black_box(served);
}

pub fn run_fixed(input: &Input) {
    let (_e, served, _h, _f, _hl) = arm::run(input, arm::Policy::ValueDensity);
    std::hint::black_box(served);
}
"#
                .to_string(),
    }
}
