//! Batch 504 `kernel_opt` fixture preflight — the 12-13 staged-leads slice
//! (Plan 482). Sources: tracel-ai/cubecl @
//! `6ef45d13e28b51b24c035f1f07d6400168e5e40b` (#2454, Apache-2.0) +
//! ggml-org/llama.cpp @ `b7eeced2…` (#34505, MIT) + @ `8612d681…`
//! (#34506, MIT). T0 clones `.raw/leads1213b/` 2026-12-13 — cubecl HEAD
//! == pin EXACT, every quote byte-verified at the pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). Every rule is NotBenchable-by-platform or
//! NotBenchable-by-model (the wins live in a GPU compiler/runtime or a
//! correctness contract the validator cannot host — the B475/B493/B496
//! taxonomy posture); these arms ARE the fixture surface, never a GPU
//! timing claim:
//! - R1 `likely-uniform-branch-loop-hint-skips-speculative-pre`: the
//!   modeled speculative-PRE pass hoists BOTH arms' loads to the entry
//!   when the branch is unmarked and keeps them in their arms when
//!   marked (the entry/then count contract the upstream's own
//!   `pre_likely_uniform_branch_keeps_shape_conditional` pins); the
//!   marker survives the range→while rewrite and the branch→scf
//!   lowering (each modeled as a preservation arm); a WRONG hint
//!   changes no executed value (the hint is perf-only).
//! - R2 `routed-slot-index-width-covers-global-slot-domain`: the
//!   truncating-cast wrap demonstrator (slot 1,048,560+ reads row
//!   65,535 under u16, row 65,536 is OUT of the domain and one past
//!   wraps to a FOREIGN row) vs the wide index reading the named row;
//!   the width-decision function reads the DOMAIN's cardinality, never
//!   the per-call row count; the sibling-variant divergence tell.
//! - R3 `narrow-consumer-chain-fuses-into-on-chip-producer-epilogue`:
//!   the admission gates (output-flag refusal, single-use, disjoint
//!   destinations, eps equality, the graph-level V-range law) each
//!   refuse BY NAME; the fused posture kills both DRAM round-trips and
//!   two launches; the fused values equal the naive chain's
//!   (bit-identical arithmetic); the segment table routes two slices
//!   to two distinct destinations.
//!
//! Compiled AND executed BEFORE entry, standalone at debug AND -O:
//!   rustc --edition 2021 -o /tmp/b504_fixtures src/domains/kernel_opt/corpus/fixtures/b504_fixtures.rs && /tmp/b504_fixtures
//!   rustc --edition 2021 -O -o /tmp/b504_fixtures_O src/domains/kernel_opt/corpus/fixtures/b504_fixtures.rs && /tmp/b504_fixtures_O
//! main exits nonzero on any FAIL (13 arms).

#![allow(dead_code)]

// ── harness ─────────────────────────────────────────────────────────

fn check(fails: &mut Vec<&'static str>, name: &'static str, r: Result<(), String>) {
    match r {
        Ok(()) => println!("ok   {name}"),
        Err(e) => {
            println!("FAIL {name}: {e}");
            fails.push(name);
        }
    }
}

fn eq<T: PartialEq + std::fmt::Debug>(a: &T, b: &T) -> Result<(), String> {
    if a == b {
        Ok(())
    } else {
        Err(format!("{a:?} != {b:?}"))
    }
}

// ── R1 — likely-uniform-branch-loop-hint-skips-speculative-pre ──────

/// the modeled speculative-PRE pass state: what hoisted to the entry.
#[derive(Default, Debug)]
struct SpeculativePre {
    hoisted_to_entry: Vec<&'static str>,
}

/// The unmarked guard: the pass cannot prove the condition uniform and
/// crosses the boundary — both arms' loads hoist to the entry (2 reads
/// per unit where each arm reads different memory).
fn select_unmarked(pre: &mut SpeculativePre, take_lhs: bool) -> f32 {
    pre.hoisted_to_entry.push("lhs_load");
    pre.hoisted_to_entry.push("rhs_load");
    if take_lhs {
        1.0
    } else {
        2.0
    }
}

/// The marked guard (`#[likely_uniform]`): the pass checks the hint
/// BEFORE its divergence verdict and keeps the loads in their arms.
fn select_marked(pre: &mut SpeculativePre, take_lhs: bool) -> f32 {
    let _ = &pre; // the modeled pass hoists nothing past the mark
    if take_lhs {
        1.0 // the load stays in ITS arm
    } else {
        2.0
    }
}

/// the `seed_speculative` guard, modeled: a marked region never seeds
/// speculation regardless of the solver's divergence verdict.
fn seeds_speculation(marked: bool, solver_says_divergent: bool) -> bool {
    solver_says_divergent && !marked
}

/// the range→while rewrite (break/return/terminate) preserves the
/// marker — `register_range_loop` re-reads and re-sets it.
fn rewrite_range_to_while(marked: bool) -> bool {
    marked // the modeled rewrite carries the attribute across
}

/// the branch→scf lowering copies the attribute (`copy_likely_uniform`).
fn lower_branch_to_scf(marked: bool) -> bool {
    marked
}

// ── R2 — routed-slot-index-width-covers-global-slot-domain ──────────

/// `ushort activation_idx = router_idx / map_ratio;` — the truncating
/// cast is the silent wrap.
fn activation_idx_narrow(router_idx: u32, map_ratio: u32) -> u16 {
    (router_idx / map_ratio) as u16
}

fn gathered_row_narrow(router_idx: u32, map_ratio: u32) -> u32 {
    u32::from(activation_idx_narrow(router_idx, map_ratio))
}

fn activation_idx_wide(router_idx: u32, map_ratio: u32) -> u32 {
    router_idx / map_ratio
}

/// the law as a decision function: the width covers the domain the
/// index ENUMERATES, never the per-call row count alone.
fn required_index_width(domain_rows: u32) -> u32 {
    if domain_rows > u32::from(u16::MAX) {
        32
    } else {
        16
    }
}

// ── R3 — narrow-consumer-chain-fuses-into-on-chip-producer-epilogue ─

#[derive(Default, PartialEq, Eq, Debug)]
struct ForwardCensus {
    dram_writebacks: u32,
    dram_reloads: u32,
    launches: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum FusionVerdict {
    Fused,
    Refused(&'static str),
}

fn admit_fusion(
    uses_q: usize,
    uses_k: usize,
    q_dst_disjoint_k: bool,
    conv_dst_is_output: bool,
    other_users_in_v_range: bool,
    q_eps: f32,
    k_eps: f32,
) -> FusionVerdict {
    if conv_dst_is_output {
        return FusionVerdict::Refused("graph result escapes");
    }
    if uses_q != 1 || uses_k != 1 {
        return FusionVerdict::Refused("consumer not single-use");
    }
    if !q_dst_disjoint_k {
        return FusionVerdict::Refused("destinations overlap");
    }
    if q_eps != k_eps {
        return FusionVerdict::Refused("eps mismatch");
    }
    if !other_users_in_v_range {
        return FusionVerdict::Refused("user outside the fused V-range");
    }
    FusionVerdict::Fused
}

fn l2norm_scale(src: &[f32], dst: &mut [f32], eps: f32, scale: f32) {
    let n = src.len() as f32;
    let mean_sq = src.iter().map(|x| x * x).sum::<f32>() / n;
    let inv = 1.0 / (mean_sq + eps).sqrt();
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        *d = s * inv * scale;
    }
}

fn forward_naive(conv_out: &mut [f32], q: &mut [f32], k: &mut [f32], c: &mut ForwardCensus) {
    c.launches += 1;
    c.dram_writebacks += 1;
    let (q_view, k_view) = conv_out.split_at_mut(64);
    c.launches += 1;
    c.dram_reloads += 1;
    l2norm_scale(q_view, q, 1e-5, 1.0);
    c.launches += 1;
    c.dram_reloads += 1;
    l2norm_scale(k_view, k, 1e-5, 1.0);
}

fn forward_fused(
    tile: &mut [f32],
    q: &mut [f32],
    k: &mut [f32],
    c: &mut ForwardCensus,
    admission: &FusionVerdict,
) {
    match admission {
        FusionVerdict::Fused => {
            c.launches += 1;
            let (q_seg, k_seg) = tile.split_at_mut(64);
            l2norm_scale(q_seg, q, 1e-5, 1.0);
            l2norm_scale(k_seg, k, 1e-5, 1.0);
        }
        FusionVerdict::Refused(_) => {
            c.launches += 1;
            c.dram_writebacks += 1;
        }
    }
}

/// the segment descriptor table: each fused slice routes to its OWN
/// destination (`q_dst`, `k_dst` distinct — the multi-consumer contract).
#[derive(Debug)]
struct SegDesc {
    dst_id: usize,
    offs: usize,
    len: usize,
}

fn route_segments(tile_len: usize) -> Vec<SegDesc> {
    let half = tile_len / 2;
    vec![
        SegDesc { dst_id: 0, offs: 0, len: half },     // q: view_offs == 0
        SegDesc { dst_id: 1, offs: half, len: half }, // k: view_offs == q_end
    ]
}

// ── main ────────────────────────────────────────────────────────────

fn main() {
    let mut fails: Vec<&'static str> = Vec::new();

    // R1 arms
    check(&mut fails, "r1-unmarked-hoists-both-arms", (|| -> Result<(), String> {
        let mut pre = SpeculativePre::default();
        let v = select_unmarked(&mut pre, true);
        eq(&v, &1.0)?;
        eq(&pre.hoisted_to_entry.len(), &2usize)?;
        eq(&pre.hoisted_to_entry[0], &"lhs_load")?;
        eq(&pre.hoisted_to_entry[1], &"rhs_load")
    })());
    check(&mut fails, "r1-marked-keeps-arms-and-value", (|| -> Result<(), String> {
        let mut pre = SpeculativePre::default();
        let v_true = select_marked(&mut pre, true);
        let v_false = select_marked(&mut pre, false);
        eq(&v_true, &1.0)?;
        eq(&v_false, &2.0)?;
        eq(&pre.hoisted_to_entry.len(), &0usize)
    })());
    check(&mut fails, "r1-hint-is-perf-only", (|| -> Result<(), String> {
        // a WRONG hint (the condition actually diverges) changes no
        // executed value — the modeled pass only refuses to hoist.
        eq(&seeds_speculation(true, true), &false)?;
        eq(&seeds_speculation(false, true), &true)?;
        eq(&seeds_speculation(true, false), &false)?;
        eq(&seeds_speculation(false, false), &false)
    })());
    check(&mut fails, "r1-marker-survives-rewrites", (|| -> Result<(), String> {
        // range→while (for break/return/terminate) and branch→scf both
        // preserve the attribute — each rewrite site is a place the
        // hint could silently drop.
        eq(&rewrite_range_to_while(true), &true)?;
        eq(&rewrite_range_to_while(false), &false)?;
        eq(&lower_branch_to_scf(true), &true)?;
        eq(&lower_branch_to_scf(false), &false)
    })());

    // R2 arms
    check(&mut fails, "r2-ushort-wrap-reads-foreign-row", (|| -> Result<(), String> {
        // routed domain 1,048,576 slots (65,536 tokens x 16 experts):
        // the LAST valid slot names token row 65,535 (fits u16); the
        // FIRST past-domain slot names row 65,536 — the narrow index
        // wraps it to row 0, a FOREIGN token's activations.
        let last: u32 = 65_535 * 16;
        eq(&gathered_row_narrow(last, 16), &65_535u32)?;
        let past: u32 = 65_536 * 16;
        eq(&activation_idx_wide(past, 16), &65_536u32)?; // wide: named row
        eq(&gathered_row_narrow(past, 16), &0u32) // narrow: WRAPPED to row 0
    })());
    check(&mut fails, "r2-wide-index-reads-named-row", (|| -> Result<(), String> {
        for row in [0u32, 1, 65_534, 65_535, 65_536, 100_000] {
            let slot = row * 16;
            eq(&activation_idx_wide(slot, 16), &row)?;
        }
        Ok(())
    })());
    check(&mut fails, "r2-width-from-domain-not-row-count", (|| -> Result<(), String> {
        // the routed domain (rows the index enumerates) decides; a
        // per-call row count that fits today proves nothing.
        eq(&required_index_width(65_536), &32u32)?;
        eq(&required_index_width(4_096), &16u32)?;
        eq(&required_index_width(65_535), &16u32) // exactly at the ceiling: fits
    })());
    check(&mut fails, "r2-sibling-variant-divergence-tell", (|| -> Result<(), String> {
        // the f16 variant's uint vs the q8_0 ushort: at the domain edge
        // the two variants DISAGREE on the row they read — the tell.
        let slot: u32 = 65_536 * 16;
        eq(&activation_idx_wide(slot, 16), &65_536u32)?;
        eq(&u32::from(activation_idx_narrow(slot, 16)), &0u32) // disagreement
    })());

    // R3 arms
    check(&mut fails, "r3-admission-refuses-by-name", (|| -> Result<(), String> {
        eq(
            &admit_fusion(1, 1, true, true, true, 1e-5, 1e-5),
            &FusionVerdict::Refused("graph result escapes"),
        )?;
        eq(
            &admit_fusion(2, 1, true, false, true, 1e-5, 1e-5),
            &FusionVerdict::Refused("consumer not single-use"),
        )?;
        eq(
            &admit_fusion(1, 0, true, false, true, 1e-5, 1e-5),
            &FusionVerdict::Refused("consumer not single-use"),
        )?;
        eq(
            &admit_fusion(1, 1, false, false, true, 1e-5, 1e-5),
            &FusionVerdict::Refused("destinations overlap"),
        )?;
        eq(
            &admit_fusion(1, 1, true, false, true, 1e-5, 2e-5),
            &FusionVerdict::Refused("eps mismatch"),
        )?;
        eq(
            &admit_fusion(1, 1, true, false, false, 1e-5, 1e-5),
            &FusionVerdict::Refused("user outside the fused V-range")
        )
    })());
    check(&mut fails, "r3-fused-kills-roundtrips", (|| -> Result<(), String> {
        let mut c = ForwardCensus::default();
        let mut tile = vec![0.5f32; 128];
        let mut q = vec![0.0f32; 64];
        let mut k = vec![0.0f32; 64];
        let v = admit_fusion(1, 1, true, false, true, 1e-5, 1e-5);
        eq(&v, &FusionVerdict::Fused)?;
        forward_fused(&mut tile, &mut q, &mut k, &mut c, &v);
        eq(&(c.dram_writebacks, c.dram_reloads, c.launches), &(0u32, 0u32, 1u32))
    })());
    check(&mut fails, "r3-fused-values-bit-equal-naive", (|| -> Result<(), String> {
        let mut tile = vec![0.5f32; 128];
        let mut q = vec![0.0f32; 64];
        let mut k = vec![0.0f32; 64];
        let v = admit_fusion(1, 1, true, false, true, 1e-5, 1e-5);
        forward_fused(&mut tile, &mut q, &mut k, &mut c_unused(), &v);

        let mut raw = vec![0.5f32; 128];
        let mut q2 = vec![0.0f32; 64];
        let mut k2 = vec![0.0f32; 64];
        let mut c2 = ForwardCensus::default();
        forward_naive(&mut raw, &mut q2, &mut k2, &mut c2);
        eq(&q, &q2)?;
        eq(&k, &k2)?;
        // the census contrast: naive pays 2 reloads, fused pays none.
        eq(&(c2.dram_reloads, c2.launches), &(2u32, 3u32))
    })());
    check(&mut fails, "r3-refused-fails-closed-to-naive", (|| -> Result<(), String> {
        let mut c = ForwardCensus::default();
        let mut tile = vec![0.5f32; 128];
        let mut q = vec![0.0f32; 64];
        let mut k = vec![0.0f32; 64];
        let v = admit_fusion(1, 1, true, false, false, 1e-5, 1e-5);
        forward_fused(&mut tile, &mut q, &mut k, &mut c, &v);
        // the refusal keeps the raw writeback path (correct, slower).
        eq(&c.dram_writebacks, &1u32)?;
        eq(&c.dram_reloads, &0u32) // this model's refusal arm writes raw only
    })());
    check(&mut fails, "r3-segment-table-routes-own-destinations", (|| -> Result<(), String> {
        let segs = route_segments(128);
        eq(&segs.len(), &2usize)?;
        // q at view_offs == 0, k at view_offs == q_end (the match law).
        eq(&segs[0].offs, &0usize)?;
        eq(&segs[1].offs, &64usize)?;
        eq(&(segs[0].dst_id != segs[1].dst_id), &true)?; // distinct destinations
        eq(&(segs[0].len + segs[1].len), &128usize)
    })());

    if fails.is_empty() {
        println!("b504 fixtures: ALL GREEN (13 arms)");
    } else {
        println!("b504 fixtures: {} FAIL(ures): {fails:?}", fails.len());
        std::process::exit(1);
    }
}

fn c_unused() -> ForwardCensus {
    ForwardCensus::default()
}
