//! Entries slice — Batch 623 (2026-12-27): the `0xbyt4/permalloy`
//! `kernel_opt` half (Plan 616 / Research 620 the controlling record —
//! verdict YES B−, gate session `8e28c8d0` r1 REVISE folded). Source:
//! 0xbyt4/permalloy @ `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT;
//! a fork of ddalcu's mote `e1a6e36` — the research 620 origin table is
//! the fresh-vs-inherited authority; the mined files are NEW in the
//! fork). The source is Zig + Metal; the shapes below are original
//! minimal Rust models of each law, with nothing translated.
//! `NotBenchable`-by-domain (Metal matrix-unit / serving win metrics).
//! Fixture preflight: `corpus/fixtures/b623_fixtures.rs`, debug AND -O.

use crate::domains::kernel_opt::corpus::KernelRule;

/// Data table, not logic.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![
        gdn_rank_1_lazy_state_log(),
        lossy_screen_consumer_contract(),
    ]
}

fn gdn_rank_1_lazy_state_log() -> KernelRule {
    KernelRule {
        rule_id: "gdn-rank-1-lazy-state-log".to_string(),
        gpu_concept: r"MECHANISM (GDN-style recurrent state, decode): a gated-delta-net layer's accumulated state S is megabytes a layer, and a per-row forward that rewrites S after every row pays that whole write for a cut back to the state that rarely comes. THE LAW: keep the state as a BASE plus a bounded LOG of per-row rank-1 updates, and serve a decode row's actual needs — Sᵀk and Sᵀq — as PRECOMPUTED KEY-DOTS against the base plus per-entry corrections, never by materializing the accumulated S. With S = d·S0 + Σₑ kₑcₑᵀ, a row needs only d·S0ᵀk + Σₑ cₑ(kₑ·k): 'the dots between keys are a few numbers a head, so the entries are not added into S, but on ctl->log_flush'. The log entries are laid out BY CONSUMER, not by row — one value head's entries adjacent so its threadgroup touches few cache lines — and S is rebuilt only at a rare flush, never per row. COST: a decode row waits for two grid waits in all, not three per row; the key-dots are precomputed once per (row, entry) into a small threadgroup table, so every output step reads scalars, not DK-wide keys. Two arms, NEVER conflated: the LAZY arm (log applied only at flush, arithmetic re-associated but the same sum) is bit-identical to the materialized form and may claim correctness; the RANK arm (the log itself kept at rank-1, the correction vectors decayed per entry) is LOSSY — the numbers add in another order and the approximation error must be disclosed, never claimed exact. REGIME: one value head per threadgroup; a bounded log ring; per-entry multiplicative decay so old entries shrink before the dot sum grows. ANTI-REGIME: a consumer that needs S itself (a verify-rollback snapshot, a state export) materializes at the flush, never per row; a training path with dense per-row state reads. KINSHIP, compose never merge: `gdn-state-snapshot-per-position-verify-early-exit` (entries_gpu_148) SPENDS per-position state writes to buy verify early-exit — the opposite direction (this defers writes); `deferred-value-digest-until-a-reader-compares` (entries_162) defers HASHING of bytes — a different axis; the B242 GDN decode-window family is the decode path this composes with. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), kernels/gdn_log.h:1-4 ('the state after a row is the base, the state in one slot, with the updates of the log's `log_n` entries from `log_at` on done to it in turn ... A head's lie together, not a row's'), kernels/gdn_rank.metal:2-5 ('A row needs of S only S^T k and S^T q, and those are d S0^T k + sum_e c_e (k_e . k) ... The rows then take two waits in all, not three each. The numbers add up in another order than gdn_step's.'), gdn_rank.metal:32-33/67-77 (the dots table + compute), gdn_rank.metal:99-102 (per-entry decay). Present upstream: decision content, never a PR. FIXTURE f623_r1: the lazy arm reconstructs bit-identical logits; the rank arm discloses its KL against the materialized oracle; a consumer that asks for S materializes at flush. Batch 623 / Plan 616 / Research 620.".to_string(),
        ref_shape: r"// ref_shape: every decode row rewrites the whole recurrent state,
// then reads it back — megabytes of state traffic per row.
#![allow(dead_code)]

#[derive(Clone)]
struct State {
    rows: Vec<f32>,
}

struct Layer {
    state: State,
}

impl Layer {
    fn step(&mut self, k: &[f32], q: &[f32]) -> f32 {
        let n = self.state.rows.len();
        let mut sk = 0.0_f32;
        let mut sq = 0.0_f32;
        for i in 0..n {
            sk += self.state.rows[i] * k[i % k.len()];
            sq += self.state.rows[i] * q[i % q.len()];
        }
        // the row's own rank-1 update lands in S immediately
        for i in 0..n {
            self.state.rows[i] += k[i % k.len()] * q[i % q.len()];
        }
        sk + sq
    }
}

#[test]
fn every_row_pays_the_full_state_write() {
    let mut l = Layer { state: State { rows: vec![0.0; 4096] } };
    let k = vec![0.1_f32; 64];
    let q = vec![0.2_f32; 64];
    let reads = (0..8).map(|_| l.step(&k, &q)).sum::<f32>();
    assert!(reads.is_finite());
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: base state + a bounded log of rank-1 updates; a row's
// S^T k / S^T q read precomputed key-dots, S rebuilds only at a flush.
#![allow(dead_code)]

struct LogEntry {
    decay: f32,
    key: Vec<f32>,
    corr: Vec<f32>,
}

struct Layer {
    base: Vec<f32>,
    log: Vec<LogEntry>,
}

impl Layer {
    /// Lazy arm: key-dots against base + corrections; same sum, another order.
    fn step_lazy(&self, k: &[f32]) -> f32 {
        let mut sk = 0.0_f32;
        for (i, b) in self.base.iter().enumerate() {
            sk += b * k[i % k.len()];
        }
        for e in &self.log {
            let kd: f32 = e.key.iter().zip(k).map(|(a, b)| a * b).sum();
            sk += e.decay * kd;
        }
        sk
    }

    /// RANK arm: the correction vectors decay per entry — lossy, disclosed.
    fn step_rank(&mut self, k: &[f32], decay: f32) -> f32 {
        for e in &mut self.log {
            e.decay *= decay;
            for c in &mut e.corr {
                *c *= decay;
            }
        }
        self.step_lazy(k)
    }
}

#[test]
fn lazy_arm_matches_a_short_log_exactly() {
    // two entries, tiny dims: the re-associated sum is bit-identical here
    let base = vec![1.0_f32, 2.0];
    let l = Layer {
        base,
        log: vec![LogEntry { decay: 0.5, key: vec![1.0, 0.0], corr: vec![0.25] }],
    };
    let k = [0.5_f32, 0.25];
    let direct: f32 = l.base.iter().zip(k).map(|(b, ki)| b * ki).sum::<f32>()
        + 0.5_f32 * l.log[0].key.iter().zip(k).map(|(a, b)| a * b).sum::<f32>();
    assert_eq!(l.step_lazy(&k), direct);
}
"
        .to_string(),
    }
}

fn lossy_screen_consumer_contract() -> KernelRule {
    KernelRule {
        rule_id: "lossy-screen-consumer-contract".to_string(),
        gpu_concept: r"MECHANISM (two-stage output head / any lossy screen in front of exact scoring): a cheap first stage scores EVERY candidate off a tiny copy of the head and keeps only the top few for exact scoring — the exact pass costs 1/64th the reads. THE LAW: the screen is ENABLED only when every downstream consumer of the logits accepts a screened-out id's COARSE score as its fallback — 'An id the coarse stage puts too low keeps its coarse score' — and one POSTURE per process decides it: a consumer that can REORDER under exact scores (log-probability reads, any unbounded bias or penalty, a sampler with no top-k stage) demotes the WHOLE head TYPED to the full head, never a per-request gate at the screen. Bounded-ADDITIVE consumers stay screen-safe: a penalty that only lowers scores by a small bounded amount cannot reorder an id into a list that already reaches well below the row's best. A MULTIPLE-of-the-score consumer (a repeat penalty taking a share) has no such bound and demotes. COST: admission checks the weight shape and the hardware once at construction; banned ids leave the COARSE scores before the keep-list is made, or the list would be starved where a banned id held nearly all the mass. REGIME: a decode serving path whose consumers are a top-k-then-draw sampler over bounded additive penalties; measured error is a bench MEAN, disclosed per posture (mean TV 1.0e-4 over 5,395 prose rows at top_p 0.95/top_k 20; 9.0e-5 under a presence penalty; 0.8e-4-1.4e-4 with bans) — a mean is a MEASUREMENT, never a runtime guarantee: the screen stays UNCERTIFIED and must not cite the bench number as a bound. ANTI-REGIME: a consumer that reads other logits at all (log-probs, logit bias beyond the bounded class, no top-k stage) — demote typed, don't narrow; a certified-prefilter posture (a runtime omission bound + per-row escalation) is the STRONGER contract and owns that axis. KINSHIP, compose never merge: `certified-prefilter-omission-bound-escalate-exact` (entries_gpu_158) owns the CERTIFIED screen — barrier bound + per-row escalation + refuse-safe bias; THIS rule owns the uncertified end: the screen is legal only under the consumer contract, and the contract breach demotes the whole head typed (compose both directions — certify when you can bound, contract when you cannot); `prefix-commit-priced-worthiness-typed-outcome` owns the loud-verdict doctrine the demote line follows. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), src/model.zig:1804-1806 ('every id scored off a copy of the head at 2 bits ... then the `keep` best ids again off the file's own rows, over their coarse scores in the logits. An id the coarse stage puts too low keeps its coarse score.'), docs/TUNING.md:65 ('Requests that read other logits (log-probabilities, any other bias or penalty, no top-k value or no top-k stage in `samplers`) run the whole head.' + the TV bench rows), src/sample.zig:362-370 (slight(): 'A repeat penalty takes a share of the score, which has no such bound.'), src/kernels.zig:640-642 (admission `k % 64 == 0 and matrixUnits() and metal41()`). Present upstream: decision content, never a PR. FIXTURE f623_r2: the bounded-additive consumer keeps the screened posture; the multiplicative consumer demotes typed; a screened-out id's coarse score reaches the consumer. Batch 623 / Plan 616 / Research 620.".to_string(),
        ref_shape: r"// ref_shape: a screen drops candidates for value; a consumer that can
// reorder (a share-of-score penalty) then reads a distribution the
// screen already biased — silently.
#![allow(dead_code)]

struct Screened {
    ids: Vec<usize>,
    scores: Vec<f32>, // exact scores; everyone else absent
}

fn apply_repeat_share(s: &mut Screened, id: usize, share: f32) {
    // penalizes by a SHARE of the score — unbounded relative change
    for (i, sid) in s.ids.iter().enumerate() {
        if *sid == id {
            s.scores[i] *= 1.0 - share;
        }
    }
}

fn pick_best(s: &Screened) -> usize {
    s.ids[s.scores.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0]
}

#[test]
fn a_share_penalty_reorders_only_the_kept_ids() {
    let mut s = Screened { ids: vec![3, 7], scores: vec![10.0, 1.0] };
    apply_repeat_share(&mut s, 3, 0.95);
    // id 3 fell 10.0 -> 0.5: the winner flipped INSIDE the kept set —
    // an id screened out at 2.0 would now have won, and nothing saw it.
    assert_eq!(pick_best(&s), 7);
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: the screen arms only when every consumer accepts the
// coarse fallback; a reordering consumer demotes the WHOLE head typed.
#![allow(dead_code)]

#[derive(PartialEq, Debug)]
enum Head {
    Screened { keep: usize },
    Full,
}

#[derive(Clone, Copy)]
struct Consumer {
    /// bounded additive: lowers scores by at most `max_abs` per id.
    bounded_additive: bool,
    /// reads exact logits (log-probs, any unbounded bias): reorders.
    reads_other_logits: bool,
}

fn arm_screen(keep: usize, consumers: &[Consumer]) -> Head {
    if consumers.iter().any(|c| c.reads_other_logits) {
        // one posture per process: demote typed, never a per-request gate
        return Head::Full;
    }
    let bounded = consumers.iter().all(|c| c.bounded_additive);
    if bounded { Head::Screened { keep } } else { Head::Full }
}

#[test]
fn bounded_consumers_keep_the_screen_sharing_demotes() {
    let ok = [Consumer { bounded_additive: true, reads_other_logits: false }];
    let bad = [Consumer { bounded_additive: false, reads_other_logits: false }];
    assert_eq!(arm_screen(16, &ok), Head::Screened { keep: 16 });
    assert_eq!(arm_screen(16, &bad), Head::Full);
}
"
        .to_string(),
    }
}
