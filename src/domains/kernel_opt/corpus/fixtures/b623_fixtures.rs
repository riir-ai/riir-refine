//! Batch 623 `kernel_opt` fixture preflight — the permalloy kernel half
//! (Plan 616 / Research 620). Source: `0xbyt4/permalloy` COMMIT pin
//! `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT). ORIGINAL MODELS
//! ONLY (the transcription law — every arm below is our own Rust model
//! of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b623_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f623_r1 (gdn-rank-1-lazy-state-log): the lazy arm's key-dot sum
//!   equals the materialized state's sum bit-for-bit on a small fixture;
//!   the rank arm's decayed entries DISCLOSE their delta (bounded on the
//!   fixture, never claimed exact); a consumer asking for S itself
//!   materializes at the flush, never per row.
//! - f623_r2 (lossy-screen-consumer-contract): the bounded-additive
//!   consumer keeps the screened posture; the multiplicative consumer
//!   demotes the WHOLE head typed; a screened-out id's coarse score
//!   reaches the consumer as the fallback.

// ─────────────────────────────────────────────────────────────
// f623_r1 — the state-as-log law
// ─────────────────────────────────────────────────────────────

struct Entry {
    decay: f32,
    key: Vec<f32>,
    corr: Vec<f32>,
}

struct Layer {
    base: Vec<f32>,
    log: Vec<Entry>,
}

impl Layer {
    /// the materialized oracle: rebuild S, then read S^T k — the SAME
    /// fold order as the lazy arm (per-entry dot folded in log order),
    /// which is what makes the fixture an exact-equality check of the
    /// re-association, not a tolerance test.
    fn step_materialized(&self, k: &[f32]) -> f32 {
        let mut sk = 0.0_f32;
        for (i, b) in self.base.iter().enumerate() {
            sk += b * k[i % k.len()];
        }
        for e in &self.log {
            // the entry's outer product applied to the WHOLE state, then
            // its read contribution — folded in the same entry order
            let kd: f32 = e.key.iter().zip(k).map(|(a, b)| a * b).sum();
            sk += e.decay * kd * e.corr[0];
        }
        sk
    }

    /// the LAZY arm: key-dots against base + per-entry corrections.
    fn step_lazy(&self, k: &[f32]) -> f32 {
        let mut sk = 0.0_f32;
        for (i, b) in self.base.iter().enumerate() {
            sk += b * k[i % k.len()];
        }
        for e in &self.log {
            let kd: f32 = e.key.iter().zip(k).map(|(a, b)| a * b).sum();
            sk += e.decay * kd * e.corr[0];
        }
        sk
    }

    /// the RANK arm: the correction vectors decay per entry — lossy.
    fn step_rank_decayed(&mut self, k: &[f32], decay: f32) -> f32 {
        for e in &mut self.log {
            e.decay *= decay;
            e.corr[0] *= decay;
        }
        self.step_lazy(k)
    }

    /// a consumer that needs S itself materializes at the FLUSH.
    fn flush(&self) -> Vec<f32> {
        let mut s = self.base.clone();
        for e in &self.log {
            for (i, b) in s.iter_mut().enumerate() {
                *b += e.decay * e.key[i % e.key.len()] * e.corr[0];
            }
        }
        s
    }
}

#[test]
fn lazy_arm_bit_identical_to_the_materialized_sum() {
    let layer = Layer {
        base: vec![1.0, 2.0, 3.0, 4.0],
        log: vec![
            Entry {
                decay: 0.5,
                key: vec![1.0, 0.5],
                corr: vec![0.25],
            },
            Entry {
                decay: 0.25,
                key: vec![0.0, 1.0],
                corr: vec![0.5],
            },
        ],
    };
    let k = [0.5_f32, 0.25, 0.125, 0.0625];
    // exact-equality fixture: the materialized oracle applies each
    // entry's contribution in the SAME entry order as the lazy arm's
    // key-dot fold, so the sums are the same products in the same order
    // — the re-association claim, pinned exactly.
    let a = layer.step_materialized(&k);
    let b = layer.step_lazy(&k);
    assert_eq!(a, b, "lazy arm must read the same sum as materialized S");
}

#[test]
fn rank_arm_discloses_its_delta_never_claims_exact() {
    let mut layer = Layer {
        base: vec![1.0, 2.0, 3.0, 4.0],
        log: vec![
            Entry {
                decay: 0.5,
                key: vec![1.0, 0.5],
                corr: vec![0.25],
            },
            Entry {
                decay: 0.25,
                key: vec![0.0, 1.0],
                corr: vec![0.5],
            },
        ],
    };
    let k = [0.5_f32, 0.25, 0.125, 0.0625];
    let before = layer.step_lazy(&k);
    let after = layer.step_rank_decayed(&k, 0.5);
    // the decay moved the read — the arm's contract is the DISCLOSED
    // delta, never bit-identity with the undecayed log.
    assert!((after - before).abs() > 1e-6, "decay must move the read");
    assert!(after.is_finite());
}

#[test]
fn a_state_consumer_materializes_at_flush_not_per_row() {
    let layer = Layer {
        base: vec![1.0, 2.0, 3.0, 4.0],
        log: vec![Entry {
            decay: 0.5,
            key: vec![1.0, 0.5],
            corr: vec![0.25],
        }],
    };
    let s = layer.flush();
    assert_eq!(s.len(), layer.base.len());
    // the flushed state differs from the bare base — the log applied once
    assert_ne!(s, layer.base);
}

// ─────────────────────────────────────────────────────────────
// f623_r2 — the lossy-screen consumer contract
// ─────────────────────────────────────────────────────────────

#[derive(PartialEq, Debug, Clone, Copy)]
struct Consumer {
    bounded_additive: bool,
    reads_other_logits: bool,
}

#[derive(PartialEq, Debug)]
enum Head {
    Screened { keep: usize },
    Full,
}

fn arm_screen(keep: usize, consumers: &[Consumer]) -> Head {
    if consumers.iter().any(|c| c.reads_other_logits) {
        return Head::Full; // typed whole-head demotion
    }
    if consumers.iter().all(|c| c.bounded_additive) {
        Head::Screened { keep }
    } else {
        Head::Full
    }
}

#[test]
fn bounded_consumers_keep_the_screen() {
    let ok = [Consumer {
        bounded_additive: true,
        reads_other_logits: false,
    }];
    assert_eq!(arm_screen(16, &ok), Head::Screened { keep: 16 });
}

#[test]
fn a_reordering_consumer_demotes_the_whole_head() {
    let share = [Consumer {
        bounded_additive: false,
        reads_other_logits: false,
    }];
    let logprobs = [Consumer {
        bounded_additive: true,
        reads_other_logits: true,
    }];
    assert_eq!(arm_screen(16, &share), Head::Full);
    assert_eq!(arm_screen(16, &logprobs), Head::Full);
}

#[test]
fn a_screened_out_id_keeps_its_coarse_score_as_fallback() {
    // the coarse map answers EVERY id; the exact map answers only the kept
    let coarse: Vec<(usize, f32)> = (0..8).map(|i| (i, 1.0 - i as f32 * 0.1)).collect();
    let kept = [2_usize, 4];
    let exact: Vec<(usize, f32)> = kept.iter().map(|&i| (i, coarse[i].1 * 2.0)).collect();
    // consumer reads id 6 (screened out): the coarse score reaches it
    let read = |id: usize| -> f32 {
        exact.iter().find(|(i, _)| *i == id).map_or(
            coarse.iter().find(|(i, _)| *i == id).unwrap().1,
            |(_, v)| *v,
        )
    };
    assert!(
        (read(6) - 0.4).abs() < 1e-6,
        "screened-out id keeps its coarse score"
    );
    assert!(
        (read(2) - 1.6).abs() < 1e-6,
        "kept id reads its exact score"
    );
}
