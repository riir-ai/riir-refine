//! Entries slice — Batch 599 (2026-12-23): the vLLM PR #75697
//! reasoning-aware Mamba eviction transcription (Plan 591 / Research 597 —
//! verdict YES B− corpus, delegated-owner gate session `56fa4fba` r1 AGREE,
//! the seven conditions folded as named gates). THE `rust_perf` HALF: TWO
//! rules + ONE count-neutral face folded on R1 in this file (F1
//! `template-verbatim-reuse-not-trusted`, face NOT rule per C5 — the PR's
//! measured 16% recompute regression the evidence; see R1's notes):
//!
//! - `finish-time-eviction-reprioritization-keyed-on-predicted-resume`
//!   (caching) — THE LEAD: LRU position is assigned at cache time, but
//!   usefulness is decided at the CONSUMER's arrival; when the next
//!   request's resume point is PREDICTABLE, finish-time re-prioritization
//!   beats age ordering. The pre-aging defect is the teeth.
//! - `chain-base-continuation-protection` (caching) — the GENERAL
//!   first-divergence-point form (C3): a continuation chain's base is the
//!   OLDEST state yet the resume point of every later turn that drops the
//!   chain's content; exact chained-hash records protect it.
//!
//! Source: vLLM PR #75697 DRAFT @
//! `1c17655286c6096fbf3070a3d382099858a05d2f` (Apache-2.0; read-only clone
//! `.raw/vllm-pr75697`, HEAD == pin byte-verified; P113 posture "upstream
//! decision OPEN (draft under review)" — the mechanisms are the author's
//! PROPOSED decision, transcribed as decision content; the outbound-PR
//! lane is N/A, their own PR is in flight). All rules suggestion-only
//! NotBenchable-by-domain — the win metric is multi-turn serving TTFT /
//! computed-prompt-tokens under a chat workload; no validator host prices
//! it (the Batch-136 annotation class). Fixtures:
//! `corpus/fixtures/b591_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O. Dedup greps re-run at authoring HEAD; results
//! recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── caching: finish-time re-rank keyed on the predicted resume ──
        PerfRule {
            rule_id: "finish-time-eviction-reprioritization-keyed-on-predicted-resume"
                .to_string(),
            name: "a prefix-state cache whose LRU position is assigned at CACHE time but whose usefulness is decided at the CONSUMER's arrival re-prioritizes at the FINISH event instead of trusting age: when the next request's resume point is PREDICTABLE, a finish refreshes the predicted-resume states to the evict-last end of the free queue ('as if just freed'), demotes the states that are PROVABLY unreusable by the next request (evicted after uncached blocks, before normal-LRU-cached ones), and DEFERS the demotions for states the finishing request still holds (a finishing request's own decode state frees only when it is reaped — the demotion drains at a later step under an evicted-and-reused identity guard (a slot whose content hash no longer matches the recorded hash was evicted and reused meanwhile — skip) with a bounded 2-step wait). The defect this fixes is PRE-AGING: a prompt-cached state frees early in decode ('Prompt states are freed early in decode, so they are pre-aged by it.'), so its age runs the whole decode and plain LRU evicts it before every younger end-of-output state — yet it is the resume point for traffic that does not replay the output".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT (pre-aging): the prompt state is cached (and freed)
// at decode START; the end-of-output state frees at FINISH. Plain LRU
// orders the free queue by free time, so the prompt state's age runs
// the whole decode — under pressure it evicts BEFORE the younger
// output state, even though it is the resume point for the next
// request that drops the output (agent clients rewrite their history;
// templates claim the output repeats but clients do not replay it).
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct State {
    hash: u64,
}

/// the plain-LRU free queue: evict-oldest-free-first, no re-rank.
#[derive(Default)]
struct PlainLru {
    free: VecDeque<State>,
    capacity: usize,
    recomputed_tokens: u64,
}

impl PlainLru {
    /// the prompt state frees early in decode — its LRU clock starts here
    fn prompt_state_freed_early_in_decode(&mut self, s: State) {
        self.free.push_back(s);
        self.trim();
    }

    /// the output state frees at finish — younger than the prompt state
    fn output_state_freed_at_finish(&mut self, s: State) {
        self.free.push_back(s);
        self.trim();
    }

    fn trim(&mut self) {
        while self.free.len() > self.capacity {
            self.free.pop_front(); // the pre-aged prompt state dies first
        }
    }

    /// the follow-up resumes from the prompt state; a miss recomputes
    fn resume(&mut self, hash: u64, tokens: usize) -> bool {
        if self.free.iter().any(|s| s.hash == hash) {
            return true;
        }
        self.recomputed_tokens += tokens as u64;
        false
    }
}
"
            .to_string(),
            fixed_code: r#"// THE LAW: the finish event re-ranks what the cache-time insertion
// ordered. Three moves, keyed on ANY typed reuse prediction (never on
// how the prediction was produced): (1) REFRESH — the predicted-resume
// states move to the evict-last END of the free queue ('as if just
// freed'); (2) DEMOTE — provably-unreusable states move to the demoted
// region (evicted after uncached blocks, before normal-LRU-cached
// ones); (3) DEFER — a demotion for a state the finishing request
// still HOLDS waits: the demotion drains at a later step, skipping a
// slot whose content hash moved (evicted and reused meanwhile) and
// dropping after the 2-step bound (never a permanent deferral). Only
// NORMAL finishes re-rank: a preempted request resumes itself and an
// aborted one has no follow-up to predict.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prediction {
    /// the state is the predicted resume point: refresh to evict-last
    Refresh,
    /// provably unreusable by the next request: demote
    Demote,
    /// no prediction: no re-rank — byte-identical plain LRU
    NoPrediction,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FinishKind {
    /// normal (stopped / length-capped / repetition): prediction applies
    Normal,
    /// a preempted request resumes itself: NO prediction
    Preempted,
    /// an aborted request has no follow-up: NO prediction
    Aborted,
}

#[derive(Default)]
struct ReRanked {
    free: VecDeque<(u64, u64)>,          // (hash, content), evict-last at back
    demoted: VecDeque<(u64, u64)>,       // evicted before the free region
    held: Vec<(u64, u64)>,               // a finishing request's own state
    pending: Vec<(u64, u64, u32)>,       // (hash, content, steps_left)
    capacity: usize,
    recomputed_tokens: u64,
}

impl ReRanked {
    fn finish(&mut self, kind: FinishKind, decisions: &[(u64, Prediction)]) {
        if kind != FinishKind::Normal {
            return; // a preempted request resumes itself; an aborted one
                    // has no follow-up to predict
        }
        for &(hash, pred) in decisions {
            match pred {
                Prediction::Refresh => self.refresh(hash),
                Prediction::Demote => self.demote(hash),
                Prediction::NoPrediction => {}
            }
        }
    }

    fn refresh(&mut self, hash: u64) {
        if let Some(pos) = self.free.iter().position(|(h, _)| *h == hash) {
            let s = self.free.remove(pos).unwrap();
            self.free.push_back(s); // evict-last, as if just freed
        }
    }

    fn demote(&mut self, hash: u64) {
        if let Some(pos) = self.free.iter().position(|(h, _)| *h == hash) {
            let s = self.free.remove(pos).unwrap();
            self.demoted.push_back(s); // now if free
        } else if let Some(&(h, c)) = self.held.iter().find(|(h, _)| *h == hash) {
            self.pending.push((h, c, 2)); // else once their request has
                                          // freed them (2-step bound)
        }
    }

    /// the per-step drain: identity guard + the bound
    fn new_step_starts(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        let mut ready = Vec::new();
        for (hash, content, steps) in pending {
            let tracked = self
                .free
                .iter()
                .chain(self.demoted.iter())
                .any(|&(h, c)| h == hash && c == content);
            if !tracked {
                continue; // evicted and reused meanwhile
            }
            if self.held.iter().any(|&(h, _)| h == hash) {
                if steps > 1 {
                    self.pending.push((hash, content, steps - 1));
                }
            } else {
                ready.push((hash, content));
            }
        }
        for (hash, content) in ready {
            if let Some(pos) = self.free.iter().position(|&(h, _)| h == hash) {
                let s = self.free.remove(pos).unwrap();
                debug_assert_eq!(s.1, content);
                self.demoted.push_back(s);
            }
        }
    }
}
"#
            .to_string(),
            context_notes: Some(r#"Grade B decision content (the verdict's lead), suggestion-only NotBenchable-by-domain — the win metric is multi-turn serving TTFT / computed-prompt-tokens under a chat workload (source-reported: -33.2% computed prompt tokens / -14.3% mean TTFT on a Q&A tool loop, -20.4% / -50.8% on a Claude Code replay; provenance never bars); no validator host prices it (the Batch-136 annotation class, bench_spec None, never a demotion) — the fixture arms are the counted G1. SOURCE: vLLM PR #75697 DRAFT @ 1c17655286c6096fbf3070a3d382099858a05d2f (Apache-2.0; clone `.raw/vllm-pr75697`, HEAD == pin byte-verified THIS batch; P113 posture "upstream decision OPEN (draft under review)" — decision content, the outbound-PR lane N/A, their own PR is in flight). THE LAW, verbatim at the pin (vllm/v1/core/single_type_kv_cache_manager.py, the policy entry point cache_blocks_on_free docstring :2938-2947): 'Cache the held latest decode-crossed boundary state, then, at a finish, refresh the states the next request is predicted to resume from and deprioritize the request's other states.' + 'The prediction comes from `SamplingParams.reasoning_reuse` (whether later requests reuse this output verbatim) and, when reasoning is dropped at each new user message, from whether the output ends in a tool call. Unset or `always`: refresh the request's own prompt state. Only normal finishes apply the prediction: a preempted request resumes itself, and an aborted one has no follow-up to predict.' THE PRE-AGING DEFECT (the teeth), verbatim :2954: 'Prompt states are freed early in decode, so they are pre-aged by it.' — the prompt state's LRU age runs the whole decode, so plain LRU evicts it before every end-of-output state, yet it is the resume point for output-not-replayed traffic. THE MOVE HELPERS (vllm/v1/core/block_pool.py): refresh_blocks docstring :788-790 'Move free blocks to the evict-last end of the free queue, as if just freed.' (its cousin deprioritize_blocks :779-785 'Deprioritize free blocks belonging to this pool so they are evicted after uncached blocks but before normal LRU-cached blocks, in FIFO order.' — both factored through one shared _remove_free_blocks :793-799; see the F2 face on entries_129's eviction family) + _demote_blocks docstring :3054-3055 'Deprioritize cached blocks: now if free, else once their request has freed them (a finishing request still holds its decode state).' — the finishing request's own decode state is still held (ref_cnt > 0), so its demotion is DEFERRED into a pending list and drained at new_step_starts with the identity guard :3180-3181 'if block.block_hash != block_hash: continue  # evicted and reused meanwhile' and the 2-step bound (appended with steps=2 :3061, decremented per drain :3184-3185, dropped at the floor). THE PREDICTION KEYING (C2 — the rule owns the eviction decision keyed on ANY typed reuse prediction, never the prediction's PLUMBING): the policy reads a per-request typed field and the branches are the decision table (:2968-2997) — unset/`always` refreshes the request's own prompt state; `never` refreshes the prompt state and demotes the decode state ('The next prompt drops the output.'); the tool-loop class demotes the spent states and refreshes the chain base ('Dropped at each new user message: a tool result resumes from the decode state, the next question from the chain base (the prompt state of the loop's first request).'), the base 'Refreshed last, so it outlives the request's other states.' :2996-2997. C2 keeps this rule decision-shaped: a consumer keys on its own typed prediction enum, never on the source's field names, the probe render, or the token-id plumbing (the source's frontend infers the fields by rendering a probe conversation through the model's renderer — that inference is NOT transcribed). REGIME CONDITIONS (all carried): (1) only NORMAL finishes apply the prediction (a preempted request resumes itself; an aborted one has no follow-up) — the _FINISHED_NORMALLY gate :43-48 (FINISHED_STOPPED / FINISHED_LENGTH_CAPPED / FINISHED_REPETITION); (2) keyed on ANY typed reuse prediction — never on how the prediction was produced; (3) LARGE-BLOCK NEUTRAL — at the source's large-block geometry ('83% of loops stay within one block'...'Only 3% of outputs cross a block boundary') the prediction has nothing to re-rank: the fixed queue equals plain LRU exactly (the fixture's neutrality arm); (4) TEMPLATE-IMPLIED REUSE DOES NOT LICENSE DEMOTION — see the F1 face below. ANTI-REGIMES: caches whose consumers never arrive late relative to caching (no prediction gap — plain LRU is already right); single-request processes (no follow-up exists); states whose reuse is already priced by an admission-time policy (gpu_31's static-seed class); geometry where every state sits in one block (the neutral regime). KINSHIP (all adjudicated in-rule, compose-never-merge unless noted): (1) entries_129 `evict-running-request-tail-first-protect-prefix` + entries_133 `two-class-eviction-unleased-before-leased` — those rules decide WHICH candidates a selection-under-shortage walk sees and in what order; THIS decides where finished states SIT in the queue BEFORE any shortage (a finish-event re-rank keyed on a prediction); neither owns the other's trigger — compose both directions. (2) entries_109 `merge-returning-batch-sorted-into-aged-queue` — cite-never-merge, adjacent: that owns queue-MAINTENANCE order under batch absorption (returning batches merge into an aged queue); THIS's refresh/demote are lifecycle-EVENT re-rankings of individual states, not batch absorption. (3) gpu_31 `static-seed-priority` (the priority-magnitude axis at ADMISSION time) — adjacent-distinct: admission-time priority vs finish-time re-rank. (4) the device-L2 evict_last family (gpu_07/48/156/204) — different plane (device cache-policy hints, not host eviction queues), cited. DEDUP (re-run at authoring HEAD 2026-12-23, 3+ vocabularies, recorded): grep `evict.?last|deprioritiz|refresh_blocks|eviction.?priority` over src/domains → the entries_129/133/134 eviction families + gpu_156/204/31/143/48/08 kernel planes (all read; no finish-event re-rank owner); grep C7's `lru|recency|aging|requeue|free.?queue` → entries_109 (aged-queue batch absorption — cite-never-merge), entries_121 (rivet prefetch recency — different plane), entries_69/133 (tiered eviction families); grep `predict(ed)?.?(resum|reuse)|next.?request` → unrelated hits (idle-rank doorbell, wired-residency, discretionary-growth, mDNS); zero owner of prediction-keyed finish-time re-prioritization. FACE (Batch 599, Plan 591 / Research 597, count-neutral — `template-verbatim-reuse-not-trusted`, face NOT rule per C5, measurement-honesty): the PR's own measured negative is the evidence — the pre-fix `kept`/`always` policy demoted the prompt state once a decode state existed, and 'Even when the chat template repeats an output verbatim, clients may rewrite it (agent clients edit their history), and the next request then resumes from the prompt state. Deprioritizing that state once a decode state was cached cost up to 16% more recomputed prompt tokens on recorded Claude Code traces. `kept` now behaves as unset.' (commit 19f11d45, recorded in Research 597) — the in-tree echo is at the pin, single_type_kv_cache_manager.py :2970-2971: 'Even when the template repeats the output, clients may rewrite it, and the next request resumes from the prompt.' THE LAW: template-implied reuse never licenses demoting the fallback; only PROVABLY-ABSENT (the `never` class) or STRUCTURALLY-PREDICTABLE (the tool-loop class) reuse does; a template-implied `always` behaves as unset. The source's own remedy posture is MEASURE-DON'T-TRUST: the frontend infers the reuse fields by rendering a short probe conversation through the model's renderer and checking ACTUAL prefix/in-order repetition — the check IS the distrust; a consumer that cannot measure the repetition keeps the fallback. Fixture: corpus/fixtures/b591_perf_fixtures.rs (the buggy pre-aging arm, the fixed refresh/demote/defer arms, the drain guard + bound, the normal-finish gate, the large-block neutrality arm, the F1 tamper arm: demoting on template-implied `always` moves the resume point out of evict-last and the non-replaying follow-up recomputes). Batch 599 / Plan 591 / Research 597."#.to_string()),
            // Not benchable: multi-turn serving TTFT / computed-prompt-tokens
            // — no validator host prices it (the Batch-136 annotation class).
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the chain base is protected, not aged ────────────────
        PerfRule {
            rule_id: "chain-base-continuation-protection".to_string(),
            name: "a continuation chain's FIRST DIVERGENCE POINT (the chain base — the first state of the run of continuations) is the OLDEST state in the chain yet the resume point of every later turn that drops the chain's content, so the lineage tracks it with EXACT continuation records and protects it from aging: records are keyed by each finished request's newest cached state and carry the chained block hashes (equal hashes of the last full hash block mean an equal prefix) plus a CHEAP NON-CRYPTOGRAPHIC tail reject (the block-hash chain carries the load; the tail hash is a fast reject of the tokens past it, never presented as proof); a later request continues the chain iff its prompt starts with the recorded first `num_tokens` tokens AND the base is still cached; the base refreshes (evict-last) at every finish in the chain and is NEVER a demotion candidate ('unless that is the chain base'); ONE rule decides what the lineage keeps in normal LRU — the newest state, the one-turn rollback fallback, and the chain base — while the state two turns behind demotes and a SHARED FORK POINT (a parent already extended once) drops from the table to stay in normal LRU; a stop-token finish steps its record back one token (a stop token may render differently when the output is replayed)".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT: the chain base — the first prompt state of the run
// of continuations — is the OLDEST cached state of the whole chain,
// so plain LRU evicts it FIRST, and every later turn that drops the
// chain's content (the next question after a tool loop's final
// answer) must recompute the entire prompt from scratch. Nothing
// records WHICH state is the resume point: age decides, wrongly.
#![allow(dead_code)]

#[derive(Default)]
struct UnprotectedChain {
    /// the free queue in plain LRU order (oldest first)
    free: VecDeque<u64>,
    capacity: usize,
    recomputed_tokens: u64,
}

impl UnprotectedChain {
    fn cache_state(&mut self, hash: u64) {
        self.free.push_back(hash);
        while self.free.len() > self.capacity {
            // THE DEFECT: the base is the chain's oldest state — it dies
            // first, and with it every content-dropping turn's resume point
            self.free.pop_front();
        }
    }

    fn resume_from_base(&mut self, tokens: usize) -> bool {
        if !self.free.is_empty() {
            return true; // any state would do IF it were the right one
        }
        self.recomputed_tokens += tokens as u64;
        false
    }
}
"
            .to_string(),
            fixed_code: r#"// THE LAW: the lineage table carries the chain structure the queue
// cannot see. Each finish records (keyed by the newest cached state):
// the one-turn rollback fallback (prev, normal LRU), the chain base
// (refreshed evict-last at every finish, NEVER demoted), and the exact
// continuation record — chained block hashes (equal hashes of the last
// full hash block mean an equal prefix) + a cheap non-cryptographic
// tail reject (the chain carries the load, the fold only cheaply
// rejects). A later request continues iff its prompt starts with the
// recorded first num_tokens tokens AND the base is still cached. The
// lineage's keep set is ONE rule: newest state + one-turn fallback +
// base stay normal LRU; the state two turns behind demotes unless it
// is the base; a shared fork point (a parent extended twice) drops
// from the table to normal LRU; a stop-token finish steps its record
// back one token (the stop token may render differently on replay).
#![allow(dead_code)]

const HASH_BLOCK: usize = 4;

/// chained block hashes: h[i] folds h[i-1] with block i — equal h[k-1]
/// means an equal prefix over the hashed region
fn block_chain(tokens: &[u64]) -> Vec<u64> {
    let mut out = Vec::new();
    let mut h = 0xcbf29ce484222325u64;
    for chunk in tokens.chunks(HASH_BLOCK) {
        for &t in chunk {
            h = (h ^ t).wrapping_mul(0x100000001b3);
        }
        out.push(h);
    }
    out
}

/// THE CHEAP REJECT (not cryptographic — the block-hash chain carries
/// the load; this only cheaply rejects the tokens past the last block)
fn tail_fold(tokens: &[u64]) -> u64 {
    tokens.iter().fold(0u64, |acc, &t| acc.wrapping_add(t))
}

#[derive(Clone, Debug)]
struct LineageEntry {
    prev: Option<u64>,           // one-turn rollback fallback (normal LRU)
    base: Option<u64>,           // chain base: refreshed, never demoted
    num_tokens: Option<usize>,   // the recorded prefix length
    num_hashed_blocks: usize,
    last_block_hash: Option<u64>,
    tail_hash: u64,
    extended: bool, // extended twice => shared fork point => drop
}

#[derive(Default)]
struct ReRankedPool {
    free: VecDeque<u64>,
    demoted: VecDeque<u64>,
    held: Vec<u64>,
}

impl ReRankedPool {
    fn resident(&self, hash: u64) -> bool {
        self.free.contains(&hash) || self.demoted.contains(&hash) || self.held.contains(&hash)
    }

    /// demote: now if free, else once the holding request has freed it
    fn demote(&mut self, hash: u64) {
        if let Some(pos) = self.free.iter().position(|&h| h == hash) {
            let s = self.free.remove(pos).unwrap();
            self.demoted.push_back(s);
        } else if self.held.contains(&hash) {
            // defer behind a 2-step drain bound (the lead rule's machine)
        }
    }
}

#[derive(Default)]
struct Lineage {
    entries: HashMap<u64, LineageEntry>, // keyed by the newest cached state
    pool: ReRankedPool,                  // free/demoted/held regions
    block_capacity: usize,
}

impl Lineage {
    /// the continuation check: chained hashes + the cheap reject + the
    /// base-still-cached requirement
    fn inherited_base(&self, hit: Option<u64>, prompt: &[u64]) -> Option<u64> {
        let entry = self.entries.get(&hit?)?;
        let num_tokens = entry.num_tokens?;
        if prompt.len() < num_tokens {
            return None;
        }
        let chain = block_chain(prompt);
        if entry.num_hashed_blocks > 0 {
            if chain.len() < entry.num_hashed_blocks
                || chain[entry.num_hashed_blocks - 1] != entry.last_block_hash?
            {
                return None;
            }
        }
        let start = entry.num_hashed_blocks * HASH_BLOCK;
        // cheap reject — collisions are possible by design; the chain
        // above carries the load
        if tail_fold(&prompt[start..num_tokens]) != entry.tail_hash {
            return None;
        }
        let base = entry.base?;
        if !self.pool.resident(base) {
            return None; // the base-still-cached requirement
        }
        Some(base)
    }

    fn finish(
        &mut self,
        hit: Option<u64>,
        tip: u64,
        num_tokens: usize,
        prompt: &[u64],
        base: Option<u64>,
        stopped: bool,
    ) {
        let key = hit.unwrap_or(tip);
        let parent_extended = self.entries.get(&key).map_or(false, |e| e.extended);
        if parent_extended {
            // Shared fork point: stop tracking so it stays in normal LRU.
            self.entries.remove(&key);
        } else if let Some(parent) = self.entries.get_mut(&key) {
            parent.extended = true;
            let stale = parent.prev.take();
            if let Some(stale) = stale {
                // two turns behind: demote — UNLESS it is the base
                if self.entries.remove(&stale).is_some() && Some(stale) != base {
                    self.pool.demote(stale);
                }
            }
        }
        // the record: a stopped finish steps back one token (the stop
        // token may render differently when the output is replayed)
        let mut num_tokens = num_tokens;
        if stopped {
            num_tokens -= 1;
        }
        let chain = block_chain(prompt);
        let k = chain.len().min(num_tokens / HASH_BLOCK);
        let start = k * HASH_BLOCK;
        self.entries.insert(
            tip,
            LineageEntry {
                prev: hit,
                base,
                num_tokens: Some(num_tokens),
                num_hashed_blocks: k,
                last_block_hash: if k > 0 { Some(chain[k - 1]) } else { None },
                tail_hash: tail_fold(&prompt[start..num_tokens]),
                extended: false,
            },
        );
        // overflow prune: bounded by the pool's block capacity — entries
        // whose state is no longer cached drop
        if self.entries.len() > self.block_capacity {
            let pool = &self.pool;
            self.entries.retain(|h, _| pool.resident(*h));
        }
    }
}
"#
            .to_string(),
            context_notes: Some(r#"Grade B− decision content, suggestion-only NotBenchable-by-domain (the same serving-TTFT / computed-prompt-tokens metric class as the lead — no validator host prices it, bench_spec None; the fixture arms are the counted G1). SOURCE: vLLM PR #75697 DRAFT @ 1c17655286c6096fbf3070a3d382099858a05d2f (Apache-2.0; clone `.raw/vllm-pr75697`, HEAD == pin byte-verified THIS batch; P113 posture "upstream decision OPEN (draft under review)" — decision content, no outbound-PR lane). THE GENERAL FORM (C3): the tool loop is ONE INSTANCE — the law is first-divergence-point protection for any continuation chain whose later turns may drop the chain's content; the chat vocabulary never appears in the rule's decision content. THE LINEAGE, verbatim at the pin (vllm/v1/core/single_type_kv_cache_manager.py): the table comment :2244-2247 'Lineage of finished requests, keyed by each one's newest cached state (see `_LineageEntry`). Shared junctions and fork points are popped to stay in normal LRU.'; _LineageEntry :67-97 — the base comment :75-77 'First prompt state of the request's run of continuations (chain base). A next request that drops the chain's model content resumes there, so it is kept in normal LRU and refreshed at every finish in the chain.'; the continuation record :81-85 'Continuation record (`num_tokens` is None if not recorded): a later request continues this one if its prompt starts with the first `num_tokens` tokens of this request. Block hashes are chained, so equal hashes of the last full hash block mean an equal prefix; `tail_hash` is the Python hash of the tokens past it.' (Caveat 6 carried: the Python-hash tail is a CHEAP NON-CRYPTOGRAPHIC reject inside an exact-prefix protocol — the block-hash chain carries the load, never the fold; the fixture's collision arm pins this); the prev comment :72-74 'State the request resumed from: its one-turn rollback fallback, kept in normal LRU.'; the extended comment :88-89 'Extended once already (now a one-turn fallback). A second extension makes it a shared fork point, which is dropped to stay in normal LRU.' THE CHECK (_inherited_base :3065-3090): the prompt-length floor, the chained-hash equality at the last recorded full block, the tail reject, and the base-still-cached requirement — all four guards; its docstring 'The chain base of the lineage entry of the state the request resumed from, if the request continues that entry's request and the base is still cached.' THE KEEP RULE (_update_lineage docstring :3102-3106): 'Record a finished request's newest state in its lineage, with its chain base if it has one, and deprioritize the state two turns behind it (evicted after uncached blocks, before normal LRU-cached ones), unless that is the chain base.' — the stale!=base guard :3133-3139 pops the two-turns-behind state from the table and demotes it ONLY when it is not the base; the fork point :3126-3128 'Shared fork point: stop tracking so it stays in normal LRU.' THE STOP-TOKEN EDGE :3147-3151: 'A stop token may be rendered differently when the output is replayed (e.g. an end-of-message token instead of end-of-turn).' then `if request.status == RequestStatus.FINISHED_STOPPED: num_tokens -= 1` — the record steps back one token so the re-rendered replay still continues. THE OVERFLOW PRUNE :3160-3165: `if len(lineage) > pool.num_gpu_blocks:` — the table is bounded by the pool's block capacity, pruned to entries whose state is still cached. SCOPING (the prediction-keyed half): the base-refresh TRIGGER fires when a reuse prediction names a later content-dropping turn (the tool loop is one instance — the lead rule's typed prediction); the lineage/record/base-guard STRUCTURE is prediction-independent. REGIME: any serving cache over continuation chains whose later turns may drop content (multi-turn chat with per-turn context dropping, agent tool loops, session state chains where the session's first state is every restart's resume point). ANTI-REGIMES: chains whose every turn replays the full content (no divergence point — plain LRU suffices); single-turn traffic (no chain); caches whose continuation is provable by exact key equality alone (no chained-hash machinery needed — hash the resume key directly). KINSHIP (all adjudicated in-rule): (1) kernel_opt gpu_101 `prompt-cache-branch-point-never-superseded` — adjacent-distinct BOTH directions: that rule classifies RETROSPECTIVELY from resume history (a state reused again as a fork anchor is never superseded; a never-resumed base is invisible to it); THIS protects the PROSPECTIVE predicted base keyed on exact continuation records. (2) gpu_101 `kept-state-born-supersede-attribution` — adjacent-distinct: born accounting (whose turn outranks) vs predicted-base protection. (3) entries_129's anchor-pin FACE (the same-turn born-matched pin) — adjacent-distinct, compose-never-merge: same-turn born-matched pin, turn-scoped, no exact records, no chain. (4) entries_89's B376 pair (`hybrid-state-prefix-snapshot-reuse` + `snapshot-state-kv-prefix-consistency-drop-invalid`) — compose: B376 owns the restore edges (reuse-ADMISSION + restore-VALIDITY); THIS owns the keep-side base protection; the conversation-state lifecycle's eviction half. (5) entries_gpu_110 `glm-selected-prefix-move-before-evict` + entries_20's B219 min-gap pair — adjacent-distinct (a placement ladder / a spacing policy), cited. DEDUP (re-run at authoring HEAD 2026-12-23, the C7 vocabularies recorded): grep `fork.?point|divergence.?point|branch.?point|common.?prefix` over src/domains → gpu_101's two rows (the retrospective cousins, adjudicated above), `alternation-prefix-collapse-at-build` (regex common-prefix — unrelated), entries_135's sparse-group junction pin (offload boundary — different axis); grep `chain.?base|lineage|continuation.?record` → zero owners; grep `tail.?hash|block.?hash.?chain` → gpu plane prose only — no owner of prediction-keyed or record-protected base protection. Fixture: corpus/fixtures/b591_perf_fixtures.rs (the base refreshed + never demoted across finishes; the two-turns-behind demote-unless-base guard both ways; the shared fork point dropping to normal LRU; the continuation arms — the chain decides, the tail is a cheap reject with a deliberate collision, the base-still-cached refusal; the stop-token step-back edge; the unprotected-base tamper; the untracked-states neutrality; the overflow prune). Batch 599 / Plan 591 / Research 597."#.to_string()),
            // Not benchable: the same multi-turn serving metric class —
            // no validator host prices it.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
