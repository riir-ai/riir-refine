//! Batch 534 — the `TensorFold` 1.4.3 release delta, `rust_perf` half
//! (`entries_185`; Plan 530 / Research 530 — the oxil T2-residue style
//! single-rule landing from the 12-15 distill; the CUDA-arm survivor
//! stayed PARKED with its 4090 cell, the Metal guarded-bank row is the
//! `kernel_opt` half `entries_gpu_215` this batch). Source: ashhart/TensorFold
//! release v1.4.3 @ `d3229b7fd64c3769e53cc522c8f2124f96a31712` (Apache-2.0;
//! Zig 0.17, native CLI; T0 12-15 + re-clone `/tmp/tf534-pin` HEAD == pin
//! EXACT 12-17, quotes re-read first-hand at the pin this pass). ONE
//! suggestion-only NotBenchable-by-domain rule: `late-prefix-mark-on-follower-miss`
//! (caching, B — the late INSERTION of one future cache mark into an ACTIVE
//! producer's mark set on a follower's miss; zero corpus owners at claim
//! HEAD `f323b0ca6`). The fixture is ORIGINAL Rust (zero upstream paste —
//! the transcription law binds even though the upstream is Zig).

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "late-prefix-mark-on-follower-miss".into(),
        name: "A follower that misses a shared prompt may insert ONE future cache mark into an ACTIVE producer's mark set under the fill lock, so the producer's in-flight pass leaves reusable state at the boundary the follower actually needs.".into(),
        category: "caching".into(),
        buggy_code: r#"//! ANTI-PATTERN: a follower whose lookup finds no reusable state at its
//! needed boundary just recomputes — even though a producer is filling
//! THE SAME prefix RIGHT NOW and could leave a mark there for free.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to TensorFold v1.4.3 lane_fork.zig in the rule's context_notes.

struct Producer {
    filling: bool,
    reached: usize,
    marks: Vec<usize>, // sorted; the boundaries the pass keeps state at
}

#[derive(Clone, Copy, PartialEq)]
struct Wait {
    leader: usize,
    at: usize,
}

/// A follower's admission probe: only EXISTING marks are considered, so
/// a follower whose needed cut is not already a mark never waits — it
/// starts a second full pass over the same tokens.
fn waits_for(producers: &[Producer], follower_cut: usize) -> Option<Wait> {
    for (i, l) in producers.iter().enumerate() {
        if !l.filling {
            continue;
        }
        for &at in &l.marks {
            if at <= l.reached {
                continue; // a mark the pass already passed is not future state
            }
            if at == follower_cut {
                return Some(Wait { leader: i, at });
            }
        }
    }
    None // the miss arm: recompute the whole prefix
}"#.into(),
        fixed_code: r#"// FIXED: on the miss arm, and only when ordinary matching already
// failed, the follower reserves ONE still-ahead boundary in the best
// active producer's mark set — under the same fill lock that reads the
// marks — charging the bytes and slot the mark will cost to the
// producer's outstanding promise, marking the producer so ONE
// reservation is ever inserted per follower miss, and returning a wait
// instead of a second full pass.

#[derive(Clone, Copy)]
struct Promise {
    bytes: usize,
    slots: usize,
}

struct Producer2 {
    filling: bool,
    started: bool,
    finished: bool,
    fork_mark: bool, // one late insertion per producer, ever
    reached: usize,
    marks: Vec<usize>,
    promise: Promise,
}

struct Budget {
    free_bytes: usize,
    free_slots: usize,
}

struct ForkRules {
    planned: bool,
    discover: bool, // explicit opt-in; discovery OFF = the incumbent read-only probe
    lookahead: usize,
    min_gap: usize,
    grid: usize,
}

fn bytes_for(bound: usize) -> usize {
    bound.next_multiple_of(64)
}

/// The common cut both prompts share, floored to the plan's grid, at
/// least `least` past what the follower already has, at least one row
/// before the producer's own end, and strictly ahead of the producer.
fn common_cut(
    l_chunks: &[usize],
    r_chunks: &[usize],
    limit: usize,
    rules: &ForkRules,
) -> Option<usize> {
    if l_chunks.is_empty() && r_chunks.is_empty() {
        return Some(if rules.grid > 0 { limit - limit % rules.grid } else { 0 });
    }
    // floorStart on the LEFT prompt's chunk starts (the producer's own
    // boundaries are the only ones the mark may land on).
    let at = *l_chunks.iter().rev().find(|&&c| c <= limit)?;
    if at == 0 || !r_chunks.contains(&at) {
        return None;
    }
    let earlier = |s: &[usize], at: usize| -> Vec<usize> {
        let n = s.iter().take_while(|&&c| c < at).count();
        s[..n].to_vec()
    };
    (earlier(l_chunks, at) == earlier(r_chunks, at)).then_some(at)
}

/// Returns Some(wait) — the follower waits for the producer to reach the
/// inserted mark — or None when nothing qualifies and the caller falls
/// back to its own pass. `assert_free` stands in for the fill-lock's
/// bytes/slots admission (the fixture holds it the whole probe).
fn fork_extend(
    producers: &mut [Producer2],
    follower_idx: usize,
    follower_chunks: &[usize],
    salt: (u64, u64),
    least: usize,
    budget: Budget,
    rules: &ForkRules,
    assert_free: &mut dyn FnMut(),
) -> Option<(usize, usize)> {
    if !rules.discover || !rules.planned || !producers[follower_idx].filling {
        return None;
    }
    assert_free();
    let mut best: Option<(usize, usize)> = None; // (producer, cut)
    for (i, l) in producers.iter().enumerate() {
        if i == follower_idx || !l.started || l.finished || l.fork_mark {
            continue; // one reservation per producer: the flag is the guard
        }
        let matching = follower_chunks
            .iter()
            .zip(l.marks.iter())
            .position(|(a, b)| a != b)
            .unwrap_or(follower_chunks.len().min(l.marks.len()));
        let limit = matching
            .saturating_sub(rules.lookahead)
            .min(follower_chunks.len().saturating_sub(1));
        if limit < least {
            continue;
        }
        let Some(at) = common_cut(l.marks, follower_chunks, limit, rules) else {
            continue;
        };
        let position = l.reached.max(0);
        if at < least || at <= position || at % rules.grid != 0 {
            continue;
        }
        let cost = bytes_for(at);
        if cost > budget.free_bytes {
            continue;
        }
        match best {
            Some((_, b)) if at <= b => {}
            _ => best = Some((i, at)),
        }
    }
    let (li, at) = best?;
    let l = &mut producers[li];
    // insert one sorted mark, charge the promise, set the flag — the
    // whole mutation is the lock-held critical section's write half.
    let i = l.marks.iter().position(|&m| m > at).unwrap_or(l.marks.len());
    l.marks.insert(i, at);
    l.promise.bytes += bytes_for(at);
    l.promise.slots += 1;
    l.fork_mark = true;
    Some((li, at))
}"#.into(),
        context_notes: Some("MECHANISM (serving/dispatch — prompt-cache fork discovery, the B LEAD of Research 530): when a follower request misses — its lookup finds no reusable state at the boundary it needs — and ordinary matching has already failed, ONE future cache mark is inserted into an ACTIVE producer's mark set so the producer's in-flight prefill leaves reusable state at the follower's actual cut; the follower then WAITS (bounded) instead of running a second full pass over the same tokens. THE PRODUCER-SIDE CONTRACT (the five refusals, all in one probe): (a) ordinary matching first — discovery arms only AFTER the read-only wait probe found nothing (`best.leader == null and h.prefix.discover` is the arm; the incumbent `waits()` walk is unchanged); (b) the producer is ACTIVE and mid-fill (started, not finished, its pass has not passed the cut — `at <= l.reached` refuses; a mark behind a pass is not future state); (c) the cut is USABLE — a state boundary the store may start or end a pass on (`usable(at, starts)`: anywhere, or a chunk start for planned families — `startAt` floors to the request's own chunk starts, else the family grid; `wouldServe` requires the cut + lookahead within BOTH prompts with identical tokens and canonical spans, so a mark is reserved only where the store would actually resume both sides); (d) the FILL-LOCK room is charged — the bytes and slot the mark will cost are added to the producer's OUTSTANDING PROMISE before the pass gets there (`cache_promise.bytes += bytes(at); cache_promise.slots += 1`), so later admissions see the reservation as spent capacity; a candidate whose cost exceeds free room (`bytes(at) > room.bytes`) is skipped, and zero room refuses outright; (e) ONE reservation per producer — `fork_mark` latches the producer, so a follower stream cannot stack marks into one pass (the second follower of the same leader waits within the bound or recomputes). THE MARK INSERTION IS ORDERED: one sorted insertion into the producer's mark array (the marks are the boundaries the pass keeps state at; out-of-order marks would mis-plan the pass's keep schedule). THE WAIT IS BOUNDED AND ONCE: `a request waits once: no cycle` (`job.prefix.waited` is the one-shot latch) — a mark that costs more than recomputation is the named ANTI-REGIME, the bound is the discovery knob's own `ns <= 0` off switch. THE OPT-IN IS EXPLICIT: `discover` arms ONLY behind an env-flag gate on a text-only model without a drafter or vision (the model-gate arm: `drafter == null and vision == null and env == 1`) — never a default-on discovery. THE DETERMINISTIC EVIDENCE (the plan's admission trace, 45 → 21 evaluated rows with one eight-row mark + three followers; the upstream four-suffix fixture expects three waits and identical tokens): avoided duplicate prefix evaluations; a wait can cost more than recomputation and a CPU loop cannot establish serving latency — ALL suggestion-only, NotBenchable by the ordinary validator (the win is serving-side prefill latency + cache hit rate on the accelerator host; the fixture prices the CPU-side twin: mark insertions, wait counts, promise accounting). KINSHIPS (adjudicated both directions at claim HEAD `f323b0ca`, 3+ vocabularies: fork mark / common cut / late insertion / prefix mark / follower wait / cache promise / discover): `entries_89` reuses SNAPSHOT state (a restored snapshot consumed, not a new mark minted); `entries_135` pins an EXISTING junction (the boundary already exists in the plan); `entries_174` freezes a RESTORED prefix (the freeze side of restore, not discovery); gpu_95 captures PLANNED marks (the kernel-side capture of a plan that already named the boundary) — none INSERTS a boundary an in-flight producer did not plan; the zero-owner greps: `fork_mark|commonCut|late insert|prefix fork|mark insertion|discover` = zero rust_perf owners. REGIME: serving lanes sharing one prompt-cache store across concurrent requests with shared prefixes (multi-turn assistants fanning one system prompt into N sessions, batch re-runs of a templated prompt, agent swarms on one context). ANTI-REGIMES: single-flight lanes (no concurrent producer to fork — the probe is dead weight; keep discovery OFF); prompts with no common cut inside the lookahead (every candidate refused — the probe cost is the only spend, bounded by the ns budget); write-hot mark arrays (the sorted insertion is O(n) per reservation — the one-per-producer latch is the amortization); confidential-keep or hold stores (the upstream refuses alongside hold/confidential/keep-others — reservation writes state where the store said keep nothing). SOURCE: ashhart/TensorFold v1.4.3 @ `d3229b7fd64c3769e53cc522c8f2124f96a31712` (Apache-2.0; re-clone `/tmp/tf534-pin` HEAD == pin EXACT 12-17, quotes re-read first-hand at the pin this pass): zig/src/core/lane_fork.zig `commonCut` (:24-30 — the grid floor + the shared-earlier-chunks equality) + `candidate` (:37-52 — the matching/lookahead limit, the at <= position refusal, the usable/wouldServe gates) + `extend` (:55-77 — the room check, the one-mark loop, the sorted insertion + the promise charge + the fork_mark latch) + `eligible` (:7-11 — the plain-text no-cache-key no-image no-audio gate); zig/src/core/lane_host_prefix.zig `waits` (:45-76 — the read-only walk, the once-only `waited` latch :46, the least/min_gap floor :55, the DISCOVER ARM :71 `if (best.leader == null and h.prefix.discover) best = lane_fork.extend(...)`, the ns budget :46); zig/src/core/prompt_cache.zig `usable` (:263-266 — planned families land on chunk starts) + `wouldServe` (:285-292 — cut + lookahead inside both prompts, tokens AND spans equal); zig/src/native/gemma4.zig:148-150 (the env-gated text-only opt-in: `discover = drafter == null and o.vision == null and env(TF_GEMMA4_FORK_PREFILL) == 1`). Fixture: `fixtures/b534_perf_fixtures.rs` (f534_r1a the wait arm — the mark lands ahead of the producer's reached, the follower waits, ONE insertion; f534_r1b the refusal arms — behind-the-pass, off-grid, over-budget, fork_mark-latched, discover-off all fall through to the recompute arm; f534_r1c the promise arm — the charge lands before the pass, later admission sees spent room; f534_r1d the common-cut arm — grid floor + shared-earlier equality, mismatched earlier chunks refuse). Plan 530 / Batch 534 (nominal) / Research 530.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}

#[cfg(test)]
mod tests {
    #[test]
    fn batch534_rule_present_and_parses() {
        let corpus = crate::build_perf_seed_corpus();
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "late-prefix-mark-on-follower-miss")
            .unwrap_or_else(|| panic!("batch-534 rule missing from corpus"));
        assert_eq!(e.category, "caching");
        syn::parse_file(&e.buggy_code).expect("original pattern");
        syn::parse_file(&e.fixed_code).expect("suggestion");
        #[cfg(feature = "rust_perf_bench")]
        assert!(e.bench_spec.is_none());
    }
}
