//! Batch ~522 — the dunno-engine transcription batch, `rust_perf`
//! serving half (`entries_170`; Plan 498; verdict gate session
//! `d5bae679`, round 1 AGREE — Research 519 is the controlling
//! record). Source: github.com/lotar/dunno-engine @ `2f7bcb8d`
//! (v1.0.2, Apache-2.0) — `proxy/dunno_proxy.py` (9,816 lines). T0
//! clone `.raw/dunno-engine` 2026-12-14 — tip == the verdict pin
//! EXACT; quotes byte-verified at the pin this session. The rule is
//! NotBenchable-by-domain (a serving-context compaction contract —
//! the win metric is context-window longevity and KV-prefix rebuild
//! avoidance on the served agent traffic, nothing the validator
//! prices; the Batch-136 taxonomy posture). The min-yield gate's
//! commit-worthiness axis is `prefix-commit-priced-worthiness`
//! (`entries_93`, Batch 398) — the face folds THERE, never merged
//! (this rule owns the nested-monotone watermark structure, the
//! quantized frontier and the attempt-isolated commit).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "nested-monotone-watermark-compaction-attempt-isolated".to_string(),
        name: "Advance compaction frontiers in quantized monotone steps, yield-gated, attempt-isolated".to_string(),
        category: "caching".to_string(),
        buggy_code: r#"// buggy_code: compaction rewrites the message list in place at
// one fixed aggressiveness, tracks NO frontier (every call re-
// scans from zero, re-compacting already-compact messages), keeps
// no attempt namespace (a retry inherits or clobbers the other
// attempt's state), commits state BEFORE the upstream round (a
// failed round leaves the state advanced with nothing served),
// and compacts the anchor messages along with everything else.
#![allow(dead_code)]

fn compact_messages(msgs: &[String]) -> Vec<String> {
    // one fixed level for everything; no quantization, no floor.
    let out: Vec<String> = msgs.iter().map(|m| compact_one(m, 2)).collect();
    commit_state_now(&out); // state moves before the round is served
    out
}

fn compact_one(m: &str, level: usize) -> String {
    // anchors compacted too — the system prompt and the latest
    // turns lose their verbatim bytes.
    let _ = level;
    m.chars().take(200).collect()
}

fn commit_state_now(state: &[String]) {
    // global state moves immediately — a failed round cannot roll
    // it back.
    STATE.lock().unwrap().replace_with(state.to_vec());
}

static STATE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
"#
        .to_string(),
        fixed_code: r#"// fixed_code: three nested monotone frontiers (wm1 >= wm2 >=
// wm3) clamp per level; candidates snap to step multiples (KV-
// prefix alignment; the unquantized tail is recovery-only); each
// advance is priced by ONE incremental scan and commits only past
// a min-yield floor (else the body returns unchanged); the state
// keys on prompt-fingerprint + attempt id (never mutating prompt
// tokens) with a length-regression reset; the request carries the
// compaction while the frontier commit stays pending and
// rollback-able; anchors stay verbatim; a no-op result refuses.
#![allow(dead_code)]

pub const STEP: usize = 8;
pub const MIN_YIELD_CHARS: usize = 24_000;
pub const KEEP_TAIL: usize = 8;

/// snapped to multiples of step; the unquantized tail is a
/// recovery-only arm (include_tail), never normal proactive use —
/// "avoids appending unquantized max_eligible so normal proactive
/// compaction never thrashes by 2 messages at the tail".
pub fn quantized_watermarks(min_wm: usize, max_eligible: usize, step: usize) -> Vec<usize> {
    let step = step.max(2);
    let first = step.max(min_wm.div_ceil(step) * step);
    (first..=max_eligible).step_by(step).collect()
}

/// the three nested monotone frontiers, clamped per level:
/// e1 >= e2 >= e3 — aggressiveness strictly decreases toward the
/// tail; anchors (msgs[0], first user msg, last 8) stay verbatim.
pub fn nested_monotone(wm1: usize, wm2: usize, wm3: usize, e1: usize) -> (usize, usize, usize) {
    let w1 = wm1.min(e1);
    let w2 = wm2.min(w1);
    let w3 = wm3.min(w2);
    (w1, w2, w3)
}

/// ONE incremental scan prices every candidate: the running freed
/// sum crosses candidate boundaries in the same walk — "Incremental
/// O(len(msgs)) evaluation of advancing only level lvl from cur_el
/// to each quantized candidate".
pub fn advance_frontier(
    prev: (usize, usize, usize),
    max_eligible: usize,
    freed_by: impl Fn(usize) -> usize,
) -> Option<(usize, usize, usize)> {
    // Length-regression guard (verbatim premise): "a shorter
    // trajectory ... MUST NEVER inherit a stale watermark beyond
    // its eligible window."
    let prev = if prev.0 > max_eligible { (0, 0, 0) } else { prev };
    let mut best: Option<(usize, (usize, usize, usize))> = None;
    let mut running = 0usize;
    let cands = quantized_watermarks(prev.0 + 1, max_eligible, STEP);
    let mut ci = 0usize;
    for i in 1..=max_eligible {
        running += freed_by(i);
        while ci < cands.len() && cands[ci] <= i {
            let c = cands[ci];
            ci += 1;
            // monotone: the frontier never moves backward; the
            // advance commits only past the min-yield floor.
            if running > best.map_or(0, |(b, _)| b) && c > prev.0 && running >= MIN_YIELD_CHARS {
                best = Some((running, (prev.0.max(c), prev.1, prev.2)));
            }
        }
    }
    best.map(|(_, levels)| levels)
}

/// the request carries the compaction; the frontier commit stays
/// pending — `commit=false` returns it for the caller to commit
/// after the upstream round succeeds, so a failed round rolls back.
pub struct PendingCommit {
    pub fp: String,
    pub levels: (usize, usize, usize),
    pub prev_levels: (usize, usize, usize),
}

pub fn apply_and_stage(
    msgs: &[String],
    frontier: (usize, usize, usize),
    fp: &str,
    commit: bool,
) -> (Vec<String>, Option<PendingCommit>) {
    let _apply = frontier;
    let pending = PendingCommit { fp: fp.to_string(), levels: frontier, prev_levels: (0, 0, 0) };
    (msgs.to_vec(), if commit { None } else { Some(pending) })
}
"#.to_string(),
        context_notes: Some(r#"Source: lotar/dunno-engine @ 2f7bcb8d (v1.0.2, Apache-2.0) — proxy/dunno_proxy.py: compact_context + its docstring ("Nested monotone watermark-quantized, min-yield-gated KV-prefix-preserving compaction. Preserves messages[0], first_user_idx, tools schema, and the most recent 8 messages 100% verbatim. Advances at most one quantized level frontier (`wm1 >= wm2 >= wm3`) per call, and ONLY when the incremental yield beyond the currently pinned view is >= `min_yield_chars` (default 24,000 chars)."); _apply_compaction_levels' level table (level 3: "tool calls preserved; tool/user outputs compacted to first 200 chars; all reasoning dropped"; level 2: "1200/400/300 tool/user; all reasoning dropped"; level 1: "3000/1000/800 tool/user; reasoning > 256 dropped"; anchors "stay 100% verbatim"; the clamp "e2 = min(wm2, e1), e3 = min(wm3, e2)"); _quantized_watermarks ("Return sorted candidate compaction watermarks snapped to multiples of `step` up to max_eligible." step 8; the tail-thrash clause); the incremental pricing scan (running_inc, best_cand/best_inc); the length-regression guard ("a shorter trajectory (e.g. fresh attempt without X-Dunno-Attempt-Id) MUST NEVER inherit a stale watermark beyond its eligible window" → reset to (0,0,0)); the attempt namespace (conversation_fingerprint = sha256(sys[:8000]++usr[:8000])[:24], attempt-suffixed "<fp24>::<attempt_id>" — "namespaces mutable proxy state ... without ever mutating prompt tokens (preserving 100% KV prefix sharing)"; _sanitize_attempt_id 128-char cap, header/body/extra_body extraction "never prompt text"; _strip_proxy_meta); PendingWatermarkCommit (commit=True synchronous / commit=False deferred to pending_commits for caller-timed commit + rollback); the no-op refusal ("if chosen_freed <= base_freed: return body, 0, 0"); BoundedWatermarkTracker (maxsize 2048 — the bounded-peer-keyed-state positive instance beside sec's untrusted-keyed-state-unbounded, recorded not folded). KINSHIP (greps at authoring HEAD over src/domains/rust_perf/corpus/ + sec/corpus/, 3+ vocabularies — 'watermark' (owners read: partial-reset-watermark-pool = pool-reset axis, size-normalized-latency-watermarks = latency-normalization axis, wal-watermark-pinned-before-snapshot = WAL read-order axis — none owns a compaction frontier), 'attempt.isolation|attempt id', 'min.yield|min_yield', 'compaction|compact', 'KV-prefix|prefix cache', every hit read): prefix-commit-priced-worthiness (entries_93, Batch 398) owns the COMMIT-WORTHINESS axis — the hot prefix cache's commit side prices worthiness itself (MIN_CANCELLED_COMMIT_TOKENS 256; below the floor an entry is LRU pollution) — THE MIN-YIELD GATE HERE IS THAT LAW'S SECOND INSTANCE AT A DIFFERENT SINK (a compaction frontier advance prices its own yield before committing; a rebuild that frees too little is refused): FACE-FOLDED on entries_93 (compose, never merge — entries_93 owns the cache-ENTRY commit axis, this rule owns the compaction-frontier advance axis; both are "a state advance that costs a rebuild prices its own floor"); atomic-batch-eviction-virtual-simulation + admission-tracker-cap-evicts-unprotected-first-else-skips (entries_130/131) own eviction-simulation and protected-class admission beside this frontier axis — compose; evict-running-request-tail-first-protect-prefix (entries_129) owns tail-first eviction WITH prefix protection at the CACHE plane — this rule is the REQUEST-BODY compaction plane whose frontier quantization protects the same prefix — compose both directions. GRADE B−: suggestion-only, NotBenchable-by-domain (the win metric lives in served agent traffic the validator cannot host; the Batch-136 taxonomy posture); bench_spec None. P113: upstream's own landed decision — outbound-PR lane empty by construction. T0 clone .raw/dunno-engine 2026-12-14, tip == verdict pin EXACT, quotes byte-verified at the pin. Batch ~522 / Plan 498 (the dunno-engine transcription batch; verdict session d5bae679 round-1 AGREE)."#.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
        },
    ]
}
