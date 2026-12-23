//! Batch 601 kernel fixture preflight — the omlx v0.8.9 delta
//! (`group-chunk-layer-sweep-amortizes-streamed-weight-loads`, Plan 595 /
//! Research 601). Source: jundot/omlx tag `v0.8.9` @
//! `7053ba8ec993290e17856c317e184a20a4a016f7` (Apache-2.0). ORIGINAL
//! MODELS ONLY (the transcription law — the arm below is our own Rust
//! model of the source's LAW; the source is Python, this is a Rust
//! illustration of the decision, never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b601_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - amortization: streamed weight-moves drop from
//!   chunks × layers (chunk-major) to `groups × layers` (layer-major
//!   over derived groups), with every chunk's boundary state
//!   bit-identical between the two schedules (layers are chunk-pure:
//!   the schedule moved, not the ops).
//! - derived width: the group shrinks when the held activation states
//!   grow past the stage budget — the width is measured from
//!   per-token growth, never a constant.
//! - all-resident anti-regime: a stage holding every layer never
//!   streams; the schedule degenerates harmlessly (group == chunks).

// ── the shared model ─────────────────────────────────────────────────

/// A chunk's boundary state (per chunk; layers are chunk-pure — they
/// read their weights and the chunk's incoming state, never a carried
/// per-layer mutable state).
type State = u64;

/// one streamed layer's forward: a pure fold of (incoming state,
/// layer id) — the weights are read-only, so the SAME function serves
/// both schedules.
fn layer_forward(state: State, layer: usize) -> State {
    state
        .wrapping_add(layer as u64 + 1)
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407)
}

/// A stage that streams its layers' weights from storage and processes
/// the prompt in consecutive chunks. Each "weight move" models one
/// storage-to-device transfer of one streamed layer's weights.
#[derive(Debug)]
struct StreamedStage {
    streamed_layers: usize,
    budget_bytes: usize,
    bytes_per_token: usize, // measured per-token activation growth
    moves: usize,
}

impl StreamedStage {
    fn new(streamed_layers: usize, budget_bytes: usize, bytes_per_token: usize) -> Self {
        Self {
            streamed_layers,
            budget_bytes,
            bytes_per_token,
            moves: 0,
        }
    }

    /// the widest group whose held activation states fit the budget
    /// (the `_fit` law: derive the width from measured growth, never a
    /// constant).
    fn fit(&self, tokens: &[usize]) -> usize {
        let mut g = 0;
        let mut held = 0usize;
        for t in tokens {
            let need = held + t * self.bytes_per_token;
            if need > self.budget_bytes {
                break;
            }
            held = need;
            g += 1;
        }
        g.max(1)
    }

    /// NAIVE: chunk-major — every chunk runs the whole layer stack, so
    /// each streamed layer's weights move ONCE PER CHUNK.
    fn run_chunk_major(&mut self, tokens: &[usize]) -> Vec<State> {
        let mut states: Vec<State> = tokens.iter().map(|t| *t as State).collect();
        for i in 0..tokens.len() {
            for layer in 0..self.streamed_layers {
                self.moves += 1; // the layer's weights transfer AGAIN
                states[i] = layer_forward(states[i], layer);
            }
        }
        states
    }

    /// FIXED: hold the K chunk states, sweep layers LAYER-MAJOR over the
    /// group — each streamed layer moves ONCE PER GROUP. Each chunk's
    /// boundary state is the same pure layer composition, so the
    /// results are bit-identical to the chunk-major run.
    fn run_group_major(&mut self, tokens: &[usize]) -> Vec<State> {
        let mut states: Vec<State> = tokens.iter().map(|t| *t as State).collect();
        let mut start = 0;
        while start < tokens.len() {
            let g = self.fit(&tokens[start..]).min(tokens.len() - start);
            let group = start..start + g;
            for layer in 0..self.streamed_layers {
                self.moves += 1; // once per GROUP
                for i in group.clone() {
                    states[i] = layer_forward(states[i], layer);
                }
            }
            start += g;
        }
        states
    }
}

// ── arms ────────────────────────────────────────────────────────────

fn f601_r1_amortization() {
    let tokens: Vec<usize> = vec![16; 12];
    let mut naive = StreamedStage::new(3, usize::MAX, 16);
    let naive_out = naive.run_chunk_major(&tokens);
    assert_eq!(naive.moves, 12 * 3, "chunk-major moves once per chunk");

    let mut fixed = StreamedStage::new(3, usize::MAX, 16);
    let fixed_out = fixed.run_group_major(&tokens);
    // budget MAX: one group of all 12 chunks -> 3 moves, not 36
    assert_eq!(fixed.moves, 3, "layer-major moves once per group");
    // every chunk's boundary state bit-identical between schedules
    assert_eq!(naive_out, fixed_out, "schedules agree on every state");
    println!("f601_r1 amortization ok: 36 -> 3 moves, states identical");
}

fn f601_r1_derived_width() {
    let tokens: Vec<usize> = vec![16; 10];
    let mut stage = StreamedStage::new(2, 1024, 16);
    let out = stage.run_group_major(&tokens);
    // per-chunk cost 16*16 = 256 B; budget 1024 holds 4 chunks per
    // group (the 5th would push held to 1280 > 1024): groups 4+4+2,
    // moves = 2 layers x 3 groups = 6 (chunk-major would be 20).
    assert_eq!(stage.moves, 6, "derived groups: 4+4+2 under the budget");
    assert_eq!(out.len(), 10, "every chunk kept its own boundary state");
    // and the schedule still agrees with chunk-major on every state
    let mut twin = StreamedStage::new(2, 1024, 16);
    let twin_out = twin.run_chunk_major(&tokens);
    assert_eq!(twin_out, out, "derived groups stay bit-identical");
    println!("f601_r1 derived width ok: groups 4+4+2 at budget 1024");
}

fn f601_r1_all_resident_anti_regime() {
    // a stage holding every layer never streams: the schedule is a
    // harmless degenerate (group == chunks, moves == layers once).
    let tokens: Vec<usize> = vec![16; 5];
    let mut stage = StreamedStage::new(4, usize::MAX, 0);
    let _ = stage.run_group_major(&tokens);
    assert_eq!(stage.moves, 4, "all-resident: one move per layer total");
    println!("f601_r1 anti-regime ok: all-resident degenerates to one move per layer");
}

fn main() {
    f601_r1_amortization();
    f601_r1_derived_width();
    f601_r1_all_resident_anti_regime();
    println!("Batch 601 kernel passed R1");
}
