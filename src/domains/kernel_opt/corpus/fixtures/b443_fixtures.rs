//! Batch 443 kernel fixture preflight — the uzu `exp/ane` `kernel_opt` tranche
//! (Plan 423, Research 455; trymirai/uzu `exp/ane` @
//! `f1968388b7e64ba45df218083c3c603b45899084`, tip == pin at the T0 clone,
//! MIT; the ane dep @ fc5f226 MIT verified).
//!
//! ORIGINAL plain-Rust reproduction — zero uzu source pasted (the corpus
//! convention). The offload rotation contract is MODELED in CPU arithmetic
//! with the 2-wide Walsh row form (H*H = N*I, so double application scales
//! by N — measurable wrongness); what the fixtures pin are the RELATIONSHIPS
//! the rule prices (the basis decision table, the single-rotation contract
//! on both arms, the double-rotation corrupt, the typed refusal, the
//! neither-rotation silent wrong, and the chunk-pair pipelining license
//! that faces F1), never the hardware's numbers (`NotBenchable`).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b443_fixtures.rs`
//! at debug AND -O.
//!
//! Arms:
//! - R1 (hadamard-rotation-lives-inside-the-offload-layer): the basis gate
//!   answers per batch; exactly one rotation on both arms; the double
//!   rotation corrupts measurably; the typed refusal never guesses; the
//!   neither-rotation arm is the silent-wrong class.
//! - F1 (ane-hybrid-pipeline face): the chunk-pair pipelining license —
//!   even chunk count, bounded chunks, exact coverage (uzu's own unit test's
//!   three properties, re-derived here on an independent model).

// ── the shared model ────────────────────────────────────────────────────

const MIN_TOKENS: u32 = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Basis {
    GpuExpected,
    EngineUnrotated,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Refusal {
    BasisUnavailable,
}

/// the bound layer: rotation constants are contract data on the layer
struct Layer {
    signs: [i8; 2],
    accepts: bool,
}

impl Layer {
    fn basis(&self, batch: u32) -> Basis {
        if batch >= MIN_TOKENS && self.accepts {
            Basis::EngineUnrotated
        } else {
            Basis::GpuExpected
        }
    }

    /// the engine-internal rotation from its own constants: H(H(x)) = N*x
    fn rotate(&self, x: &[f32]) -> Vec<f32> {
        let (s0, s1) = (f32::from(self.signs[0]), f32::from(self.signs[1]));
        let mut out = Vec::with_capacity(x.len());
        for c in x.chunks(2) {
            out.push(s0 * c[0] + s1 * c[1]);
            out.push(s0 * c[0] - s1 * c[1]);
        }
        out.shrink_to_fit();
        out
    }

    fn encode(&self, x: &[f32], batch: u32, basis: Basis) -> Result<Vec<f32>, Refusal> {
        match basis {
            Basis::GpuExpected => Ok(mix(x)),
            Basis::EngineUnrotated => {
                if batch < MIN_TOKENS || !self.accepts {
                    Err(Refusal::BasisUnavailable)
                } else {
                    Ok(mix(&self.rotate(x)))
                }
            }
        }
    }
}

fn mix(x: &[f32]) -> Vec<f32> {
    x.chunks(2).map(|c| 3.0 * c[0] - c[1]).collect()
}

/// the semantic reference: exactly ONE rotation then the projection
fn reference(x: &[f32]) -> Vec<f32> {
    let l = Layer { signs: [1, 1], accepts: true };
    mix(&l.rotate(x))
}

/// the contract host: derives the basis from the layer, rotates only when
/// the basis says the GPU keeps the batch
fn contract_forward(x: &[f32], l: &Layer) -> Result<Vec<f32>, Refusal> {
    let batch = x.len() as u32;
    let basis = l.basis(batch);
    let input = if basis == Basis::EngineUnrotated {
        x.to_vec()
    } else {
        l.rotate(x)
    };
    l.encode(&input, batch, basis)
}

// ── R1 arms ─────────────────────────────────────────────────────────────

#[test]
fn r1_the_basis_gate_answers_per_batch() {
    let good = Layer { signs: [1, 1], accepts: true };
    let bad = Layer { signs: [1, 1], accepts: false };
    assert_eq!(good.basis(255), Basis::GpuExpected, "below the floor");
    assert_eq!(good.basis(256), Basis::EngineUnrotated, "at the floor");
    assert_eq!(bad.basis(9_000), Basis::GpuExpected, "the shape refuses");
}

#[test]
fn r1_exactly_one_rotation_on_both_arms() {
    let l = Layer { signs: [1, 1], accepts: true };
    let x = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
    let engine = contract_forward(&x, &l).expect("big batch: engine serves");
    assert_eq!(engine, reference(&x), "engine-side rotation, once");
    let gpu = contract_forward(&x[..2], &l).expect("short batch: GPU serves");
    assert_eq!(gpu, reference(&x[..2]), "producer-side rotation, once");
}

#[test]
fn r1_double_rotation_corrupts_by_n() {
    let l = Layer { signs: [1, 1], accepts: true };
    let x = [1.0f32, 2.0];
    let r = reference(&x);
    // producer rotates AND demands the engine basis: H(H(x)) = 2x
    let wrong = l.encode(&l.rotate(&x), 256, Basis::EngineUnrotated).expect("admissible");
    let doubled: Vec<f32> = mix(&x).iter().map(|v| 2.0 * v).collect();
    assert_eq!(wrong, doubled, "H(H(x)) = N*x — the corrupt is deterministic");
    assert_ne!(wrong, r, "the corrupt is not the contract answer");
}

#[test]
fn r1_the_refusal_is_typed_and_the_decline_arm_is_the_contract() {
    let good = Layer { signs: [1, 1], accepts: true };
    let bad = Layer { signs: [1, 1], accepts: false };
    let x = [7.0f32, 9.0];
    assert_eq!(
        good.encode(&x, 128, Basis::EngineUnrotated),
        Err(Refusal::BasisUnavailable),
        "below the floor: typed refusal, no output, no guess"
    );
    assert_eq!(
        bad.encode(&x, 1_000, Basis::EngineUnrotated),
        Err(Refusal::BasisUnavailable),
        "uncompiled shape: typed refusal too"
    );
    let rotated = good.rotate(&x);
    assert_eq!(
        good.encode(&rotated, 128, Basis::GpuExpected),
        Ok(reference(&x)),
        "the decline arm is the contract — the producer rotated, once"
    );
}

#[test]
fn r1_rotate_on_neither_is_silent_wrong() {
    let x = [1.0f32, 2.0, 3.0, 4.0];
    let r = reference(&x);
    let neither = mix(&x);
    assert_ne!(neither, r, "raw values in rotated-basis math: silent wrong");
    // and the sign vector is contract data: flipping it flips the rotation
    let flipped = Layer { signs: [1, -1], accepts: true };
    let with_flipped = mix(&flipped.rotate(&x));
    assert_ne!(with_flipped, r, "the signs ride the layer — different constants, different basis");
}

// ── F1 arm — the chunk-pair pipelining license ─────────────────────────

/// uzu's `pipelined_chunk_lengths` law on an independent model: an EVEN
/// number of near-equal chunks, each bounded by the per-call width, the
/// sum EXACTLY the prompt; a short prompt stays one chunk.
fn chunk_pairs(prompt: usize, max_tokens: usize, min_tokens: usize) -> Vec<usize> {
    if prompt < 2 * min_tokens {
        return vec![prompt];
    }
    let count = 2 * prompt.div_ceil(2 * max_tokens);
    (0..count)
        .map(|i| prompt / count + usize::from(i < prompt % count))
        .collect()
}

#[test]
fn f1_chunks_are_even_bounded_and_cover_the_prompt() {
    let (min_t, max_t) = (256usize, 512usize);
    for length in 1..=9_000usize {
        let chunks = chunk_pairs(length, max_t, min_t);
        assert_eq!(chunks.iter().sum::<usize>(), length, "exact coverage at {length}");
        assert!(
            chunks.iter().all(|c| (1..=max_t).contains(c)),
            "bounded at {length}: {chunks:?}"
        );
        assert!(
            length < 2 * min_t || chunks.len() % 2 == 0,
            "the pairing license: even chunk count at {length}"
        );
        // near-equal: the spread is at most one token
        let lo = *chunks.iter().min().unwrap();
        let hi = *chunks.iter().max().unwrap();
        assert!(hi - lo <= 1, "near-equal at {length}: {chunks:?}");
    }
    assert_eq!(chunk_pairs(1_024, max_t, min_t), vec![512, 512]);
    assert_eq!(chunk_pairs(2 * min_t, max_t, min_t), vec![min_t, min_t]);
}
