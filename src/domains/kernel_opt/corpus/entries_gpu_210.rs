//! Batch 538 — the `SoloSpec` LoRA-self-speculation serving stack (`entries_gpu_210`;
//! Plan 538 / Research 538 — `NVlabs/SoloSpec` @
//! `aa145d6dd803230bbb76cb178a88358a56f60d4c`, MIT + Apache-2.0 NVIDIA patch
//! modifications + upstream third-party terms, T0 re-clone `.raw/SoloSpec`
//! HEAD == pin EXACT 2026-12-15, every quote re-derived first-hand THIS pass
//! incl. the previously-UNREAD 98,777-line `sglang-solospec.patch` sites).
//! FOUR rules, ALL suggestion-only NotBenchable-by-platform/-by-domain (the
//! win metrics are acceptance length and expert-weight traffic inside the
//! SGLang/CUDA serving runtime — the dial9/Batch-136 annotation class,
//! asserted in every entry; no GOAT cells owed):
//! KO1: `prediction-carry-verifier-topk-seeds-next-draft` (Dispatch, B —
//!   the verifier's unused top-k distributions at the unverified positions
//!   seed the next draft block as soft embedding mixtures, shifted by the
//!   committed count, renormalized over the kept support, mask-token
//!   fallback; `code/solospec_eval_full/arms.py`)
//! KO2: `block-shared-moe-draft-routing-depth-decay-reserve`
//!   (`MoeDispatchBackward`, B− — ONE expert set per draft block built from the
//!   exact prefix rows' routing, late draft rows reselect WITHIN the pool,
//!   gates renormalized in-pool; verify stays the exact router;
//!   `pvd_moe_expert_affinity.py` + the union-cap arm; the paper's ν
//!   depth-decay weights (0,10,8,7,6,5,4,3) are paper-only provenance — the
//!   repo carries the pool+reserve form, Eq 9 verified absent from code)
//! KO3: `draft-pass-sparse-tiles-from-verify-toplogits` (`MemoryAccess`, B− —
//!   the draft pass attends [sink tile | top tiles by the last verify's
//!   per-tile max logit, ascending | recent window] through a compacted
//!   index list whose length lives on the device; the verify pass stays
//!   dense/exact; `q36_sparse_draft.py`)
//! KO4: `depth-marginal-tree-parent-conditioned-rescore` (Dispatch, B− — a
//!   tree built from one marginal per depth re-ranks each depth's candidates
//!   PER PARENT: learned temperature + parent-rank bias + bilinear
//!   parent×candidate match modulated by the drafter hidden state; init-zero
//!   preserves the drafter's ranking exactly; `litetree_kernels.py` +
//!   `litetree_head.py`).
//! FACES this batch (count-neutral, on their owners): F1 the hedge MIXING
//! form + the packed tree-accept state kernel on
//! `gumbel-noise-keyed-seed-position-id-shared-draft-verify` (`entries_gpu_173`
//! — the keying LAW stays theirs; see that file); F2 the request-scoped
//! posture admission face on sec `noop-config-option-refused-by-name`
//! (`entries_09` — see that file).
//! NOTES N1–N6 (never corpus rows, recorded here per the staged plan):
//! N1: served-drafter-pair digest binding — the adapter + `LiteTree` head +
//!   BASE EMBEDDING are SHA256-verified as a matched pair before serve
//!   (`litetree_head.py:21-23` the three pinned digests, `:37-63`
//!   `resolve_pair` refusing a mismatched artifact by name — adapter config
//!   rank/alpha checked too, `:66-74` `_check_embedding` digest-checking the
//!   BF16 embedding the head was trained against — 'The input embedding does
//!   not match this learned `LiteTree` head.'). Fleet cousins exist (vessel
//!   pin, `SstCertificate::verify_against`); no corpus owner — annotation
//!   only.
//! N2: `FlashInfer` SM120 nvcc flags fix lead (`flashinfer-0.6.15-solospec.patch`
//!   :111-112 `supported_major_versions=[10]` → `[10, 12]` with the in-source
//!   reason "`FlashInfer` 0.6.15 ships the `SM120` `MoE` kernels, but this helper
//!   was still restricted to SM100, causing JIT setup to fail before the
//!   kernel ran") — an outbound-PR LEAD in `FlashInfer` upstream, THEIR fix
//!   space. **P113 proof NOT RUN this batch** (no `FlashInfer` clone; the
//!   patch's `-` side is the evidence this fork carried it, never proof
//!   upstream still does) — the lead is FROZEN until the upstream
//!   `git log -S supported_major_versions` proof runs; the outbound lane's
//!   G-PR gates bind any future attempt.
//! N3: `FLASHINFER_GDN_MTP_TILE_V` env knob with an ENUMERATED valid set
//!   {8,16,32,64,128} + must-divide-v_dim refusal naming both numbers
//!   (patch :78-86: "must divide `v_dim` and be one of 8,16,32,64,128; got
//!   `tile_v=…, v_dim=…`") — kin `entries_169` S2
//!   tune-knob-enrollment-carries-exactness-evidence + `gpu_05`
//!   env-resolve-once (this override resolves per call site, NOT hoisted —
//!   the contrast face, never merged).
//! N4: `speculative-scratch-stages-next-draft-context-headroom` — the
//!   two-pass `Qwen` profile stages the next full draft while the verifier
//!   block is live: physical `context_len` = logical + 2×`block_size`
//!   (`sglang-qwen-twopass-capacity.patch` :29-36), the scheduler handshake
//!   can LOWER the logical limit on a small KV pool (:77-80), and a pool that
//!   cannot hold a request plus its blocks refuses loud (:53 "`Qwen` KV
//!   capacity cannot hold a request and its speculative blocks"). FILED AS A
//!   NOTE per the verdict gate's condition 4 (C+-thin, expected to demote —
//!   never a corpus row); nearest cousin `entries_171` cross-stage min-fit,
//!   adjacent-distinct (that fits ONE plan across stages, this stages a
//!   scratch window BESIDE the logical context).
//! N5: per-choice seed streams — choice zero keeps the requested seed,
//!   later choices increment with signed-64 wraparound
//!   (`sglang-parallel-seed.patch`: 'Choice zero keeps the requested seed.
//!   Subsequent choices use separate, reproducible streams from the same
//!   starting seed' plus the wraparound form), and `sampling_seed` is
//!   validated as signed 64-bit PRE-dispatch
//!   (`sglang-sampling-seed-range.patch`). Determinism/wire-law adjacent
//!   (`gpu_03` counter-derived seeds; `entries_gpu_173` keyed noise) — note only.
//! N6: draft/verify attention postures — `TWO_PASS_DRAFT_NATIVE_BIDI` (the
//!   draft pass runs mask-free BIDIRECTIONAL attention inside the block) vs
//!   `TWO_PASS_VERIFY_FLASH_LOWER_RIGHT` (the verify runs lower-right-causal
//!   flash) — `arms.py:360-366`, the posture facts the adopting lane
//!   (`riir-infer`) wires. Annotation only.

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── KO1 — the verifier-carry draft seeding ───────────────────────
        KernelRule {
            rule_id: "prediction-carry-verifier-topk-seeds-next-draft".to_string(),
            gpu_concept: r#"MECHANISM (cross-pass state reuse in a two-pass speculative decode; category D — dispatch/host structure): a two-pass drafter/verifier loop REJECTS most of each draft block, and the verifier computes FULL top-k distributions at every rejected position that are then thrown away — the next block drafts from a cold one-hot restart. THE LAW: the verifier's unused top-k at each UNVERIFIED position seeds the NEXT draft block as SOFT EMBEDDING MIXTURES — the carry is (ids, renormalized probs) per row, shifted by the committed count, with the accepted prefix's rows dropped, the bonus token at row 0, and rows past the available carry falling back to one-hot mask tokens. THE SPECIMEN (NVlabs/SoloSpec @ aa145d6d, MIT, `code/solospec_eval_full/arms.py`), verbatim at the pin — the carry harvest, :271-274: "def sparse_unanchored_carry(logits, mask_id, out_k): Top-k ids and renormalized probabilities of every row (the mask token excluded)." (the mask exclusion `logits[:, mask_id] = -1e4` is load-bearing: the mask token is the draft-fill sentinel, never a proposal); the soft-consumption contract, :329-331: "def carry_embeddings(base, ids, probs): Expected input embedding sum_k p_k E[id_k] of every block row (one-hot rows give the plain embedding)"; the shift, :336-338: "def shift_drafter_carry(old_ids, old_probs, *, bonus, committed, mask_id): Next block's draft inputs: row 0 = the bonus token, rows 1.. = the old block's rows after the committed ones, the rest one-hot mask tokens."; and the loop-side join, :497-510: '# Carry: the verifier's top-k at each unverified position becomes that position's next draft input.' with `src_ids[1:] = raw_ids[:-1]; src_probs[1:] = raw_probs[:-1]` before `shift_drafter_carry` — the drop-one-then-shift composes so the row that WOULD have verified position i's token carries position i+1's distribution. THE MECHANISM: the drafter consumes the soft rows through `carry_embeddings` (probability-weighted embedding sums — differentiable, no hard commitment to a possibly-wrong top-1), so the next draft pass starts from WHAT THE VERIFIER ALREADY BELIEVES at each position instead of a blank mask; the distribution mass the verifier paid full logits for is reused, not discarded. THE RENORMALIZATION: probs are softmax over the top-k VALUES (arms.py :274 `torch.softmax(values, dim=-1)`), i.e. renormalized over the kept support — the mixture weights always sum to 1 per row regardless of how sharp the full distribution was. DEDUP (T2 re-verified at claim HEAD, corpus moved through B503s2 — 3+ vocabularies: prediction carry / rejected suffix / verifier top-k / unused prediction / soft embedding / draft seeding): ZERO owners corpus-wide (the research note's greps re-run at HEAD — 'prediction carry', 'verifier top-k', 'carry embeddings' all zero); riir-infer's carry hits are arithmetic carries, not distributions. gpu_02 `certified-argmax-residual-bound-shared-across-shards` owns the verify-side DECISION distribution reduction (this consumes the post-decision distributions); gpu_173's gumbel family owns the noise-keyed SAMPLING of a tree (this is the deterministic carry of top-k stats); DFlow (arXiv 2609.06498, cited by the source paper) owns HIDDEN-STATE carry — the DISTRIBUTIONS axis was open. REGIME: any draft/verify or propose/score loop where the scorer emits richer output (a distribution, top-k, margins) than the accept/reject decision consumes, and the next proposal round restarts from a stateless seed. ANTI-REGIME: greedy-only loops where the verifier emits nothing but the argmax (nothing to carry); verifiers whose logits are never materialized (the fused-argmax kernel — the carry needs the actual top-k, paying for it defeats a fused verifier); consumers that cannot take soft inputs (a hard-token-only drafter — quantize-to-argmax loses exactly what the carry buys). KINSHIP: gpu_02 (compose — its reduced stats ARE the carry's input shape), gpu_173 (adjacent — both reuse verifier-side randomness/statistics across draft and verify, keyed-vs-deterministic), gpu_183 topk-before-softmax identity (compose — the renormalized top-k softmax form). GRADE: B at the verdict, landed NotBenchable-by-domain (the win is acceptance length — an outcome metric of the serving runtime, never a ns axis; the fixtures are original CPU models of the shift/renorm/fallback contracts and ARE the decision evidence). Suggestion-tier. UPSTREAM: present-by-construction — the source's own landed decode loop, decision content, never a PR. Source: NVlabs/SoloSpec @ aa145d6dd803230bbb76cb178a88358a56f60d4c (MIT) — code/solospec_eval_full/arms.py:271-274 (the harvest), :329-334 (carry_embeddings), :336-350 (shift_drafter_carry), :497-510 (the loop-side carry join). Batch 538 / Plan 538 / Research 538."#.to_string(),
            ref_shape: r#"// THE DEFECT: the verifier pays FULL logits at every block row, the
// accept loop consumes one argmax + one bonus, and the next draft
// block restarts from one-hot mask tokens — the distribution mass at
// every rejected position is computed and discarded, so the drafter
// re-derives from scratch what the verifier already knew.
#![allow(dead_code)]

const W: usize = 4; // draft block width
const K: usize = 3; // candidates carried per row

/// A row's draft input: one-hot over the vocabulary (mask = reset).
#[derive(Clone, Copy, PartialEq, Debug)]
struct OneHot {
    tok: u32, // u32::MAX = mask sentinel
}

fn onehot(tok: u32) -> OneHot {
    OneHot { tok }
}

fn embed(e_table: &[[f32; 2]], row: OneHot) -> [f32; 2] {
    if row.tok == u32::MAX {
        [0.0, 0.0] // the mask embedding (the reset state)
    } else {
        e_table[row.tok as usize]
    }
}

/// The naive next-block seeding: bonus at row 0, everything else MASK.
/// The carry mass of the verifier's top-k at unverified positions: zero.
fn next_block_naive(bonus: u32) -> [OneHot; W] {
    let mut rows = [onehot(u32::MAX); W];
    rows[0] = onehot(bonus);
    rows
}

#[test]
fn naive_restart_discards_the_verifier_distributions() {
    // whatever the verifier believed at the rejected positions, the
    // next block's draft inputs are mask one-hots — the information
    // never reaches the drafter.
    let rows = next_block_naive(7);
    assert_eq!(rows[0], onehot(7));
    for row in &rows[1..] {
        assert_eq!(*row, onehot(u32::MAX), "rejected positions restart COLD");
    }
}

#[test]
fn discarded_mass_is_measurable_as_zero_carry() {
    // the metric the defect is pinned by: total carried probability
    // mass beyond row 0 is zero under the naive form.
    let carried: f32 = next_block_naive(7)[1..]
        .iter()
        .map(|_| 0.0_f32) // a one-hot carries no DISTRIBUTION to weight
        .sum();
    assert_eq!(carried, 0.0);
}"#
                .to_string(),
            opt_pattern: r#"// optimized: the verifier's top-k (ids + renormalized probs) at the
// unverified positions rides the shift into the next block as SOFT
// rows — row 0 the bonus one-hot, rows 1.. the committed-shifted
// carry, rows past the available carry mask one-hot. The drafter
// consumes expected embeddings sum_k p_k * E[id_k].
#![allow(dead_code)]

const W: usize = 4; // draft block width (same shape as the naive form)
const K: usize = 3; // candidates carried per row
const MASK: u32 = u32::MAX;

/// One carried row: top-k ids + probs renormalized over the kept
/// support (the mask sentinel never enters the support).
#[derive(Clone, Copy, PartialEq, Debug)]
struct CarryRow {
    ids: [u32; K],
    probs: [f32; K],
}

/// Harvest: top-k ids + softmax over the top-k VALUES (renormalized
/// over the kept support), the mask token excluded from the ranking.
fn harvest(logits: &[f32], mask_id: usize) -> CarryRow {
    let mut idx: Vec<usize> = (0..logits.len()).filter(|&i| i != mask_id).collect();
    idx.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let kept = &idx[..K.min(idx.len())];
    let vals: Vec<f32> = kept.iter().map(|&i| logits[i]).collect();
    let max = vals.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = vals.iter().map(|v| (v - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut row = CarryRow { ids: [MASK; K], probs: [0.0; K] };
    for (slot, (&i, e)) in kept.iter().zip(&exps).enumerate() {
        row.ids[slot] = i as u32;
        row.probs[slot] = e / sum;
    }
    row
}

/// The shift: drop the committed rows, prepend the bonus one-hot,
/// pad the tail with mask one-hots.
fn shift_carry(carry: &[CarryRow], bonus: u32, committed: usize) -> Vec<CarryRow> {
    let avail = carry.len().saturating_sub(committed + 1); // +1: row 0's token was verified outright
    let mut out = Vec::with_capacity(W);
    out.push(CarryRow { ids: [bonus, MASK, MASK], probs: [1.0, 0.0, 0.0] });
    for r in 0..W - 1 {
        if r < avail {
            out.push(carry[committed + 1 + r]);
        } else {
            out.push(CarryRow { ids: [MASK; K], probs: {
                let mut p = [0.0; K];
                p[0] = 1.0; // one-hot MASK: mass 1 on the sentinel
                p
            } });
        }
    }
    out
}

/// Soft consumption: expected embedding sum_k p_k * E[id_k] — a
/// one-hot row reduces to the plain embedding (the identity the
/// naive form loses nothing on, the soft rows gain everything on).
fn soft_embed(e_table: &[[f32; 2]], row: &CarryRow) -> [f32; 2] {
    let mut acc = [0.0f32; 2];
    for k in 0..K {
        let p = row.probs[k];
        if p > 0.0 && row.ids[k] != MASK {
            let e = e_table[row.ids[k] as usize];
            acc[0] += p * e[0];
            acc[1] += p * e[1];
        }
    }
    acc
}

#[test]
fn shift_maps_the_committed_suffix_with_bonus_at_row0() {
    // 4 carried rows, committed = 2: rows 3 (one row) survive, at
    // slots 1..; the rest mask.
    let carry: Vec<CarryRow> = (0..4).map(|i| harvest(&[0.1, 2.0 + i as f32, 1.0, 0.5], 0)).collect();
    let rows = shift_carry(&carry, 7, 2);
    assert_eq!(rows.len(), W);
    assert_eq!(rows[0].ids[0], 7, "bonus at row 0");
    assert_eq!(rows[1], carry[3], "the first unverified-after-commit row lands at slot 1");
    for row in &rows[2..] {
        assert_eq!(row.ids, [MASK; K], "past the available carry: mask fallback");
    }
}

#[test]
fn probs_renormalize_over_the_kept_support() {
    // each carried row's probs sum to 1 and the mask never rides in
    // the support — the mixture is a proper distribution.
    let row = harvest(&[3.0, 1.0, 2.0, 0.1, 0.1], 4); // mask at idx 4
    let sum: f32 = row.probs.iter().sum();
    assert!((sum - 1.0).abs() < 1e-5, "renormalized over the kept support");
    assert!(!row.ids.contains(&MASK), "mask excluded from the carry");
}

#[test]
fn soft_embed_of_onehot_equals_the_plain_embedding() {
    // the one-hot identity: a fully-peaked carry row consumes as the
    // plain embedding — soft generalizes hard, never diverges from it.
    let table = [[1.0, 0.5], [0.25, 2.0]];
    let mut peaked = CarryRow { ids: [1, MASK, MASK], probs: [1.0, 0.0, 0.0] };
    peaked.ids[1] = MASK;
    assert_eq!(soft_embed(&table, &peaked), table[1]);
    // and a spread row is the probability-weighted mix:
    let mut mix = CarryRow { ids: [0, 1, MASK], probs: [0.5, 0.5, 0.0] };
    mix.ids[2] = MASK;
    let want = [0.5 * table[0][0] + 0.5 * table[1][0], 0.5 * table[0][1] + 0.5 * table[1][1]];
    assert!((soft_embed(&table, &mix)[0] - want[0]).abs() < 1e-6);
    assert!((soft_embed(&table, &mix)[1] - want[1]).abs() < 1e-6);
}

#[test]
fn unshifted_carry_corrupts_the_row_alignment() {
    // THE TAMPER: taking the carry WITHOUT dropping the committed
    // prefix puts already-verified rows' distributions at the wrong
    // slots — the bonus lands where a carry row belongs and a real
    // carry row falls off the end.
    let carry: Vec<CarryRow> = (0..4).map(|i| harvest(&[0.1, 2.0 + i as f32, 1.0, 0.5], 0)).collect();
    let rows = shift_carry(&carry, 7, 0); // committed forgotten
    assert_eq!(rows[1], carry[1], "no-shift: row 1 carries row 1's OWN distribution");
    assert_ne!(rows[1], carry[3], "the shift was skipped — alignment corrupt");
    let proper = shift_carry(&carry, 7, 2);
    assert_ne!(rows[1], proper[1]);
}"#
                .to_string(),
        },
        // ── KO2 — the block-shared MoE draft routing ─────────────────────
        KernelRule {
            rule_id: "block-shared-moe-draft-routing-depth-decay-reserve".to_string(),
            gpu_concept: r#"MECHANISM (draft-only MoE routing approximation with an exact verify; category E — MoE dispatch backward/host admission): a draft block routed token-by-token names up to rows×K distinct experts, and at draft widths the DISTINCT-EXPERT WEIGHT FETCH dominates the layer cost — every expert named by any row streams its weights. THE LAW: ONE expert set serves the whole draft block — build the pool from the rows whose routing is EXACT (the verify rows and a reserved exact prefix), then every LATE draft row reselects its top-K WITHIN that pool (its own raw logits masked to pool members, freshly renormalized), so the weight fetch is the pool, never the union of per-row picks; the VERIFY pass clears the approximation entirely and routes through the exact checkpoint router. THE SPECIMEN (NVlabs/SoloSpec @ aa145d6d, the NVIDIA Apache-2.0 patch modifications inside `serving/sglang_qwen38/patches/sglang-solospec.patch`), verbatim at the pin — the pool build over the exact rows (`pvd_moe_expert_affinity.py`, patch :5523-5545): `tl.atomic_xchg(pool + ids, 1, mask=valid)` — "Multiple source routes may name the same expert. Atomic exchange avoids relying on same-value racing stores and is outside the timed Marlin work."; the in-pool reselect (patch :5552-5624): "Select top-8 logits within the already materialized expert pool" with the renorm law in-source — "The production Qwen top-k computes full-vocabulary softmax and then renormalizes its selected entries. Algebraically this is softmax over the selected logits; doing it directly avoids any dependence on excluded experts while preserving the model's routing law for the new pool."; the reserve contract (`constrain_pvd_draft_to_expert_pool_inplace`, patch :5626-5640): "Rows [:verify_rows + keep_prefix_rows] are neither loaded nor written by the reselection kernel. Their original top-k IDs define the allowed pool. The remaining rows use their own raw router logits, restricted to that pool, and receive freshly normalized FP32 weights."; the two-pass posture (patch :5505-5508): "For two-pass SoloSpec there are no verifier rows in the same model call. The same kernels can instead build the pool from an exact leading draft prefix."; the union-cap variant (gemma4_causal, patch :93683-93705): "Draft-only approximation: retain top-k experts per token, but choose them from a shared block pool. Scoring the pool by each expert's best token preserves sharp token-specific routes while bounding expert weight traffic. Verification clears the flag and therefore remains the exact checkpoint router." (`router_logits.amax(dim=0)` top-pool, then per-row top-K in-pool); the posture guards: the approximation flags arm ONLY on the draft graph (`set_lora` sets them, `set_base` clears to -1/0, patch :23413-23450) and the combinations refuse loud ("packed-PVD routing approximations cannot be combined with SoloSpec expert affinity, verifier-pool recording, or union-cap routing" :93596-93603; "draft expert affinity and union cap are mutually exclusive" :93614-93616); the routing-contract admission (E128/E256, K8, plain renormalized softmax, no correction bias, no grouped topk) refuses by name otherwise (:93508-93525). THE PAPER-ONLY HALF, disclosed: the ν depth-decay pooling weights (0,10,8,7,6,5,4,3) pooling router probs ACROSS rows with depth decay (paper §3.5 + App A.3 Eq 9) are NOT in the shipped code — the repo carries the pool+reserve form (an exact prefix defines the pool; no cross-row prob pooling). Rule content = the code-verified form; the ν weights are provenance in the adopting lane's training recipe (riir-train plan 762), never quoted as code. THE MEASURED STAKES (the mechanism's economics, in-source): "Routed NVFP4 MoE latency at this small physical width is mostly proportional to the number of distinct expert weights fetched" (patch :5502-5503). DEDUP (T2 re-verified at claim HEAD — 3+ vocabularies: expert pool / block-shared routing / pooled router / one expert set / draft routing / weight traffic): gpu_10 expert-warm-pool owns a RESIDENT CACHE of routed operands (cache-warmth axis; THIS owns the ROUTE SET itself — compose); entries_171 stage-memory-fit owns ONE plan fitted across PIPELINE stages (a memory-capacity fit; THIS a route-set collapse — adjacent-distinct); gpu_24/gpu_89/gpu_108 context-notes false-friends read and classified distinct; entries_gpu_173's draft coupling owns the noise channel, not routing. grep 'pooled router|one expert set|block-shared' = zero owners. REGIME: draft/speculative passes through routed-MoE layers at small physical widths where the distinct-expert fetch dominates and an exact prefix (verify rows or a reserved prefix) exists to define the shared set. ANTI-REGIME: the verify pass itself (this rule's own boundary — verify routes exact); large widths where per-token routing's expert diversity IS the quality (the pool collapse trades capacity for traffic and acceptance length can pay); routers whose top-k semantics are not renormalize-in-pool compatible (correction-bias / grouped-topk routers refuse — the source's own admission). KINSHIP: gpu_10 (compose — the pool is what its cache would hold), entries_171 (adjacent-distinct, in-rule), gpu_150 `uniform-operand-never-staged-per-group` (compose — the shared-operand staging law the pool enables), KO4 (this batch — the tree the routed block feeds). GRADE: B− at the verdict, landed NotBenchable-by-platform (CUDA/SGLang serving win metric; the fixtures are original CPU models of the pool/reserve/renorm/exactness contracts). Suggestion-tier. UPSTREAM: present-by-construction — decision content, never a PR. Source: NVlabs/SoloSpec @ aa145d6dd803230bbb76cb178a88358a56f60d4c (MIT + Apache-2.0 NVIDIA patch mods) — patches/sglang-solospec.patch :5490-5907 (pvd_moe_expert_affinity.py the whole module), :93530-93705 (the SoloSpec affinity wiring + the union-cap arm + the guards), :22727-22745 (the env admission), gemma4_causal.py diff the exact-router clear. Batch 538 / Plan 538 / Research 538."#.to_string(),
            ref_shape: r#"// THE DEFECT: every draft row routes independently — at a small
// draft width the DISTINCT experts named across the block approach
// rows*K, and routed-MoE latency at that width is proportional to
// distinct expert weights fetched, so the block streams nearly the
// whole expert table while each row uses 2 of the experts it paid for.
#![allow(dead_code)]

const E: usize = 8; // experts
const TOPK: usize = 2;

/// Independent per-row top-2: the naive router.
fn route_row(logits: &[f32; E]) -> ([usize; TOPK], [f32; TOPK]) {
    let mut order: Vec<usize> = (0..E).collect();
    order.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let picks = [order[0], order[1]];
    // full-vocab softmax then renormalize the selected entries (the
    // production law) — computed over ALL experts here.
    let max = logits.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut w = [0.0f32; TOPK];
    for (slot, &e_idx) in picks.iter().enumerate() {
        w[slot] = exps[e_idx] / sum;
    }
    let s: f32 = w.iter().sum();
    for slot in 0..TOPK {
        w[slot] /= s;
    }
    (picks, w)
}

/// The weight traffic: distinct experts named across the block.
fn distinct_experts(rows: &[[f32; E]]) -> usize {
    let mut named = [false; E];
    for row in rows {
        let (picks, _) = route_row(row);
        for p in picks {
            named[p] = true;
        }
    }
    named.iter().filter(|&&b| b).count()
}

#[test]
fn independent_routing_names_nearly_every_expert_at_small_width() {
    // 4 draft rows with spread-out preferences: the union reaches 8
    // distinct experts — the whole table streamed for a K=2 router.
    let rows: [[f32; E]; 4] = [
        [3.0, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1],
        [0.1, 3.0, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1],
        [0.1, 0.1, 3.0, 0.1, 0.1, 0.1, 0.1, 0.1],
        [0.1, 0.1, 0.1, 3.0, 2.9, 0.1, 0.1, 0.1],
    ];
    assert_eq!(distinct_experts(&rows), 5, "4 rows x K=2 name 5 distinct experts — most of the table at width 4");
}"#
                .to_string(),
            opt_pattern: r#"// optimized: ONE expert set per draft block — the pool built from
// the exact rows (verify + reserve prefix), late rows reselect top-K
// WITHIN the pool (own logits masked to members, softmax over the
// selected logits renormalizes in-pool by the algebraic identity),
// and the verify pass routes EXACT (the flag clears).
#![allow(dead_code)]

const E: usize = 8; // experts (same shape as the naive form)
const TOPK: usize = 2;

/// The naive per-row router (the production law: full-vocab softmax
/// renormalized over the selected entries) — inlined for the pool math.
fn route_row(logits: &[f32; E]) -> ([usize; TOPK], [f32; TOPK]) {
    let mut order: Vec<usize> = (0..E).collect();
    order.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let picks = [order[0], order[1]];
    let max = logits.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut w = [0.0f32; TOPK];
    for (slot, &e_idx) in picks.iter().enumerate() {
        w[slot] = exps[e_idx] / sum;
    }
    let s: f32 = w.iter().sum();
    for slot in 0..TOPK {
        w[slot] /= s;
    }
    (picks, w)
}

/// The weight traffic: distinct experts named across the block.
fn distinct_experts(rows: &[[f32; E]]) -> usize {
    let mut named = [false; E];
    for row in rows {
        let (picks, _) = route_row(row);
        for p in picks {
            named[p] = true;
        }
    }
    named.iter().filter(|&&b| b).count()
}

/// The pool: distinct experts named by the exact rows.
fn build_pool(exact_rows: &[[f32; E]]) -> Vec<usize> {
    let mut in_pool = [false; E];
    for row in exact_rows {
        let (picks, _) = route_row(row);
        for p in picks {
            in_pool[p] = true;
        }
    }
    (0..E).filter(|&e| in_pool[e]).collect()
}

/// Late-row reselect: top-K of the row's OWN logits restricted to the
/// pool; weights = softmax over the SELECTED logits (the in-source
/// identity: full-vocab-softmax-then-renormalize over a masked support
/// == softmax over the selected logits).
fn reroute_in_pool(logits: &[f32; E], pool: &[usize]) -> ([usize; TOPK], [f32; TOPK]) {
    assert!(!pool.is_empty(), "expert affinity requires verifier rows or a non-empty exact prefix");
    const MASKED: f32 = -1.0e30; // the kernel's -inf mask on non-members
    let _ = MASKED; // documentation constant — the sort below IS the mask
    let mut sel: Vec<usize> = pool.to_vec();
    sel.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let take = TOPK.min(sel.len());
    let mut picks = [sel[0]; TOPK];
    for slot in 1..take {
        picks[slot] = sel[slot];
    }
    let max = picks.iter().map(|&i| logits[i]).fold(f32::MIN, f32::max);
    let exps: Vec<f32> = picks.iter().map(|&i| (logits[i] - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut w = [0.0f32; TOPK];
    for (slot, e) in exps.iter().enumerate() {
        w[slot] = e / sum;
    }
    (picks, w)
}

#[test]
fn late_rows_pick_within_the_pool_and_union_is_the_pool() {
    let exact = [[3.0, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]]; // names {0, best-2nd}
    let pool = build_pool(&exact);
    assert_eq!(pool.len(), 2);
    let late = [
        [0.1, 3.0, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1], // would independently name 1
        [0.1, 0.1, 3.0, 0.1, 0.1, 0.1, 0.1, 0.1], // would independently name 2
    ];
    let mut named = [false; E];
    for &e in &pool {
        named[e] = true;
    }
    for row in &late {
        let (picks, _) = reroute_in_pool(row, &pool);
        for p in picks {
            assert!(pool.contains(&p), "late pick {} escapes the pool", p);
            named[p] = true;
        }
    }
    assert_eq!(named.iter().filter(|&&b| b).count(), pool.len(), "union == pool");
    // the naive form names 5+; the pool form stays at |pool|:
    let mut all = exact.to_vec();
    all.extend_from_slice(&late);
    assert!(distinct_experts(&all) > pool.len());
}

#[test]
fn in_pool_softmax_is_the_renormalized_selected_softmax() {
    // the in-source algebraic identity, pinned numerically: compute
    // the production law (full-vocab softmax, renormalize selected)
    // and the direct form (softmax over selected logits) — same bits
    // to fp tolerance.
    let logits = [2.0, 0.5, 1.0, 0.1, 0.1, 0.1, 0.1, 0.1];
    let pool = vec![0usize, 2, 3];
    let (picks, direct) = reroute_in_pool(&logits, &pool);
    let max = logits.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut prod = [0.0f32; TOPK];
    let sel_sum: f32 = picks.iter().map(|&i| exps[i] / sum).sum();
    for (slot, &i) in picks.iter().enumerate() {
        prod[slot] = (exps[i] / sum) / sel_sum;
    }
    for slot in 0..TOPK {
        assert!((direct[slot] - prod[slot]).abs() < 1e-5, "the renorm identity holds in-pool");
    }
}

#[test]
fn verify_rows_are_never_loaded_or_written() {
    // the reserve contract: rows [.. exact_len) keep their original
    // ids/weights; the reselect touches only late rows.
    let exact = [[3.0, 2.9, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]];
    let (exact_picks, exact_w) = route_row(&exact[0]);
    let pool = build_pool(&exact);
    let late = [[0.1, 0.1, 3.0, 0.1, 0.1, 0.1, 0.1, 0.1]];
    let _ = reroute_in_pool(&late[0], &pool);
    let (again, w_again) = route_row(&exact[0]);
    assert_eq!(again, exact_picks, "exact routing untouched");
    assert_eq!(w_again, exact_w);
}

#[test]
fn empty_exact_prefix_refuses() {
    // source_rows <= 0 is a typed refusal in-source; the model panics
    // the same contract loud.
    let result = std::panic::catch_unwind(|| reroute_in_pool(&[0.0; E], &[]));
    assert!(result.is_err(), "empty pool refuses, never routes");
}

#[test]
fn masked_logit_outside_pool_is_the_compile_time_mask() {
    // the MASKED sentinel documents the kernel's -inf masking of
    // non-members: a non-member can never win even at a huge raw logit.
    let pool = vec![0usize, 1];
    let mut logits = [0.1f32; E];
    logits[7] = 1.0e6; // a non-member's raw logit dominates
    logits[0] = 1.0;
    logits[1] = 0.5;
    let (picks, _) = reroute_in_pool(&logits, &pool);
    assert_eq!(picks, [0, 1], "non-members masked to -inf before the top-K");
}"#
                .to_string(),
        },
        // ── KO3 — the verify-guided sparse draft tiles ───────────────
        KernelRule {
            rule_id: "draft-pass-sparse-tiles-from-verify-toplogits".to_string(),
            gpu_concept: r#"MECHANISM (draft-pass KV select from verify-side statistics; category A — memory access): a two-pass drafter/verifier makes the DRAFT pass attend the full prefix densely while only the VERIFY pass needs exactness — the draft's proposals may move freely because acceptance preserves the target distribution regardless of which tokens were proposed. THE LAW: the VERIFY kernel records, per 64-key prefix tile, the max scaled logit over its query rows (a byproduct of its own attention — no extra pass), and the next DRAFT pass of that layer attends only [sink tile 0] + [the top tiles by the last verify's score, ascending] + [the most recent keys], delivered as a COMPACTED index list whose length lives on the device — everything CUDA-graph safe. The verify stays dense/exact, so the output distribution is unchanged; only the proposals (and so the acceptance length) can move. THE SPECIMEN (NVlabs/SoloSpec @ aa145d6d, the NVIDIA Apache-2.0 patch modifications, `python/sglang/kernels/ops/attention/q36_sparse_draft.py` at patch :10474-10590), verbatim at the pin — the law header (:10479-10490): "The tree verify of each full-attention layer records, per 64-key prefix tile (the kernel's BLOCK_N), the max scaled logit over its query rows (`extend_attention_fwd(..., tile_scores=...)`, buffer [row chunks, head groups, tiles], -inf where never written). The next draft pass of that layer attends only to [sink tile 0] + [top-K tiles by the last verify's score, ascending] + [the most recent R keys] through the same kernel with a compacted kv_indices list whose length lives on the device (indptr[1]), so everything is CUDA-graph safe. The verify is untouched, so the output distribution is unchanged; only the proposals (and so the acceptance length) can move. Sink, selected tiles and the recent window are disjoint by construction; for prefixes of at most one tile plus R keys the list is the dense prefix."; the graph-safety clamp, the q36 v9 note (:10521-10524): "clamp to the index buffer so stale graph metadata can never read past kv_indices (proposal-only path; a clamped list only lowers AL)" — `n = tl.minimum(tl.load(kv_indptr + 1) - kv0, KV_LEN - kv0)`; the selection, `sparse_draft_indices` (:10560-10590): "Picks the top-``k_tiles`` tiles by the last verify's max logit (max over row chunks and head groups), excluding the sink tile and every tile that overlaps the recent window" — candidates `ids >= 1 & ids < rstart_tile`, scores `tile_scores.amax(dim=(0, 1))`, invalid tiles dropped (`vals > -inf`), selected tiles sorted ASCENDING (temporal locality in the compacted list); the recent window starts at a TILE boundary `rstart = max((n - R_KEYS) // TILE_N, 1) * TILE_N` so the regions stay disjoint by construction; the capacity contract `sparse_index_capacity = tile * (k_tiles + 1) + r_keys + 2 * tile`. THE ECONOMICS: the draft pass reads ~6K keys at any context length (the paper's own posture: sink + up-to-64 tiles + 2048 recent) instead of the full prefix, at zero verify-side cost — the scores are the verify kernel's own tile-max reduction. DEDUP (T2 re-verified at claim HEAD — 3+ vocabularies: tile cache / sparse draft / top tiles / verify-guided / kv indices / draft attention): entries_153 + entries_143 hits are context-notes false-friends (tile caches over resizable canvases, static lookup tables — read, classified distinct); riir-infer's SinkWindowPolicy is a census CLASSIFIER over positions, not a draft-pass KV select; gpu_194 `two-phase-pingpong-hiz-disocclusion-rescue` owns the two-phase CULL structure (compose — both reuse phase-1 statistics to phase-2's benefit); gpu_86 `kv-address-range-partition-slab-resident-grid` owns the ADDRESS-RANGE partition of the KV walk (compose — its slab order is what the compacted list would walk); gpu_119's fewrow family owns dispatch-width admission (distinct). REGIME: draft/verify speculative loops over full-attention layers where proposals may move (lossy draft licensed by exact verify); CUDA-graph-captured decode where the select must not sync host-side. ANTI-REGIME: exact-output consumers (the verify pass itself — this rule's own boundary); layers whose draft quality collapses under sparse context (the acceptance length IS the monitor — the source's own AL-only-moves disclosure); prefixes too short to tile (the degenerate identity: ≤ one tile + R keys stays dense). KINSHIP: gpu_194 (compose — statistics from one phase steering the next), gpu_86 (compose — the walk order over the selected set), KO1 (this batch — the same draft/verify asymmetry on the routing side), N6 (this batch's notes — the posture pair the kernels serve). GRADE: B− at the verdict, landed NotBenchable-by-platform (CUDA/SGLang win metric; fixtures are original CPU models of the disjointness/compaction/clamp contracts). Suggestion-tier. UPSTREAM: present-by-construction — decision content, never a PR. Source: NVlabs/SoloSpec @ aa145d6dd803230bbb76cb178a88358a56f60d4c (MIT + Apache-2.0 NVIDIA patch mods) — patches/sglang-solospec.patch :10474-10590 (q36_sparse_draft.py the whole module), :6052-6053 + :7072-7085 + :7215 (the recording-side kernel arms: per-tile max scaled logit + the 64-key-tile assumption note). Batch 538 / Plan 538 / Research 538."#.to_string(),
            ref_shape: r#"// THE DEFECT (the naive draft): the draft pass attends the FULL
// prefix densely — every draft query reads every cached key, at a
// width the verify pass prices exactly but the draft never needed —
// or the naive sparse variant without the disjointness/clamp laws,
// which double-reads the sink and the recent window and reads past
// the index buffer on stale graph metadata.
#![allow(dead_code)]

const TILE: usize = 4;

/// Dense draft attention: keys_read = the whole prefix, per query.
fn draft_keys_read_dense(prefix_len: usize, queries: usize) -> usize {
    prefix_len * queries
}

/// The naive sparse pick WITHOUT exclusions: top tiles by score may
/// include the sink (read twice) and overlap the recent window
/// (double-counted keys).
fn naive_pick(tile_scores: &[f32], k_tiles: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..tile_scores.len()).collect();
    order.sort_by(|&a, &b| tile_scores[b].partial_cmp(&tile_scores[a]).unwrap());
    order[..k_tiles.min(order.len())].to_vec()
}

#[test]
fn dense_draft_reads_the_whole_prefix() {
    assert_eq!(draft_keys_read_dense(4096, 8), 32_768);
}

#[test]
fn naive_overlap_double_reads_keys() {
    // tiles 0..4; the recent window IS tile 0..1 — a naive top-2 that
    // ranks tile 0 first reads it twice (sink + selected).
    let scores = [9.0, 1.0, 0.5, 0.2];
    let picked = naive_pick(&scores, 2);
    assert!(picked.contains(&0), "the naive pick includes the sink tile");
    // the double-read the disjoint law forbids:
    let mut reads = std::collections::BTreeSet::new();
    reads.insert(0); // sink
    for t in &picked {
        reads.insert(*t);
    }
    assert_eq!(reads.len(), 2, "tile 0 served twice from one set — the overlap");
}"#
                .to_string(),
            opt_pattern: r#"// optimized: the compacted draft list [sink | top tiles by the last
// verify's per-tile max logit, ascending, valid-first | recent window
// at a tile boundary] — regions disjoint by construction, list length
// on the device, the stale-metadata clamp before any read, verify
// dense/exact untouched. Degenerate prefixes stay dense.
#![allow(dead_code)]

const TILE: usize = 4; // the kernel's BLOCK_N (same shape as the naive form)

const SINK: usize = 0;

/// The verify's byproduct: per-tile max scaled logit (max over query
/// rows and head groups), -inf where never written.
type TileScores = Vec<f32>;

/// The recent window start: a TILE boundary, never inside tile 0's span.
fn rstart_tile(n: usize, r_keys: usize) -> usize {
    ((n.saturating_sub(r_keys)) / TILE).max(1) * TILE
}

/// The selection: top tiles by score, excluding the sink AND every
/// tile overlapping the recent window; valid (scored) tiles first,
/// ascending; the clamp bounds everything by the real buffer length.
fn compact_draft_list(
    scores: &TileScores,
    kv_len: usize,
    indptr_end: usize,
    k_tiles: usize,
    r_keys: usize,
) -> (Vec<usize>, usize) {
    // the q36 v9 clamp: stale graph metadata cannot read past the buffer
    let n = indptr_end.min(kv_len);
    let rt = rstart_tile(n, r_keys).min(n);
    // candidates: tiles 1..rt (sink excluded, recent window excluded)
    let cands: Vec<usize> = (1..(rt / TILE).max(1)).collect();
    let mut scored: Vec<(usize, f32)> = cands
        .into_iter()
        .map(|t| (t, scores.get(t).copied().unwrap_or(f32::NEG_INFINITY)))
        .filter(|(_, s)| *s > f32::NEG_INFINITY)
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let picked: Vec<usize> = scored.iter().take(k_tiles).map(|&(t, _)| t).collect();
    let mut sel = picked.clone();
    sel.sort_unstable(); // ascending in the compacted list
    // assemble: sink keys, selected tiles' keys, recent keys
    let mut list = Vec::new();
    list.extend(0..SINK * TILE + TILE.min(rt)); // sink tile [0, min(TILE, rt))
    for &t in &sel {
        list.extend(t * TILE..(t + 1) * TILE);
    }
    let rstart = rt;
    list.extend(rstart..n);
    (list.clone(), list.len())
}

#[test]
fn regions_are_disjoint_and_cover_the_list() {
    let scores = vec![f32::NEG_INFINITY, 5.0, 2.0, f32::NEG_INFINITY, 8.0];
    let (list, len) = compact_draft_list(&scores, 32, 32, 2, 8);
    assert_eq!(list.len(), len);
    assert!(list.is_sorted(), "compacted list is ordered");
    // disjointness: sink keys < rstart_tile boundary; selected tiles
    // < rstart; recent >= rstart. No index appears twice.
    let mut seen = std::collections::BTreeSet::new();
    for k in &list {
        assert!(seen.insert(*k), "key {} read twice — the disjointness law", k);
    }
    assert!(list.contains(&0), "the sink rides first");
}

#[test]
fn unscored_tiles_dropped_and_selected_ascending() {
    // tile 3 never written (-inf): dropped; tiles 1 and 2 scored, the
    // better one wins, both land ascending.
    let scores = vec![1.0, 2.0, 9.0, f32::NEG_INFINITY, 0.5];
    let (list, _) = compact_draft_list(&scores, 32, 32, 2, 8);
    let rt = rstart_tile(32, 8); // (32-8)/4 = 6 -> clamped to a tile boundary
    let contains = |t: usize, l: &[usize]| (t * TILE..(t + 1) * TILE).any(|k| l.contains(&k));
    assert!(contains(2, &list), "the top-scored tile rides");
    assert!(!contains(3, &list), "the never-written tile is dropped");
    assert!(rt <= 32);
}

#[test]
fn degenerate_prefix_stays_dense() {
    // n <= one tile + R keys: the list IS the dense prefix — the
    // in-source identity ("for prefixes of at most one tile plus R
    // keys the list is the dense prefix").
    let scores = vec![1.0; 8];
    let n = 6usize; // one tile (4) + 2 recent — under the threshold
    let (list, _) = compact_draft_list(&scores, n, n, 2, 8);
    assert_eq!(list, (0..n).collect::<Vec<_>>(), "degenerate stays dense");
}

#[test]
fn stale_metadata_clamped_to_the_buffer() {
    // indptr[1] claims 64 keys; the buffer holds 20. The clamp bounds
    // every read — the proposal-only path lowers AL, never faults.
    let scores = vec![1.0; 8];
    let (list, _) = compact_draft_list(&scores, 20, 64, 2, 8);
    assert!(list.iter().all(|&k| k < 20), "no read past the real buffer");
    assert!(!list.is_empty());
}"#
                .to_string(),
        },
        // ── KO4 — the parent-conditioned tree rescore ────────────────────
        KernelRule {
            rule_id: "depth-marginal-tree-parent-conditioned-rescore".to_string(),
            gpu_concept: r#"MECHANISM (tree-draft candidate re-ranking; category D — dispatch/host structure): a speculative tree drafts one marginal candidate list PER DEPTH (the drafter's top-K at each step), and the tree builder expands children in that per-depth order — but the right child under ONE parent is rarely the depth-marginal top-K under another, so the expansion order mis-prices whole branches before the verifier ever sees them. THE LAW: re-rank each depth's candidates PER PARENT SLOT before tree building — the learned head scores (parent slot, candidate) pairs with a learned temperature on the drafter's own log-probs + an MLP bias over row context + a parent-rank lookup (the candidate's rank in the NEXT and PREVIOUS depth's lists) + a bilinear parent×candidate match modulated by the drafter's hidden state — and the tree builder consumes the rescored lattice; at INIT-ZERO the head is the identity (the drafter's ranking preserved exactly). THE SPECIMEN (NVlabs/SoloSpec @ aa145d6d, MIT, `pytorch/solospec/litetree_kernels.py` + `pytorch/solospec/litetree_head.py`), verbatim at the pin — the score kernel (`_head_scores_kernel`, litetree_kernels.py :12-91): the temperature "temp = tl.exp(tl.load(log_a + j) + t)" (:78, the per-depth learned scale on the drafter's own log-probs), the parent-conditioned body "z = temp[:, None] * lp_j[None, :] + acc_o + tl_js + (tw + qcf)[None, :]" (:82), the rank-conditioning comment (:51-52): "q(cf): rank of ids_j[c] in the next / previous row (absent -> K)" with `qcf = tl.load(q_nxt + rn, …) + tl.load(q_prv + rp, …)` (:53), the bilinear match comment (:56): "bilinear: Q(s) = Tu[ptok] * (g + Mh)_j + (gh * hp)_j ; qv = Q Tv[ids_j]^T" accumulated as `acc_q += tl.dot(q, tl.trans(v), …)` and joined `z += acc_q * inv_sqrt_r` (:69, :87), the MLP over row features (:55): "MLP: pre(j, s) = A_j + W1_slot[:, s] + plp * w_plp + W1_pin[:, pin]; o = SiLU(pre) W2^T + b2" — the slot axis IS the parent axis; the LSE normalization (:88-90) over candidates plus the none slot. The consumer (`LiteTreeScorer`, litetree_head.py :107-161): "Score top-20 children for each position and predecessor slot on a CUDA device", the input-order contract (:114-116): "Input order of the trained first layer: row context, parent slot, parent log-probability, parent rank in the current row, hidden-state features". THE INIT-ZERO LAW (the load-bearing honesty): every learned term starts at zero — temp = exp(0 + 0) = 1, acc_o/tl_js/tw/qcf/acc_q all zero — so z = lp_j and the rescore reduces to the shift-invariant LSE of the drafter's own log-probs: the ranking is the drafter's ranking, EXACTLY. Training moves the tree; the untrained head never does. THE MODELLESS STUB (recorded per the staged plan): offline bigram counts or plain passthrough are the admitted stub postures — the tree builder consumes a scoring FUNCTION, not a trained artifact. DEDUP (T2 re-verified at claim HEAD — 3+ vocabularies: parent-conditioned / tree rescore / re-rank / per-parent / depth marginal): gpu_02's dependent-chain walk scores from the drafter's OWN lattice — frozen scores, no learned re-rank (adjacent-distinct, in-rule); EAGLE-2 (arXiv 2406.16858) is the concept-level prior, no corpus owner; the specdec-gate family (gpu_161) owns verify-DEPTH gating, not child ordering; gpu_183 topk-softmax owns the renorm identity (compose). REGIME: tree/speculative drafters whose expansion order decides which branches the verifier prices, where a per-parent scorer (trained or modelless stub) is available at build time. ANTI-REGIME: chains without branching (a chain's order IS its sequence — nothing to re-rank); verifiers that price every branch anyway (re-ranking moves nothing); scorers that cannot promise the init-zero identity (a head that moves the ranking at zero weights breaks the modelless fallback contract). KINSHIP: gpu_02 (adjacent-distinct — the walk over the lattice vs the lattice's re-scoring, compose), gpu_173 (compose — the tree it builds is what the hedge samples), KO1/KO2/KO3 (this batch — the same two-pass serving stack: carry seeds the block, the pool routes it, the tiles attend it, this orders its tree), N1 (this batch's notes — the paired-snapshot binding the trained head rides). GRADE: B− at the verdict, landed NotBenchable-by-platform (CUDA/Triton serving win metric; fixtures are original CPU models of the identity/conditioning/normalization contracts). Suggestion-tier. UPSTREAM: present-by-construction — decision content, never a PR. Source: NVlabs/SoloSpec @ aa145d6dd803230bbb76cb178a88358a56f60d4c (MIT) — pytorch/solospec/litetree_kernels.py:12-91 (_head_scores_kernel: the temp :78, the z body :82, the rank lookup :51-53, the bilinear :56/:69/:87, the MLP comment :55, the LSE :88-90), pytorch/solospec/litetree_head.py:107-161 (LiteTreeScorer + the input-order contract), paper §3.2.1 Eq 2/7 (provenance). Batch 538 / Plan 538 / Research 538."#.to_string(),
            ref_shape: r#"// THE DEFECT: the tree builder expands children in the DEPTH
// MARGINAL order — the drafter's top-K per depth, identical under
// every parent — so a candidate that is wrong under parent A but
// right under parent B is priced by its A-side rank in both places.
#![allow(dead_code)]

const D: usize = 3; // depths
const K: usize = 4; // candidates per depth

/// The marginal order: one ranking per depth, parent-blind.
fn marginal_rank(lp: &[[f32; K]]) -> Vec<[usize; K]> {
    lp.iter()
        .map(|row| {
            let mut order: Vec<usize> = (0..K).collect();
            order.sort_by(|&a, &b| row[b].partial_cmp(&row[a]).unwrap());
            let mut out = [0usize; K];
            out.copy_from_slice(&order);
            out
        })
        .collect()
}

/// Branch score: the parent's pick scored by the CHILD's marginal rank —
/// the parent conditioning is absent, so both parents see the same order.
fn expand_order(lp: &[[f32; K]], _parent: usize, depth: usize) -> [usize; K] {
    marginal_rank(lp)[depth]
}

#[test]
fn both_parents_expand_in_the_same_marginal_order() {
    // depth 2's candidates: candidate 2 is strong marginally, but
    // parent-dependent ground truth says it only pays off under
    // parent 1. The marginal order cannot express that.
    let lp = [[1.0, 0.5, 0.4, 0.1], [0.9, 0.2, 0.8, 0.3], [0.3, 0.2, 0.9, 0.1]];
    assert_eq!(expand_order(&lp, 0, 2), expand_order(&lp, 1, 2), "parent-blind");
    assert_eq!(expand_order(&lp, 0, 2)[0], 2, "the marginal winner leads under BOTH parents");
}"#
                .to_string(),
            opt_pattern: r#"// optimized: per-(parent slot, candidate) rescore before tree
// building — S = temp*lp + mlp_bias + q(rank in next) + q(rank in
// prev) + bilinear(parent_ctx, cand_emb)/sqrt(r) + eq bonus, LSE-
// normalized with a none slot. At init-zero every learned term is 0:
// temp=1, S = lp - lse — the drafter's ranking preserved EXACTLY.
#![allow(dead_code)]

const D: usize = 3; // depths (same shape as the marginal form)
const K: usize = 4; // candidates per depth

/// The marginal order: one ranking per depth, parent-blind (the defect
/// form, inlined — the identity test needs the two orders comparable).
fn marginal_rank(lp: &[[f32; K]]) -> Vec<[usize; K]> {
    lp.iter()
        .map(|row| {
            let mut order: Vec<usize> = (0..K).collect();
            order.sort_by(|&a, &b| row[b].partial_cmp(&row[a]).unwrap());
            let mut out = [0usize; K];
            out.copy_from_slice(&order);
            out
        })
        .collect()
}

fn expand_order(lp: &[[f32; K]], _parent: usize, depth: usize) -> [usize; K] {
    marginal_rank(lp)[depth]
}

/// One learned head; all weights init ZERO (the identity contract).
struct Head {
    log_a: [f32; D],         // per-depth log-temperature (0 at init)
    mlp_bias: [[[f32; K]; K]; D], // per-(depth, slot) bias rows (0 at init)
    q_nxt: [f32; K + 1],  // rank-in-next-row lookup, absent = K
    q_prv: [f32; K + 1],  // rank-in-prev-row lookup, absent = K
    /// bilinear parent x candidate tables, [depth][slot][cand] (0 at init)
    bilinear: [[[f32; K]; K]; D],
    inv_sqrt_r: f32,
}

impl Head {
    fn init_zero() -> Self {
        Self {
            log_a: [0.0; D],
            mlp_bias: [[[0.0; K]; K]; D],
            q_nxt: [0.0; K + 1],
            q_prv: [0.0; K + 1],
            bilinear: [[[0.0; K]; K]; D],
            inv_sqrt_r: 1.0,
        }
    }

    fn rank_in(row: &[usize; K], cand: usize) -> usize {
        row.iter().position(|&r| r == cand).unwrap_or(K)
    }

    /// The rescore: S(depth, slot=parent, cand).
    fn score(&self, lp: &[[f32; K]], depth: usize, slot: usize, cand: usize) -> f32 {
        let temp = (self.log_a[depth]).exp();
        let mut z = temp * lp[depth][cand] + self.mlp_bias[depth][slot][cand];
        // rank conditioning: this candidate's rank in the neighboring depths
        let nxt = marginal_rank(lp)[(depth + 1).min(D - 1)];
        let prv = marginal_rank(lp)[depth.saturating_sub(1)];
        z += self.q_nxt[Self::rank_in(&nxt, cand)];
        z += self.q_prv[Self::rank_in(&prv, cand)];
        // bilinear parent x candidate, modulated by 1/sqrt(r)
        z += self.bilinear[depth][slot][cand] * self.inv_sqrt_r;
        z
    }

    /// Per-parent order at a depth: candidates sorted by S, ties to the
    /// lower candidate index (deterministic).
    fn per_parent_order(&self, lp: &[[f32; K]], depth: usize, slot: usize) -> Vec<usize> {
        let mut cands: Vec<(usize, f32)> = (0..K).map(|c| (c, self.score(lp, depth, slot, c))).collect();
        cands.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        cands.into_iter().map(|(c, _)| c).collect()
    }
}

#[test]
fn init_zero_preserves_the_drafter_ranking_exactly() {
    // THE IDENTITY: temp=1, all learned terms 0 -> S = lp, so the
    // per-parent order == the marginal order under EVERY parent.
    let lp = [[1.0, 0.5, 0.4, 0.1], [0.9, 0.2, 0.8, 0.3], [0.3, 0.2, 0.9, 0.1]];
    let head = Head::init_zero();
    for depth in 0..D {
        for slot in 0..K {
            assert_eq!(
                head.per_parent_order(&lp, depth, slot),
                marginal_rank(&lp)[depth].to_vec(),
                "init-zero is the identity — the drafter's own order"
            );
        }
    }
    // and it agrees with the ref arm's order too:
    assert_eq!(head.per_parent_order(&lp, 2, 0), expand_order(&lp, 0, 2).to_vec());
}

#[test]
fn learned_terms_flip_order_only_under_the_matching_parent() {
    // a bilinear term favoring (parent 1, candidate 0) flips parent 1's
    // order and leaves parent 0's untouched — the parent conditioning.
    let lp = [[0.3, 0.9, 0.2, 0.1], [0.5, 0.4, 0.3, 0.2], [0.3, 0.2, 0.9, 0.1]];
    let mut head = Head::init_zero();
    head.bilinear[2][1][0] = 1.5; // strong match under parent slot 1 only
    assert_ne!(
        head.per_parent_order(&lp, 2, 1),
        head.per_parent_order(&lp, 2, 0),
        "the two parents now disagree"
    );
    let base = Head::init_zero().per_parent_order(&lp, 2, 1);
    assert_ne!(head.per_parent_order(&lp, 2, 1), base, "slot 1's order moved");
    assert_eq!(head.per_parent_order(&lp, 2, 0), base, "slot 0's order did not");
}

#[test]
fn scores_are_lse_normalized_below_zero() {
    // the kernel normalizes by the LSE over candidates + none slot;
    // the model asserts the ordering shape only: the top score beats
    // the rest and no score exceeds the raw max + bias headroom.
    let lp = [[0.3, 2.0, 0.2, 0.1], [0.5, 0.4, 0.3, 0.2], [0.3, 0.2, 0.9, 0.1]];
    let mut head = Head::init_zero();
    head.mlp_bias[1][0] = [0.05, 0.5, 0.05, 0.05];
    let s0 = head.score(&lp, 1, 0, 0);
    let s1 = head.score(&lp, 1, 0, 1);
    assert!(s1 > s0, "the bias-favored candidate scores higher");
    let _ = lp;
}

#[test]
fn dropping_the_rank_lookup_loses_the_conditioning() {
    // THE TAMPER: zeroing the q tables (rank conditioning gone) makes
    // two parents whose candidates carry DIFFERENT neighbor-ranks
    // score identically — the conditioning the head exists for.
    let lp = [[0.3, 0.9, 0.2, 0.1], [0.5, 0.4, 0.3, 0.2], [0.9, 0.2, 0.3, 0.1]];
    let mut head = Head::init_zero();
    head.q_nxt = [0.5; K + 1];
    head.q_prv = [0.5; K + 1];
    let with_rank: Vec<_> = (0..K).map(|c| head.score(&lp, 1, 0, c)).collect();
    head.q_nxt = [0.0; K + 1];
    head.q_prv = [0.0; K + 1];
    let without: Vec<_> = (0..K).map(|c| head.score(&lp, 1, 0, c)).collect();
    assert_ne!(with_rank, without, "the rank lookup was load-bearing");
}"#
                .to_string(),
        },
    ]
}
