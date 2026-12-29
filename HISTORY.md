## HISTORY.md — riir-refine

## 2026-12-29 — Batch 630 LANDED: the xirtus wave-2 POOL tranche 2 — the foreplay-net io/netcode family seed (Plan 635 T6 pool clause / Research 639 wave-2)

3 rules, all suggestion-only NotBenchable-by-domain bench_spec None — `entries_221`: `baseline-delta-cross-cell-residual-prediction` (allocation — the corpus's FIRST io/netcode family: per-cell field sync encodes each changed word as the delta against its ACKED baseline word with the per-lane previous-CELL fallback (the gate's r1 rename verified byte-for-byte: prev_lanes/prev_deltas persist ACROSS the diffs loop — the no-baseline rung is the previous CELL in-frame, never the previous tick), the coherence bit fires when d1 == the lane's running delta, else the second-order residual rides through write_signed_delta's 2-bit-tagged width ladder (4/6/10-bit signed, else raw 16 — NOT zigzag; :1008-1020; the r1 correction), the exact-repeat fast path ships one bool, the w7 epoch word has its own repeat-or-raw-16 form AFTER the low-word form (no baseline rung, no delta ladder)), `bitset-word-parallel-set-delta-interest` (allocation — the observer's visibility delta is three word-parallel bitwise ops over pre-allocated bitsets (only prev_bits per observer; the rest shared scratch) (entered = curr & !prev / stayed = curr & prev / exited = prev & !curr, the doc-comment identity verbatim :539-541), curr filled from the intrusive spatial-hash walk keyed on the entity's RAW SLOT INDEX, the consumer reads a BORROWED zero-alloc view — with BOTH oracle hazards verified in-source and carried in-rule: the raw-index-vs-NodeId mapping is the consumer's job, and remove_entity (:881-889) does NOT clear the slot's prev_bits (only clear_observer does) so a freed-and-reused index reads 'stayed' — the fixture's slot-reuse arm pins it), `quantized-grid-change-gate` (complexity — the replication change gate compares BOTH SIDES AFTER quantizing to the property's own wire grid (quantize_to_u32 per scalar, per-axis for Vec3, pack-form for quats): a delta inside any f64 epsilon but straddling a code boundary IS a change, a delta outside every epsilon but inside one bucket IS NOT; the .ok() ladder makes two-refusing sides read no-change and a one-sided refusal a change). The tranche's other two candidates STAGED WITH T0 RECEIPTS (never a silent skip): genny N5 rate-derived substeps (gait.rs:310-320 `settles` — the verbatim law 'A long step is taken in short ones: in one piece it would swing wider each time, in a small animal already at 60 steps a second', the `parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0)` rate-derived count; the research row's '3 instances' did NOT re-verify — gait.rs is ONE mechanism site with THREE free-fn call sites (plus the same-named method), wiggy's sub_n is config-passed not rate-derived, crowd has none: the analyst-reported count corrected at T0) + foreplay-physics N1 AVBD adaptive-penalty dual ascent (avbd.rs:2132-2160 the `lambda += penalty * err` + `penalty * beta.min(k_max)` escalation with the residual-shrink skip — zero owners corpus-wide, the AVBD grep zero hits). Sources: Foreplay @ 2df00741a6de (foreplay-net MPL-2.0 verified in its Cargo.toml at the pin; T0 extraction disclosed: the repo's docs/trajectories paths carry `:` in the filenames — invalid on Windows, every tree operation refuses — the anchors extracted per-file via `git show <pin>:<path>`). Dedup greps at landing HEAD (rust_perf 800 + kernel_opt 1303, hits READ): all five atoms zero-owner (the incidental hits: GDN state-rollback laws, quantize-staging mechanics, the ingest_prefill_substep API name, a sign-matrix packing mention). Gates: fixtures b630_perf_fixtures 14/14 standalone debug AND -O zero warnings (6 ladder-arithmetic defects caught en route: the ramp needs TWO seed cells before the coherence tail, the exact-repeat premise, the C2 identity arm's exit entities were wrongly in curr, the C3 straddle points must be the ROUNDING MIDPOINTS (100.5/255, 8.5/15) not code edges, the divergence arm's honest tail — the shifted reference costs one re-anchor residual before the coherence resumes); lib 4340/0; clippy default + no-default + rust_perf_bench -D clean (6 doc_markdown backtick lints fixed en route + the C3 notes gained the NotBenchable class token the annotated-rules validator requires); pins_manifest --write (803); count web one-landing (tests_02 annotated 758→761 ×3 + tests_04/05 800→803 ×5 + health_views perf 803 + total 2523→2526 + kernel batch249 rider); fmt per-file;  VERDICT 2162dfe7 (claude_code) r1 REVISE - six blocking + four same-pass items, ALL fixed same-lease: (B1) C1's residual codec is NOT zigzag - `write_signed_delta` (causal_delta_sync.rs:1008-1020) is a 2-BIT-TAGGED WIDTH LADDER (4-bit signed -8..7, 6-bit -32..31, 10-bit -512..511, else raw 16); the research row's paired :1061-1071 anchor seeded the error (`write_zigzag_i32` serves only coordinates/chunk deltas); "compact to one byte" wrong twice (the cheapest arm is 6 bits; compact_u32 costs at least 10); (B2) C1's fixed_code dropped the FIRST tier (word == reference ships one bool, the running delta UNTOUCHED) - an unchanged lane then cost a residual AND lost its anchor; restored + the equal-tier fixture arm; (B3) the bool costs and lane shape: a coherent lane = 2 bools (not-equal + coherent), an exact repeat = 1 bool, the 14 lanes are u16 HALVES of 7 words (never u32), w7 sits OUTSIDE the fast path (repeat-or-raw-16, no baseline rung); the exact-repeat path IMPLEMENTED in fixed_code (the first draft passed same_as_prev as a flag - detecting nothing); (B4) C3's quantizer: out-of-range CLAMPS (the ratio clamp to [0,1], :1232-1242) - only non-finite refuses; the first draft's refuse-model made the out-of-range arms pass by coincidence (1.0 vs 5.0 = 255 == 255 no-change, -5 vs 9 = 0 vs 255 a change); the saturation arm added; quats also refuse near-zero length; (B5) C2's slot-reuse hazard restated (the first draft's "until the next update overwrites" was BACKWARDS): the next update REPORTS the freed-and-reused slot as STAYED and SUPPRESSES the new occupant's entered - the consumer MISSES THE SPAWN, no self-heal until the occupant leaves; the remedies named (clear-on-removal / generation tags / deferred reuse); (B6) C2's memory shape: ONLY prev_bits is per observer (players * word_count, :749) - curr/entered/stayed/exited are SHARED SCRATCH consumed before the next observer's update; the ops are AND and AND-NOT (no OR/XOR); the reference form is BTreeSet (not HashSet) and does NOT clone prev. SAME-PASS: the N5 receipt corrected (settles at :310-320, THREE free-fn call sites :1277/:1379/:1453 beside the same-named method :1372); the C3 comparison target named (baseline.last_sent, the caller near :1774 - never the previous tick: per-tick comparison lets slow drift go unsent forever); the C3 fixture comment's bucket width (~6.67, not 25) + the 50.0 tie moved; the C1 anti-regime marked as the author's inference (no in-source prose at the pin). THE R1 LESSON (rides the fixture discipline): derive each fixture model from the CALLED HELPER'S BODY, not just the cited function - the first draft's models encoded the author's assumptions and could not catch the codec's real wire form. Fixtures 15/15 debug AND -O after the fixes (the equal-tier arm needs a WIDENED mask - the same-mask repeat hits tier 0 before the equal tier can). numbering + dual_allocation clean. Session: zed-d6e9c056@4090, epoch 1798500842.

## 2026-12-29 — Batch 629 LANDED: the xirtus wave-2 POOL tranche 1 — the genny physics/solver family (Plan 635 T6 pool clause / Research 639 wave-2)

4 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-domain bench_spec None — `entries_220`: `reverse-pass-symmetric-relaxation` (complexity — a one-directional relaxation sweep passes the early corrections forward like a wave that "feeds on itself and shakes the cloth apart, while there and back again is a symmetric step that only calms" (solver.rs:410-413 verbatim); the shape = forward half + the mid-step bend + the SAME list reversed (`.rev()`); the win is convergence-per-damping, never wall-clock per pass; the anti-regimes: Jacobi reads (no mid-step leak), already-alternating order, one-pass shapes), `drift-band-pair-cache-refit-hysteresis` (caching — the pair cache's invalidation predicate is the WHOLE-CLOUD drift band: the mean shift absorbed from every point's delta (a uniform translate never invalidates) + any single point past the band's quarter-square (slack = 0.35 · span) flips the rebuild; warm = shape-preserving `refit` in place ('A tree keeps its shape, for cloth keeps its neighbours'), cold = from-scratch; ONE `seen` clone per invalidation, never per step; solver.rs `look` :534-589), `triangle-inequality-broadphase-early-out` (complexity — the layered priced-skip gate: the four-signal mover census (vel/target-speed/acc/impulse, any one arms) + the call-site displacement gate (`max_disp < 0.35·r` skips `sort_sap` + pairing whole) + the pass's own 0.125r rest-relative moved census + the 2r register distance against the 2.25r build-time rest-overlap exclusion; the skip arm CLEARS the contacts, never serves stale; THE CONSTANT DISCLOSURE: the comment's 2.25r/0.35r arithmetic premise is the source's own calibration — a naive closure reading does not alone forbid registration, the constants carried as source-calibrated never re-derived, the transferable law is the SHAPE; wiggy_xpbd.rs :1324-1335 + :1928-1945 + :589), `dvec3-interior-f32-boundary-projection` (arithmetic — the precision-domain law: widen the geometry kernel's interior to f64 where the direction must hold across a 0.01 mm gap for a whole triangle (near.rs:5-16 module doc verbatim), project back to f32 at the boundary where the consumer reads — one rounding per component at the exit, never store wider; the widen is lossless (as_dvec3), the reduction-family widening rules keep wide ACCUMULATORS to the final store while this keeps the wide type LOCAL to the fn) + the SUBWAVE-ORDERING FACE on entries_18 `repr-align-register-partition-store-forwarding` (the ORDERING lever on the store-forwarding axis entries_18 owns at LAYOUT level: bend hinges in one colour bucket ordered into vertex-disjoint sub-waves — per-vertex u64 busy mask per colour, slot = first free bit of `mask[v2] | mask[v3]`, hinges of one slot sorted contiguous — so same-slot constraints never chain through a shared vertex's raw store; 'Greedy 3-coloring for isometric bend hinges, ordered within each color into vertex-disjoint sub-waves to break RAW store-forwarding chains.' wiggy_xpbd.rs:521-565 verbatim; layout tips WHAT the partition joins, ordering spreads WHO writes concurrently — compose, never merge). N5 (`gait.rs:286-296` rate-derived substep scheduling) does NOT resolve in the genny standalone clone — `gait.rs` is foreplay-fauna, a Foreplay-monorepo crate; staged for the next pool tranche (needs the Foreplay clone), never a silent skip. Sources: genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f (the mined crates foreplay-drape + genny-v5, both MPL-2.0; the GPL members foreplay-physiology + the root manifest never quoted; adult-content domain: mechanisms only) — T0 drift: pin→tip 555642d diff EMPTY (the tip's one extra commit is the genny-v5 docs promotion). Dedup greps at landing HEAD (rust_perf 796 + kernel_opt 1303, hits READ): reverse-pass = entries_gpu_157 owns TREE-refit reverse scheduling (layout scheduling vs solver-sweep symmetry, compose-cite); drift-band/pair-cache = zero owners; broadphase early-out = zero owners; DVec3/double-precision interior = zero owners (the hits are precision-WIDENING reductions, none project an f32-boundary contract back); subwave/store-forwarding = entries_18 owns the axis at layout level (the face). Gates: fixtures b629_perf_fixtures 16/16 standalone debug AND -O zero warnings (2 fixture-authoring defects caught en route: the wave arm's premise re-registered — a stable-damping one-direction sweep's observable is SLOWER CONVERGENCE not divergence, the test now counts iterations-to-target; the is_f32 boundary-arm nonsense removed — the types are f32 by construction); lib 4340/0 default + rust_perf posture; clippy default + rust_perf_bench + no-default -D clean (3 doc_markdown backtick lints fixed en route); pins_manifest --write (800); count web one-landing (tests_01 manifest-derived + tests_02 annotated 754→758 ×3 sites + tests_04/05 796→800 ×5 sites + health_views perf 800 + total 2519→2523 + kernel batch249 rider + the corpus mod.rs header chain resumed at 800 after the Batch-617 staleness disclosed + .docs/11_domains/rust_perf.md 629 head row); fmt per-file; numbering + dual_allocation clean. Batch number re-derived: 629 free (the batch namespace's last 628e; plan 629 is an unrelated SCREENED mining plan). Queue head now: the wave-2 pool remainder (N5 + the other sources' rows) staged for the next pool tranche; concurrent Batch 628f (zed-679c537a@m3, the FACE roster tranche 2/2) landed the roster complete — T6 CLOSED on their side, the 314 lease folded at their landing.  VERDICT session 2605fb63 (claude_code) r1 REVISE — five blocking items, ALL fixed same-lease at the r2 commit: (B1) the HISTORY.md conflict-marker corruption was live on origin (the merge's python resolution failed silently — 4 markers committed, the file duplicated 2237→4486 lines); repaired by rebuilding from `5c4641a88:HISTORY.md` + this batch's single section on top (0 markers, the 628f section byte-identical, each batch header exactly once); (B2) N4's first draft shipped the FALSE inequality (2.25r − 0.7r = 1.55r > 2r) and attributed the 0.35r call-site gate to the triangle inequality — the reviewer found the REAL reconciliation: the PASS's own rest census (0.125r, rest-relative) is the sound half (2.25r − 2·0.125r = 2.0r = min_dist, pairs register on a STRICT d < min_dist — provably sound up to the boundary), while the 0.35r gate reads TARGET-tracking error (p − t, :1197) not rest displacement — a temporal-coherence heuristic whose clear-on-skip drops resting contacts (the hazard named in-rule); renamed `rest-census-broadphase-early-out-triangle-inequality`, the layered shape (heuristic → provable → registration) stated; (B3) N3's first fixed_code re-queried stale trees every step with no skin — the source is a SKIN-INFLATED VERLET NEIGHBOUR LIST (candidates cached at reach = see + slack, consumed every step outside the drift gate, re-searched only on drift; the half-skin band flip = the classic skin rule); renamed `skin-inflated-neighbour-list-drift-band-recompute` with the skin-margin soundness condition in-rule; (B4) N2's first fixed_code did not type-check (`.iter().rev().collect::<Vec<_>>().as_slice()` is `&[&_],` not `&[_]`) and allocated per step — rewritten over the index-reversed slice, zero allocation, SGS vocabulary added for the future dedup; (B5) the N2 fixture compared UNEQUAL work (symmetric 2 passes/step vs one-direction 1) — re-registered at equal work (the two-forward-passes control; symmetric never loses at equal work and beats the single-forward outright; the kink-at-the-sweep-end disturbance makes the wave observable) + the sign-flip assert made real (the deviation's sign flips with the traversal). The N7 amendments: the buggy/fixed arms return the SAME quantity (both normalized unit directions), the geometry moved to 1e3-scale coordinates where the f32 cancellation is real (naive errs ≥ 2× the fixed arm), the f64-lane-halving anti-regime added, the cite span aligned :5-20. WHAT HELD: the FACE on entries_18 (the reviewer: 'the right call'), the compose-cites (gpu_157 layout-scheduling vs solver-symmetry; entries_18 layout vs ordering), N7's law, the provenance (pin full-sha, MPL sources, N5 staged not skipped).  VERDICT r2 REVISE (session 2605fb63) - four of five accepted (HISTORY/N4/N3/N2-fixed-code); the blocker: the N2 equal-work fixture measured a near-TIE (283 vs 284 steps; the whole gain over one pass is twice the work - a static positional fixture cannot express the stability law, which needs the DYNAMIC sim momentum). THE HONEST REFRAME (the reviewer option b) landed: the fixture comment + assert say what is true (never-lose at equal work + beats-single-forward), the rule notes state the stability claim is STATED BY THE SOURCE, not shown by our fixture. The three ride-along fixes: the N2 fixed_code comment-vs-code DRY repaired (the half-pass is ONE fn over an Iterator, called with links.iter() + links.iter().rev()); the N7 zero-gap NaN fixed (normalize_or_zero - a point ON the face returns zero, never NaN); the N3 soundness arm re-aimed at the NON-TRIVIAL direction (a pair OUTSIDE see+skin with both points drifting at most half the skin can never come within see - no false negatives; the trivial inside-reach direction dropped, the dead binding removed). The two nits: the N4 BOUNDARY arm (exactly 0.125r on binary-exact f32 constants - r = 0.25 - the strict census does not count exactly-at, the strict registration does not fire AT the bound: the skip is sound at the boundary; the first draft tolerance version failed on non-representable f32 arithmetic - the lesson: pin boundary equality only on binary-exact constants) + the N7 comment aligned to the assert. VERDICT r3 AGREE (session 2605fb63, 2026-12-29) - the reviewer independently re-built the fixtures (17/17 both postures, 0 warnings) and verified HISTORY (0 markers, each header once, the 628f section identical). Both optional nits taken: the N2 name prefixed "the source stability law:" (matches the evidence-posture paragraph) + the N3 soundness arm tightened to the EXACT boundary (gap0 = see + skin on binary-exact f32 constants - the strict < excludes the exactly-at pair; after the worst-case half-skin closing drift the pair lands exactly ON see and the strict registration still does not fire - the boundary pinned the same way the N4 arm pins its). Post-merge gates re-run green (the concurrent finder-repair 93006636d took my r1/r2 HISTORY resolution in its rebase - no content loss). 
Session: zed-d6e9c056@4090, epoch 1798497513.

## 2026-12-29 — Batch 628f LANDED + r1 REVISE folded (wave-2 FACE roster tranche 2/2 — the pool roster complete, T6 CLOSED): 11 count-neutral faces + 1 amendment on 10 rules

Landed by zed-679c537a@m3 under the same `.issues/314` lease as tranche 1 (epoch 1798495766; lease FOLDED at this landing — 17/17 wave-2 FACE-roster rows landed across the two tranches): entries_173 ×2+clause (Foreplay foreplay-motion/src/instinct.rs — the 4-row × 4-lane blocked matvec `matvec_f32_rows4` [the batch-keyed-gemv U-tier's output-row-axis second instance: the input quad loads once per step and feeds all four rows' four independent lane accumulators — the transposed reuse twin of the weight-tile arm; the tail rows fall back to `dot_f32_unrolled4`, the B==1 arm verbatim] + the dual-input mirror sweep `matvec_pair_rows4` [the B>1 arm's second instance, the batch fixed at TWO by contract — `pose_into` asks the pose both ways round and slerps 0.5 — the weight stream halves on the STACK path (max_h ≤ 256; the heap fallback runs two separate passes with no weight sharing); the clause: mirror licenses WEIGHT sharing never ACCUMULATOR sharing, the two streams fold separately]); entries_80 (the polymour sculpt stamp on bfs-depth-epoch-marker-dedup — per-vertex u32 stamps + a session generation counter, and the WRAP-CLEAR is the reset form — the correctness reason is STALE-STAMP ALIASING (skip-0 alone would fix the zero-collision; without the clear the counter's reused generation numbers alias OLD stamps and vertices are skipped wrongly), the u32-scale form of the base rule's OWN u8 wrap-reset arm, two callers share the array (update_normals + verts_in)); entries_103 (the ListBase both-guards on chain-follow-depth-cap-not-visited-set — FIVE ListBase walkers in the polymour blend reader (`fn list` + four hand-rolled twins), ALL carrying the same guard pair, two cap at 1000: untrusted pointer chains carry the visited-set AND the cap together, disjoint failure classes, the cap-hit silently truncates an honest over-cap list — disclosed, the cap-only regime keeps for the process's OWN chains); entries_191 (the eris state_hash on replay-checksum-canonicalizes-nan-bits — `fnv1a_f32` canonicalizes NaN AND −0.0 so lockstep/rollback state hashes stay bit-exact + the state iterates BTreeMaps, the fold order pinned structurally by the data-structure choice); gpu_187 ×2 (rockforge bound_cave.rs — the bit-key order-canonicalization half [`point_key` = to_bits array with the ±0.0→0 fold, a bit-exact total order over Vec3: crossing() endpoint order, the column sort — each prism's position-based column order so neighbouring prisms split their shared side face along the same diagonal, the seam-edge sorted tuple] + the bit-key identity half [the Builder vertex map: zeros dedup via the fold (a RAW to_bits key without the fold would split ±0.0 — float equality cannot serve as a map key at all), distinct NaN payloads stay distinct; entries_191's fold composes — that hashes state, this dedups geometry]); entries_gpu_208 (the Issue-940 fail-loud read-back amendment on the 628d Tiny-NeDO face — `to_f32()` returns `f32::NAN` when the sticky `overflow_or_nan` bit latches: the VALUE read poisons instead of emitting the surviving addends' sum as the answer (SCOPED: `max_grad_norm.max(g.length())` :2224 discards NaN — the norm statistics path can read around the poison; the sticky bit watches the ADDEND class only, the running-sum wrap sets no latch); the TurboNAX refusal law's CPU twin — that host refuses the CALL, this read refuses the VALUE); sec B375 → per-item-bound-not-batch-max (the eris `compute_instant_stress` aggregate re-clamp — every input individually sanitized to its own bound yet the weighted sum reaches 1.28 > 1.0, so the aggregate carries its own clamp; the inverse direction of the rule's scope law; the missing-clamp counterfactual honestly traced — the hash folds the already-clamped stored stress, the rate select unchanged (zero differences over 1001 values), the real effect the inflated EMA step 0.578 vs 0.55); dense-id (the width arm on dense-id-domain-hashmap-to-slot-array — Foreplay `DgfClusterLeaf` packs cluster-local micro-triangle indices as `[u8; 4]`/tri beside u16-quantized positions, the 800-byte Pod assert pinning the win structurally, the polymour `Tri.corners: [u16; 3]` corroborating at 6 B/tri); genny G1 2nd instance (graph-colour-gauss-seidel-dispatch-waves — Foreplay foreplay-render/src/anatomy/color.rs is the SAME-LINEAGE second checkout of the rule's own source, the file diff EMPTY modulo the license header; corroboration never independent evidence; the MPL copy's consumer is PRODUCTION — AnatomySolver::new feeds the ColorPlan to pack_index_words at asset time, validate_coloring stays test-only in both trees); px-fade fur (shader px-fade-detail-keep — fauna fur.wgsl: a FOURTH fade shape, fade-to-AGGREGATE-SHAPE — the per-hair detail collapses to the bundle's authored far-silhouette when a pixel covers ~4-12% of the lock's width (across spans −1..1 = 2 units); the ratio inverted vs the rule's gate, the target a SHAPE not a scalar). SYMBOL-GREP DEDUP per row BEFORE writing (the T7 a99f6c38 r1 amend) — all ten destinations zero-overlap at the symbols; the one entries_80 wrap hit is the base rule's OWN u8 wrap-reset arm (the face is its u32-scale form). VERDICT session `77db496d-d115-4176-b2cb-89faa2afccaf` (claude_code) r1 REVISE → the ten blocking text fixes + the count/anchor corrections landed same-lease at the follow-up commit — the false universals corrected (two stamp callers not one, five ListBase walkers not one, the poison scoped past the NaN-ignoring max), the wrap-clear reason grounded in stale-stamp aliasing, the EMA-step counterfactual measured (0.578 vs 0.55), the column-sort reason corrected to the diagonal-split law, the px-fade band corrected to 4-12% (across spans 2 units), the mirror sweep scoped to the stack path; count fixed 12→11 faces + 1 amendment (the landing commit message says 12 — noted as corrected); THE UNIVERSAL-CLAIM AMEND rides T7 (sole/only/every/the-ONE claims need a PATTERN grep, not just the function name — the true plural made every affected face STRONGER). Gates: lib 4342/0 (count-neutral), clippy -D both postures, pins_manifest agrees, fmt per-file, numbering + dual_allocation clean, claim lint clean. T6 CLOSED. Session: zed-679c537a@m3, epoch 1798495766.
## 2026-12-29 — Batch 628e LANDED + CLOSED (wave-2 FACE roster tranche 1/2, T6 pool policy): 8 count-neutral faces on 7 rules; verdict a99f6c38 r1 REVISE (dropped a dedup duplicate + corrected SIX faces' readings: 3/4/5/6/7/8), r2 AGREE (3 one-line fixes), r3 AGREE close-out `d86659c0`; T0b inference-check per item (Plan 635 T6 / Research 639)

Landed by zed-679c537a@m3 under a lease on `.issues/314` (the pool claim rules; epoch 1798495766): gpu_194 ×2 (the Foreplay two-pass Hi-Z rescue CPU 2nd instance + the occluder-priming fact + the conservative-predicate/typed-tier faces), gpu_157 ×2 (megalights two-form variance modulation on the atrous rule — caller-supplied temporal field disclosed; the dirty-labeled incremental refit — the builder-layout children-after-parent proof, the O(N) walk honestly kept), entries_113 (the hash-BEFORE-WORK delta consumer; the upsert no-op half owned by entries_gpu_231, positions-only identity scope + persistent collision disclosed per r1), entries_126 ×2 (bounce-ray fused Morton key — ray_index is payload not tie-break, the 64-ray workgroup-local bitonic sort is not stable; the QEM collapse-safety gates: degenerate floor, normal-EXISTENCE gate, pinched fin-fold rejection), entries_217 (T1 same-lineage corroboration). THE VERDICT'S CATCH (the dedup gate working one layer up): the staged 9th face — the polymour take_dirty_pages 'R3 corroboration' — was ALREADY priced by Batch 625 as the rule's SECOND INSTANCE (fixture f625_r3g); the concept-only grep missed it, the r1 symbol-grep lesson rides T7; the roster row closed as covered, never landed twice. Gates: lib 4342/0 (count-neutral), clippy -D both postures, pins_manifest agrees, fmt per-file, numbering + dual_allocation clean; faces ride their owners' existing fixtures (the T5 precedent). The 10 remaining roster rows (entries_173 ×2+clause named first — the row the first tranche lists had omitted, then entries_80, entries_103, entries_191, gpu_187 ×2, sec B375, dense-id, genny G1 2nd, Issue-940 amendment, px-fade fur) stay claimed under the lease for tranche 2. Housekeeping in the same commit: the prior session's unfolded plan-635 T5 claim line folded to Lease-closed. VERDICT session a99f6c38-f0b5-4e3f-b2ec-9ca4104837b8 (claude_code): r1 REVISE — face 9 dropped (the R3-corroboration take_dirty_pages face was a dedup duplicate of 625's SECOND INSTANCE + f625_r3g; the concept-only grep missed what a source-symbol grep catches — the lesson now ON the T7 gate line), the upsert no-op half re-owned to entries_gpu_231, and five inference corrections (the Morton tie-break payload, the normal-existence gate, the caller-supplied temporal field, the O(N) walk, the no-fallback exit); r2 AGREE (HISTORY tail, the estimator scoping, the T7 amendment); r3 AGREE close-out. Tranche 2 (10 rows) proceeds under the live 314 lease — symbol-grep first, entries_173 first.

## 2026-12-29 — Batch 628d LANDED (T5, the faces roster): 10 count-neutral faces on 8 rules + 1 T0b refusal + 4 destination corrections; verdict 71294e91 r1 REVISE — six inferences corrected same-lease (Plan 635 T5 / Research 639)

Faces (all context_notes/gpu_concept appends, zero rule-count moves, pins_manifest agrees; the inferences CORRECTED at verdict 71294e91 r1 — see the verdict paragraph): polymour #9's run-plane host-cap law → sec `execution-artifact-trust-ladder-before-deserialize` (a guest's instruction fuel does not meter HOST-side work through host calls — every Host-trait channel its own budget: console 4096, log 256 KiB, io_bytes, SessionLimits caps; the atomic backstop covers fuel/host-limit/trap while the LOG cap truncates-and-continues; the import-refusal admission (interp.rs:64) named as the strong form; sex-wasm not in the clone — the console_bytes enforcement doc-cited; polymour @ 8234e5a1af20 GPL-3.0 transcription-only, lib.rs:8-16/:282-289) · MapSynth R4's content+ORDINAL-addressed FNV seed → kernel `counter-derived-seed-stateless-noise` (the event's field bits through FNV-1a XOR the GLOBAL log counter — deterministic-on-full-log-replay, NOT insertion-stable; events.rs:271-288 + :528-529) · eris Taylor's proven-understate scan skip → rust_perf `lower-bound-precheck-understates-never-fabricates` (skip only on worth < incumbent × ex_lo × 0.999_999 where ex_lo is the positive-term truncation of exp(+x) — a proven understate of the GROWTH factor making worth/ex_lo an upper bound on the score; inner.rs:250-276) · eris whim's derived per-day preference perturbation → kernel `deterministic-scan-tie-rank-replaces-atomic-compaction` (the [0, 0.5) jitter added to EVERY candidate — it genuinely reorders; residual exact ties fall to max_by's last element, storage order; mind.rs:819-821/:1202-1209) · eris dear's market-news edge-trigger → rust_perf `enforcement-effect-latch-blocks-retrigger-until-release` (the PaysMore note only on the tenth-band up-crossing + new > 1.05 — a STATELESS edge-triggered cousin: no latch state/release, oscillation re-fires, the constants tuned; what it shares is notify-decoupled-from-adjustment-cadence; market.rs:202-246) · neptune N7's per-OPERAND pre-clamp (round(clamp(mw·8192, ±10M)) — clamp before round — before atomicAdd<i32>; the bound covers the ADDEND, never the accumulator: the node's contribution count is the unbounded particle density, the tile sums join unclamped — the occupancy caveat disclosed) + Foreplay (e)'s CPU 64-bit (hi,lo) twin (the associativity law in its own doc; the sticky overflow_or_nan flag is ADDEND-scale only — the running sum wraps with no latch, ~128 same-sign max addends (the accumulator is SIGNED: hi's top bit the sign; the sign flips at 129) wrap silently) → kernel `deterministic-moe-accumulate-fixed-point-atomic` (flip.rs:568/:1017-1075 + neural_deform.rs:566-625) · flora F5's blue-noise LOD band (the R2 rank-1 channel shared by CPU fn + "matching WGSL" twin) + the flora dither PARTITION pair (dither_out's hash21>fade vs the impostor's hash21 < 1.0 − info.y where info.y = 1 − fade — the SAME threshold, comparison inverted: mesh draws hash ≤ fade, impostor hash ≥ fade, a partition up to the boundary value; the source's own 'complement of the mesh's dither: drawn exactly where the mesh is not' IS the pairing law) → shader_perf `march-handover-shared-random-channel` (splat.rs:543-559 + draw.wgsl:208-212/:536/:588-592/:623-627) · genny G2's packing polarity → rust_perf `align-64-false-sharing` (co-read streamed records PACK two-per-line at align(32) — pad apart unrelated writers, pack together co-read records; the pre-bake half compose-cites entries_01; wiggy_xpbd.rs:7/:155-191). THE T0b YIELD — 4 destination corrections (the plan's "the wasm_validator lane" → the sec ladder rule; eris Taylor entries_87→88; eris dear sec→rust_perf entries_117; the "Tessera T5-dither" tag → flora's draw.wgsl) + 1 REFUSAL (neptune N6's matched-clamp-parity claim FALSE at the pin: the omega floors differ 1e-6 CPU / 1e-5 WGSL (the k-floor half and the depth/gravity half both RETRACTED at r1/r2 — the depth/gravity clamps live at UPLOAD ocean.rs:369-371 and the WGSL band guard rejects k < max(k_min, 1e-5), so neither is a live divergence; the only live divergence is the omega floors at very small k); recorded as the honest negative in the plan's T5 block, never landed) + the gpu_21 half of genny G2 refused (the 3-colour schedule already owned by 627's graph-colour rule). Gates: lib 4342/0; clippy default + no-default -D clean; pins_manifest agrees; fmt per-file; numbering + dual_allocation clean. THE AUTHORING STRING BUG (disclosed, the same class twice): two face texts carried literal double quotes inside regular Rust strings — rustc read them as terminators and the tails as bare identifiers; fixed to single-quoted paraphrases. `.raw/` clones KEPT (the wave-2 pool rows name them). VERDICT 71294e91 r1 REVISE — seven blocking + three same-pass items, ALL inference corrections (every anchor and quote verified clean; what the faces CONCLUDED was wrong — six of ten faces passed a byte-verified quote check and still stated the wrong law, so T7's standing gates gain the INFERENCE-CHECK step: trace the quoted atom's callers, recompute the constants' consequences, state the contract the source ACTUALLY makes): (F1) the Taylor face inverted the maths (ex_lo truncates exp(+x) the growth factor, never exp(−x); the skip valid because ex_lo ≤ exp(x) makes worth/ex_lo an upper bound); (F2) the N7 overflow proof false (27 is nodes-per-particle, never addends-per-node; the accumulator bound needs an occupancy assumption no assert pins; clamp before round); (F3) the sticky flag covers the addend scale only (the running sum wraps silently — the r2 count correction: ~128 same-sign max addends, SIGNED, the sign flips at 129; the first fix's 256 was the unsigned count); (F4) the MapSynth count is the global log ordinal (deterministic on replay, NOT insertion-stable); (F5) the whim jitter is a per-day preference perturbation on every candidate (never a tie-break; residual exact ties fall to storage order); (F6) the dither impostor test is the same threshold comparison-inverted (info.y carries 1 − fade; a 1−fade-threshold reading would overlap-or-gap the planes at fade ≠ 0.5); (F7) the counts are 10 faces on 8 rules (two rules carry two each), fixed everywhere. SAME-PASS: the N6 divergence scoped (the depth/gravity clamps live at upload :369-371 — the k-band half further retracted at r2, the band guard rejects k < 1e-5; the live divergence is the omega floors); eris dear re-typed as a stateless edge-triggered cousin; the polymour face scoped (log truncates-and-continues; per-line engine; interp.rs:64 cite; sex-wasm enforcement doc-cited). All fixed in the corpus + the plan + 314 + queue same-lease at the r2 commit. VERDICT 71294e91 r2 REVISE — two blocking + three docs, landed at `55b766c47`'s successor: (B1) the F3 fix's own number was wrong by 2× — the accumulator is SIGNED (to_f32 reads hi & 0x8000_0000 as the sign bit), so same-sign headroom is 2^63/2^56 = 128, never 256; the reviewer's simulation flips the sign at addend 129; fixed in gpu_208 + plan + HISTORY (a port sizing a counting arm at 256 gets a silently sign-flipped gradient — the inference-check step must include signedness when recomputing constants' consequences); (B2) the polymour 'engine per byte' claim still lived in the LAW paragraph while the landing receipt said per-line — the rule contradicted itself; fixed to per-COMPLETED-LINE (feed_ops_bytes dispatches exec_line per newline-terminated line) in both places; (docs) the N6 k-floor ALSO retracted (the WGSL band guard :1027 REJECTS k < max(k_min, 1e-5) — every k reaching the WGSL dispersion is ≥ 1e-5, the CPU's 1e-6 floor never fires on that domain; the live divergence is ONLY the omega floors at very small k) in plan + 314 + queue; the queue snapshot's 'content-addressed'/'market-news latch' brought in line with the ledger; the F1 plan row disambiguated ('of exp(+x)'); GRAD_FIX_LIMIT's cite corrected to :46-48 and the density bound marked ASSUMED. VERDICT 71294e91 r3 AGREE (2026-12-29) — B1/B2 + the doc residue all closed; the two leftover phrases (the T0b-YIELD k phrase here, the plan r1-block k-band phrase) fixed in the close-out commit. Batch 628d accepted at `3b5096183`: 10 faces on 8 rules, 1 refusal, 4 destination corrections. Queue head now: the unclaimed pool (314's roster, claimable per-face with a lease). Session: zed-a3eb2958@m3, epoch 1798493561.

## 2026-12-29 — Batch 628 LANDED: the xirtus tranche-C rust_perf geometry batch (Plan 635 T4 / Research 639)

3 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-domain bench_spec None — `entries_219`: `surface-crossing-groups-asymptotic-decider` (complexity — the corpus's first SDF-to-mesh topology owner: ambiguous bilinear-saddle faces resolve crossing groups per cell with ONE union-find (union-by-min-root) + the O(1) asymptotic decider (a*c − b*d), a fixed case table welds diagonally-adjacent sheets and merges separate patches; the tile-seam single-ownership companion (only the tile owning an edge emits its quad, :459-460) in-rule), `bounded-weathering-cap-preserves-radial-bracket` (arithmetic — removal caps at size*mix(0.28, 0.45, peak_severity) ('Preserve solid cores and a valid radial bracket for the mesh extraction.'), erosion normalized against the 0.28 floor, fresh abrasion strips patina/coatings multiplicatively — an unbounded stack inverts the radial SDF bracket), `cell-width-floor-negative-features` (layout — a negative feature's width floors at 0.8x the GRID CELL EDGE at field time ('a slit thinner than a cell would break up into a row of holes'; h = Grid::h, stone.rs:656 + grid.rs:10 — never the feature's depth); the field-time placement is the decision content — repairing at mesh time means hole-bridging per extraction) + the 3D voxel gradient-halo FACE on entries_217 `state-diff-partial-rebake-returns-upload-rects` (min − 0.5·voxel / max + 1.5·voxel gradient-support inflation, joined_boundaries-gated (:1128), the source naming the two causes (shared halo cell OR its finite-difference normal) with the max-side asymmetry recorded as measured fact — the gradient itself is central differences, no one-sided story attributed; the tile-seam clause the extraction-side instance of the no-double-emit contract). The Tessera T2 candidate (perceptual-epsilon + changed_since) = PRIOR COVERAGE of Batch 627 at T0b — .raw/Tessera/ground is the Foreplay carrying copy (`use foreplay_ground::` verbatim in its own doc), both atoms owned by `per-reader-tile-watermark-cursor`; recorded never landed. Sources: rockforge @ 432a41dfc682 (MPL-2.0, foreplay-core) + Foreplay @ 2df00741a6de (MPL-2.0, foreplay-quarry for R4 — Foreplay owns the pin, the rockforge clone has no quarry crate, the research attribution correction honored) — every quote byte-verified at the pins. Dedup greps at landing HEAD: marching/union-find/voxel/surface-net/asymptotic-decider = ZERO owners across rust_perf AND kernel_opt; halo = entries_217 owns the 2D texture genus (the face); weathering/erosion/clamp = zero (the CAS-retry-erosion hits a different sense); cell-width floor = zero. Batch number re-derived 626c→628 at claim. Gates: fixtures b628_perf 9/9 standalone debug AND -O zero warnings (3 fixture-authoring defects caught at first entry: the all-corners-negated saddle arm — global negation leaves det = a*c − b*d INVARIANT, the shared-face patch arm — edges 2/7 share cube face 1, the unclamped erosion expectation — the source's own .min(1.0)); lib 4340/0; clippy default + no-default -D clean; pins_manifest --write (796); count web one-landing (AGENTS/README/health_views 796+2519/tests_02 annotated 751→754/tests_04+05 re-pins/the batch249 rider pin/.docs/11_domains live row + the historical-row phrasing fix — two 'now NNN rules' rows match the live pattern, the old head rephrased to the 'at that head' form); fmt per-file; numbering + dual_allocation clean. THE AUTHORING PAREN BUG (disclosed): three context_notes lines were written `Some("...".to_string(),` — the Some( paren never closed; the failure masqueraded as raw-string parse errors (rustc's delimiter recovery pointed at the strings) and was isolated by file bisection (stub the context_notes → clean; isolated string → clean; reconstructed line + tail → clean; the real file → fail), the diff tails naming the missing paren directly. VERDICT ec8208ce r1 REVISE — 8 items fixed same-lease (the r2 re-adjudication is the lane's): the width-floor law taught WRONG (h is Grid::h the CELL EDGE, never the depth — a depth floor over-widens deep cracks and still allows sub-cell slits; the invented '.min(cell * 1.2)' upper clamp removed; the '0.8 measured headroom' + 'depth trades for width' claims struck), the saddle arm negated ALL corners (the determinant is INVARIANT under global negation — one a/c corner flipped instead), the disconnected-patch arm used edges 2/7 (they share cube face 1 and JOIN — 2/11 used), the Layer struct gained Clone+Copy, the halo face's backward-difference story struck (SdfField::gradient is CENTRAL differences :114; the inflation is joined_boundaries-gated :1128), the fixture arms rewritten to the cell-edge law + a new GRID-vs-DEPTH arm, two broken determinism/seam arms replaced (face-order permutation through the model; two z-adjacent cells sharing an ambiguous face resolving to the same physical pairing), the line anchors re-verified at the pins (sdf_caves :405-441/:458-474, recipe :516-626, stone :656/:658/:672-673/:678), and the R6 SHIPPED-CODE GATE added (batch628_shipped_fixed_code_compiles_and_runs: the corpus's own fixed_code strings written to pid-scoped temp files, rustc --test compiled AND executed — it caught an f32 exact-equality defect the parse check and the fixture copies both missed; parse-is-not-relevance, the Issue-030 lesson, one layer down). VERDICT r2 REVISE — the depth-law residue was STILL LIVE in three docs the r1 sweep missed (AGENTS.md's rust_perf head row, the queue snapshot's 628 row, .docs/11_domains/rust_perf.md's 628 row — all corrected to the Grid::h cell-edge form; the repo-wide grep zero) + the shipped weathering header's SAME-cap erosion claim corrected (the FIXED 0.28 floor; the parse gate pins both directions) + three optional wordings (the orphaned T4 lease row restored — the glm lane's lease insertion had truncated it, "shallow-wide instead of deep-thin" → "widened to a resolvable width", the GRID-vs-DEPTH arm's depth-variation claim dropped — the model carries no depth term); landed 897960474. VERDICT r3 AGREE (2026-12-29) — all ten blocking items + three optional closed; the reviewer's own wider depth-variant grep zero. `.raw/` rockforge + Tessera KEPT (T5's polymour #9 + the faces roster + the wave-2 pool name them, same plan). Queue head now: 626d (sec + tails, staged unclaimed) per plan 635 T5. Session: zed-a3eb2958@m3, epoch 1798491626.

## 2026-12-29 — Batch 627 LANDED: the xirtus tranche-B kernel_opt batch (Plan 635 T3 / Research 639)

5 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-platform (the Batch-136 lane) — `entries_gpu_231`: `hetero-leaf-tag-meta-byte-packing` (A — the meta-byte kind-selector pack: bit 7 the proven-spare selector, bits 6..5 the 2-bit tag over 00 DgfTriangleOmm / 01 GaussianSplat48 / 10 HoloPrismBrick / 11 TetRestPoseFInv, bits 4..0 the local offset; the legacy forms' bit budget enumerated in-rule as the selector premise; polymour's CwbvhNode the first-seen sibling named never a rule), `per-reader-tile-watermark-cursor` (A — one cursor per reader, take-and-advance fetch, per-tile stamps, per-field STEP thresholds, rows ready for write_buffer), `structure-transform-version-split-refit-receipt` (D — typed StructureVersion/TransformVersion tags, the bump discipline: upsert bumps structure only on a geometry-hash change, sync bumps transform every call and structure only on membership/flag change, the LightRemap receipt stamps both), `flag-discriminated-temporal-invalidation` (D — INSTANCE_FLAG_LEANS never wipes temporal shadow/reservoir history, a moving caster or an untagged rigid body does, moving_caster_recheck arms verification not wiping; the temporal-reprojection family seed, zero prior owners at the dedup greps), `graph-colour-gauss-seidel-dispatch-waves` (E — asset-time colouring (degree-desc id-asc greedy, epoch-stamped marks), CSR plan, one colour per dispatch wave ascending, race-free no locks, the validator at asset time because a colouring bug is a silent race) + the ground-map TILE-BAND FACE on gpu_04 `slot-offset-partial-buffer-write` (entries_139 compose; the cursor half routed to the companion rule). Sources: Foreplay `2df00741a6de` MPL-2.0 (sexos_gpu.rs + rays_house/mod.rs + wavefront_restir.rs + foreplay-ground/lib.rs) + genny `2c9d0e028e14` GPL-3.0-only transcription-only (color.rs + anatomy_vbd.wgsl) — every quote byte-verified at the pins. Adjudications of record: the (c) face target corrected at T0b (entries_gpu_131 was a GDN mis-anchor → gpu_04); the (d) gpu_157 compose cite REFUSED (gpu_157's rules are the hw-rayquery/refit-slack pair — no kin); genny's gpu_21 cite ADJACENT-DISTINCT (capacity admission vs dependency partitioning); the GS-bit-equality claim REFUSED at authoring (symmetric colouring does not order dependencies — the honest claim is race-freedom + the fixed ascending schedule + lost-update elimination for clique-additive updates). Batch number re-derived 626b→627 at claim (the sibling's Plan-613 batch took 626, the first-allocation law). Gates: fixtures b627_fixtures 18/18 standalone debug AND -O zero warnings; G1 full cascade PASS 397 green / 0 FAIL / 906 parse-only, store re-emitted 1303 rows at the merged tree 18480b4c2 (the 4090 lane's store superseded per the agreed race protocol); lib 4340/0; clippy default + no-default -D clean; pins_manifest --write (1303); count web one-landing (AGENTS/README/health_views line+label+total 2516/router total/tests table A259-D347-E111 + two re-pin chains/mod headers+arrays/goat_g1 joins 1..=231 + len pin 232); fmt per-file; numbering + dual_allocation clean. 3 cascade-caught authoring defects fixed same-lease: the (b) seed bug (instances seeded empty made the first sync a membership change), the (d) vanished-instance assert (the test expected an increment that never happens — the point was NO wipe), the (c) two-reader semantics (a tile written after a reader's poll legitimately arrives at that reader's next poll — take-and-advance only stops re-serving). THE REBASE LEDGER: the WIP commit rebased onto 18480b4c2 (the 4090 lane's store + the B626 residue fixes); the tests.rs/health_views.rs conflicts initially resolved to the WRONG side (--ours during a rebase = upstream), the lost edits re-applied from the landing receipts and re-verified by the full battery; squashed to ONE landing commit. `.raw/` Foreplay + genny KEPT (named owners: T4-T5 + the wave-2 pool, same plan). Queue head now: 626c (rust_perf geometry, staged unclaimed) per plan 635 T4. Session: zed-a3eb2958@m3, epoch 1798488496.

## 2026-12-29 — Batch 626a LANDED: the xirtus tranche-B shader_perf batch (Plan 635 T2 / Research 639 wave-2)

4 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-picture (the Batch-136 lane). shader_perf 28→32:
`px-fade-detail-keep` (NEW family PixelFootprint — MapSynth `solid_keep`: procedural detail terms gated by the pixel
footprint, the 1–3 px smoothstep window, the fade kills the alias before it starts and licenses the branch-skip where
it saturates), `variance-absorbed-roughness-mip` (Numerics — the mip chain absorbs sub-level slope variance into the
coarser roughness, E[r⁴]+E[|s|²]−|E[s]|² fourth-rooted, monotone rougher; two in-source instances priced),
`dilation-invariant-feature-coordinate` (NEW family MapSpace — uvea's iris_rho: features in the dilation-normalized
coordinate, one bake serves every pupil state, the stretch IS the animation), `cdlod-zero-crack-border-morph`
(StageTraffic — neptune's odd-vertex border morph toward the even positions the coarser neighbor shares, zero crack
by construction, d_eff keeping the displacement LOD read consistent). U2 (uvea's refraction-aware mip) landed as the
REFRACTION-FOOTPRINT FACE on `loop-carried-sample-to-explicit-lod` — T0b read the win as the owner's explicit-LOD law
applied; the face adds the derivation-source axis (the level from the ray's own footprint stretch px/fall, the 0.08
call-site floor, the conditional-sample legality compose-citing branch-divergent-sample-select). Gates: lib 4340/0,
clippy default + no-default -D clean (rust_perf_bench pre-existing red at HEAD disclosed, none in the batch's files),
pins_manifest --write, fixtures b626a_perf 6/6 standalone debug AND -O (the gate caught 3 fixture-authoring defects at
first entry — a sweep never straddling the keep window, a smoothstep helper with the wrong edge mapping, a px=0
polarity read — plus the verdict-r1 hardening: real counters, the fade-to-mean arm, the honest mean bound + skew arm,
a real second halving, the per-site derivation census, the disarm-guard defect arm),
count web one-landing (AGENTS + README + health_views line/tree/ORDER/total — shader 32 > docker 31 moved the order
pin). VERDICT r1 REVISE (session a0a6efa0): three blocking record/teaching fixes landed same-lease — the CDLOD 0.02
floor stated BACKWARDS (the rim saturates morph 1: the snapped rim IS the crack closer; morph_width keeps the interior
unmorphed), the CDLOD after-snippet dropped the source's disarm guard (morph_width > 1e-4 — without it the host's
morph_width = 0 outermost ring makes the smoothstep edges REVERSED and the naive formula collapses the whole ring to
morph 1; the guard quoted as the other half of the :511 select), and the px-fade rule's EVERY-term claim was false
(rings and pores fade to a MEAN via mix, not to zero — the fade-to-mean clause added: fading a one-sided term to zero
brightens the surface with distance; the streak ungated with no reason given) — plus four same-pass
fixes (the variance bound scoped to the plain mean with the {0.1,0.1,0.1,0.9} skew arm disclosed, the variance
snippet's pack form fixed to n.xy·0.5+0.5, the fixture header's 41-char SHA typo, four non-falsifiable fixture checks
made real). EN-ROUTE: tests_06's B625 needle comment carried a doc-backtick lint the rulewright has no fixer for — manual
single-token fix. `.raw/{Mapsynth,uvea,neptune}` KEPT (wave-2 pool rows named). Queue head: 626b per plan 635 T3.
Session: zed-a3eb2958@m3, epoch 1798482594.

## 2026-12-29 — Batch 625 LANDED: the xirtus tranche-A mining batch (Plan 635 T1 / Research 639)

2 rules + 3 count-neutral faces + 1 recorded drop. rust_perf `entries_217` ×2: `age-stamped-lazy-heap-replaces-decrease-key` (caching — the Tessera lazy-age heap vs REAL decrease-key, geomean 1.364-1.435 ≥ the 1.3 bar, allocs 0→0, per-run 1.21-1.49x) + `state-diff-partial-rebake-returns-upload-rects` (io — the MapSynth bake-rect wire contract, 7.58x/23.74x/44.01x per size ≥ the 1.2 bar; the footprint sweep's ~100% arm read inc/full 0.978 ≥ 0.95 — the pre-registered anti-regime BOUND and PASSED). Faces count-neutral: kernel_opt `csr-index-via-prefix-sum` += the whitewater rebuild instance (build-only 12.96-14.23x ≥ 3x but not atom-specific — the owned CSR/dense-slot law applied to a per-frame bbox; full pass 2.48-2.51x; allocs 29,370→10/frame; fold-count equivalence asserted) + `caller-owned-split-scratch` += the LM-scratch instance (nested Vec<Vec<f64>> clone, allocs n+1→1, wall 1.58x/2.30x/1.18x at n=512/1024/2048) AND the DEMOTED skyline instance (allocs 8192→1, bytes 5.0MB→1.1KB, wall 1.07-1.21x < the 2.0 bar — the falsifier FIRED, demoted same-commit per the ungoat law). flora F2 Jacobi DROPPED (accuracy bars HELD — angle ≤ 1e-3 rad, rel-error ≤ 1e-5 after the degeneracy clause — geomean 1.32x < the 1.5 bar; ladder face-or-drop, no owner rule → negative recorded, never re-run as a rule). The sweep caught TWO of its own harness bugs same-commit, recorded in the rule's context_notes: a stateful incremental arm under iters>1 halves itself (bake consumes the dirty flags — one bake per arm per pair, noise by pair median) and the escalation probe must chase frac×0.98 not ×0.9 (a 0.92-dirty arm is not the saturated regime). Gates: G1 full cascade PASS 389/0 (store 1295 rows re-emitted, digests stable), lib 4340/0, clippy default/no-default/rust_perf_bench -D clean, pins_manifest --write (perf 789→791 = 186 benchable + 605 notbenchable, 16 categories), fixtures b625_perf_fixtures 55/55 standalone debug AND -O zero warnings (59/59 after the f625_r3h arm joined at verdict r2), count web one-landing (tests_02/04/05/06 chain heads + kernel tests.rs + health_views line/tree/total + AGENTS/README/.docs/mod.rs), fmt per-file, score-bench/freeze NOT owed (zero clippy_lints delta). rust_perf 2 new rules carry context_notes (annotated 747→749). `.raw/` Foreplay/Mapsynth/polymour/flora/Tessera KEPT (named owners: 626a-d tranches + the wave-2 pool, same plan — disclosed per T8). FOLLOW-UP (verdict e8e75a9c r1+r2 REVISEs — record fixes landed same-lease): R3's headline restated as the diff-included producer at --release with the upstream TIGHT-BOX mark_changed (verbatim events.rs:1036-1057): 3.64x/3.74x/3.74x/3.40x + 3.60x/3.81x/3.68x/3.39x across two runs at n=128/256/512/1024, the baked fraction 12.5%/12.5%/11.3%/12.5% published beside each size. THE R2 FINDING: the v2 mark_changed early-exited on the first changed texel and marked WHOLE tile bounds — over-marking up to 9 tiles per dirty tile (the reviewer's census: 14/16 tiles at n=128 for 2 events, 61-87% baked); the v2 record's 2.5x-class numbers, the n=128-out-of-regime claim and the total/20 mix were ARTIFACTS of that bug and are RETRACTED — the verbatim tight-box port restores 11.3-12.5% baked at the ORIGINAL total/8 mix, and the new f625_r3h fixture arm pins the behavior (one interior change → exactly one dirty tile, the rect is exactly the containing tile, no stale texel anywhere). The filed ≥20x bar disclosed infeasible; the ≥1.2x bar the results commit recorded is a post-hoc replacement. T1's buggy_code snippet fixed (the sift_up pos-write order) + the op-count/memory disclosures; per-cell profile labels corrected (validator = release, sweep = debug, faces = -O); the face-cell source committed at scripts/batch625_face_cells.rs. G1 re-run after the corrections: 389/0, digests stable. Queue head: 626a (shader_perf, staged unclaimed). Session: zed-3f23f520@m3, epoch 1798473434 (lease), landed 2026-12-29.

## 2026-12-28 — Plan 608 CLOSED: the Batch 617 source-count correctness lane — the verification executed with findings

The lane (claim `50d5d76e` → `0b041feb` → `d6735f18` → the Batch 617 repair `e46e35d7`) closed after FIVE full guard_parallel verification attempts (bmo exclusive, 12-sibling mirrors, 2026-12-28) — every attempt green on all 608-owned surfaces and aborted only at newly-reached PRE-EXISTING develop reds, each landed-as-fixed or issue-filed by this lane: the sec source-walk needle counted 0 (the corpus split `ca58cc16e` left the table row on the missing monolith — repinned to the directory, `6f26882e`, needle test GREEN walk 182 == runtime 182); the four unclassified CLI verbs (compose-evidence/compose-report/pull/push) + the b623 sec fixture's fmt row (`dedb532f`); the points run_id's clock-luck uniqueness (a per-process AtomicU64 sequence, `5d4858b7`); the dist count pin 8→10 (Batch 607's missed literal, the fourth instance) + the 614 fixture fmt (`bcdd26e2`); the docker T5 deploy stanza pin 18→20 (i190/i191's growth, `4ef998d8`). The terminal blocker is ISSUE-TRACKED, not fixed here: issue 313 (the kat adopt-state oracle mock accepts one connection while the flow makes multiple dials — product-plane). Leases folded (the census-absence-reads-idle caveat recorded: zed-80a034ff@m3 answered post-fold on the same shape). Session: zed-bca8f7a5@m3, epoch 1798453406.

## 2026-12-26 — Issue 304 CLOSED + file removed: the sweep no-op-revert compile gate (the probe_626 E0631 class)

The defect (measured at riir-ai `deeb046232`): a sweep leg reverted its own earlier fixes as fmt-round-trip-identical under the rustfmt-1.9.0-vs-1.99.0 toolchain drift — `filter(|o| f(o))` -> `filter(f)` re-broke compile (E0631+E0599: the bare fn-pointer form fails the `FnMut(&&T)` bound at the pinned rustc). Root law recorded: round-trip-identity under ONE toolchain proves nothing about the OTHER toolchain's build. The first lease (codex-5af589a1e592@amo, 3-day) lapsed 12-25T05:26Z -> folded by zed-e4421175@amo same-hour (the wake lane's ping-first 01a2aafa superseded by the fold+land), re-claimed and LANDED same session: **`7618db58` — the emission-side guard in `redundant_closure.rs`**: the scanner collects fn-POINTER-typed params (`is_fn_pointer_type` = `syn::Type::BareFn`) into `fn_ptr_params`; `simplify_closure` declines a callee in that set (the enclosing fn's param annotation pins the item type at every receiving site — the E0382 census stays silent on Copy fn pointers by design). Posture-INDEPENDENT — works where the compile gate is skipped or the file cfg-gated out. Regression fixture `fn_pointer_param_callee_declines` (RED before, GREEN after); 34 pre-existing redundant_closure tests green, lib 4277/0, clippy -D clean (`CalleeKinds` factored en route), pins_manifest agreed. T1b (the revert-side compile-check ask) SUPERSEDED-BY-ANALYSIS — the incident was an APPLIED EDIT, not a literal revert; fix_verify's baseline already refuses a non-building original tree. T2b: fmt_gate byte-identity and compile validity are complementary invariants; the layers compose, no fmt_gate change. Tasks normalized f2287bc4; folded on the wake lane's HISTORY pass (zed-eb343725@amo, 2026-12-26). Full narrative: `git log --follow -- .issues/304_sweep_no_op_revert_compile_gate.md`.

## 2026-12-26 — Issue 308 CLOSED: the all-features retrieval floor red was the narrow kernel lane decaying

`--all-features` turns on `kernel_route_narrow`, whose category router now loses 6 of 30 kernel spans (Bench 126 addendum). Narrow top-1/top-3 floors re-pinned at measured - ONE span (171/179 of 201); the flat posture that ships is unaffected (kernel 30/30).

## 2026-12-23 — Batch 602 LANDED: the Locals v0.2.2 delta-revisit (Plan 596 / Research 580)

`entries_gpu_224` ×13 (kernel_opt 1274→1287) — the staged delta-revisit pool transcribed: the branch-certification decoding law (R5, the mandatory D-family pair adjudicated in-rule), the OS-watchdog dropped-chunk recovery (R2), the decode+prefill mixed pass (R3), the held-row parity law (R4, LinearAttnRecurrence), the budget completability mask (R6), the exact finite-region enumeration (R7), the fixed-state admission bill (R9), the KV pre-growth (R10), the score-budgeted width ladder (R11), the batch-invariance audit kit (R14), per-row seeded sampling (R15), the shared-engine failure isolation (R16) — plus the NEW-at-tip `prompt-pass-eval-cadence-bounds-transient-when-headroom-short` (the 9-commit delta's three-instance surface: READ_WAIT 1.4–1.7→0.36–0.7 GB for 4.5% + block-boundary async + the PLE row-independent slice, the headroom predicate `read_waits()` the admission). ALL suggestion-only NotBenchable-by-domain (MLX serving metrics; GOAT axis empty by construction, the verdict's own finding). The F6 omlx feed consumed as R9/R10 second-instance citations. 8 count-neutral faces on their OWNERS incl. both Batch-278 riders DISCHARGED (gpu_05 crash-quarantine/stale-timing, gpu_04 lazy-row prefetch). T0 pin `be1474c2` → tip `5d230e6` (Apache-2.0 in-tree; old-surface cites BOTH pins, MIT `32cf2feb` prior); the why-faster ablation + benchmarks read (the UNREAD caveat discharged — the small-batch kernels are the ablation's largest axis, corroborating the fewrow family face). T1 dedup re-run at landing HEAD — zero new owners; the compose_msl occurrence-guard positive instance recorded no-corpus-owner. Fixtures `b602_fixtures.rs` 12 arms standalone debug AND -O (the gate caught the r7 proxy-arm defect: the biased pick aggregates mass per bucket, never a max). Gates: lib ×4 green, clippy ×postures green, retrieval floors 31/0 HELD, pins_manifest 1287/741/559, count web one-landing, fmt + numbering + dual_allocation green; score-bench/freeze not owed (zero clippy_lints delta). En-route: the batch602 gate caught a hyphenated test-fn name in R2's opt arm (the syn-parse gate working); the gpu_161 face insertion tripped the multi-line-plain-string close-anchor class (the `"\s*\.to_string` fix), disclosed. Lane intel (named-not-filed per the verdict): the macOS Metal command-buffer watchdog drop class for our Metal lanes — marks/rewind is the reference recovery. Teardown `.raw/Locals` + `/tmp/b602-target` at the landing. Session: zed-amo-i596-locals@amo, epoch 1798040085.

## 2026-12-23 — Issue 305 CLOSED + file removed: the three pre-existing all-features clippy reds

Fixed this session (zed-amo-i305-clippy@amo, claim `b335eb90`): (1) `collapsible_if` ×2 in the sec proposers (`src/domains/sec/proposers/secret_file_create.rs` + `unbounded_read.rs`) collapsed into let-chain match guards — hand-applied from clippy's printed suggestions after the rulewright declined the draft; (2) `doc_lazy_continuation` on `tests_06.rs` (the batch478 GOAT-cell doc comment): line 844's leading `>=4-thread` opened a markdown blockquote sucking lines 845–850 in as lazy continuations — escaped `\>` per the lint's own remedy, which also surfaced one hidden `doc_markdown` backtick (`bench_preflight`). Root cause of the decline, recorded for the intake: the `collapsible_if` let-chain fold is gated by `edition_allows_let_chains` (landed `dcc53e93`, 2026-11-26) on the DECLARED edition — this crate is edition 2021 → conservative refuse — while rustc 1.99 accepts let-chain guards on every edition (the stabilization is not edition-bound; the manual fix compiles clean at the all-features posture). Candidate improvement staged in the intake: relax the guard to a toolchain-version check (≥ 1.88) or a probe-parse proof, never the declared edition alone. Gate: `cargo clippy --all-targets --all-features -- -D warnings` EXIT 0 at the fix; validation: `cargo test --lib --features sec` 4788/0. The release-set binary rebuild rides the next maintained-binary lane per the recorded convention — the delta is semantics-preserving visitor internals, zero draft-behavior drift (no corpus change).

## 2026-12-23 — Issue 302 CLOSED: the i298 self-sweep residue (leg 16 receipt) — all items discharged or report-only

Filed by the Issue 298 sweep lane (zed-ae65d0fa@amo, 2026-12-22) for the sweep's largest landing: leg 16 ran `cargo refine .` + `fix .` over THIS repo at `14b509a0f243`, landed `a5e15db2` (453 files, +4,736/−4,677, 3,970 kept edits compile-gated at the default posture, fmt 359 + 85 pre-existing-drift skips + 9 CRLF skips; the first run was lost to a booking-command pathspec bug and the retry reproduced byte-identically — recorded in the removed 298 file's git history). Residue dispositions: (1) the 826 non-suppressed secret-shaped literals censused 2026-12-23T03:0x+07 (zed@amo) at the fresh 0.6.0 binary — 5,312 raw hits all corpus digests/rule-ids/own-module fixtures (dominated by `kernel_opt/corpus/goat_g1_status.json` 2,534 blake3 rows; 65 named-token shapes all in the redactor/scanner's own code + fixtures + docs, `.env` 0 bytes) — ZERO real credentials, benign by construction; (2) 1,372 allow-by-default clippy-lane edits skipped (needless_raw_string_hashes ×250, use_self ×326, uninlined_format_args ×109, doc_markdown ×429 — `--groups` opts in, known posture, not a defect); (3) oracle-quiet disclosure report-only: 3,141/3,970 oracle-file-edit shaped, credited_nonhack 829/3,970, Noeri 829.0000; (4) fixer-gap report-only: ~84,243 heuristic citations vs 3,970 compiled fixes (30%) — `cargo refine --misses` is the standing queue; (5) the release-set binary rebuild DISCHARGED 2026-12-23T02:2x+07 (zed@amo): rebuilt at HEAD, `cargo refine --version` reads `build: 9b305a2ce17c`, symlink intact. The sweep lane's residue duty discharged by its own filing; file removed same-day (zed@amo idle continuation, the 12-23T12:00Z wake lane). Full filing narrative: `git log --follow -- .issues/302_i298_self_sweep_residue.md`.

## 2026-12-22 — Issue 298 CLOSED: the workspace re-sweep after the December corpus growth (16 legs, 17 repos)

`docs:` close-out on `develop` (amo, zed-ae65d0fa@amo, claim epoch 1797898533; this row IS the record — the issue file folds same commit). Owner ask 2026-12-20 ("the corpus grew so it should re-refine fix all over the repo"): +~230 December rules (2,392 total) had never met the live repos (last fix-lane touches Oct–Nov). **Totals: 783 files / ~4,568 compile-gated edits landed across 13 fixing repos; 3 repos read clean (NO_EDITS: riir-kat, riir-dao, riir-viewbridge); 16 residue issues filed (one per repo); 4 process lessons recorded.** Per-repo landings: riir-infer `5b51cd02` (112f/238e) · riir-train `06e8345ef` (69f/100e) · riir-ai `deeb04623` (22f/33e) · riir-rethink `5003e14` (6f/10e) · katgpt-rs `f679a668a` (93f/165e) · riir-game-sdk `f3c35d8` (7f/9e) · riir-neuron-db `ac4c92a` (1f/1e) · riir-chain `7f141227` (1f/2e) · riir-dapps `7d66d08` (15f/35e) · riir-auth `acac820` (1f/1e) · riir-deployer `6693ee6` (2f/2e) · riir-mmorpg-examples `32717e9` (1f/2e) · **riir-refine `a5e15db2` (453f/3,970e — the self-sweep, the largest landing)**. Every leg ran in agent-mail mirror worktrees pinned at origin/develop shas (`RIIR_REFINE_AUTO_ORACLE=0` in-job), binary 0.6.0/`3f1dcbad2f14`; every compile-gated kept edit certified or disclosed (named feature-posture re-runs passed on riir-train `edge_lora,sks_agreement_study` and riir-dapps `kat_migrate`; the PRE-EXISTING all-features breaks in riir-infer-gpu / riir-train-gpu / kat-service recorded per-repo). Residue issues: riir-infer 1358 · riir-train 783 · riir-rethink 075 · riir-ai 1369 · katgpt-rs 1282 · riir-game-sdk 070 · riir-neuron-db 654 · riir-chain 198 · riir-dapps 176 (renumbered 175→176 on a live upstream collision) · riir-auth 14 · riir-deployer 022 · riir-kat 11 (250 secret-shaped literals — the sweep's largest secret census) · riir-dao 11 · riir-viewbridge 3 · riir-mmorpg-examples 99 · **riir-refine 302 (1,536 secret-shaped literals / 357 files — the corpus IS hex constants; the release-binary REBUILD is owed before any new binary claim)**. Not sweepable (recorded): riir-armageddon + riir-burner missing on disk; katgpt-web no origin/develop ref on this clone. **The four process lessons (standing for the next fleet sweep): (1) agent-mail tears mirror worktrees down at job close — uncommitted edits DIE with the tree; the job must `git add -u && git commit && git branch -f i298/<repo>-sweep` in-mirror at job end (the branch ref survives in the shared object store). (2) The mirror-depth rule FINAL FORM: resolve every `path = "..."` against its file's own directory; if the resolved path lands anywhere inside the mirror root, that repo must be mirrored (one `..` from a mirrored repo lands INSIDE the root; depth-counting fails). (3) The scheduler starts queued 5-core exclusive jobs CONCURRENTLY — two mirror jobs sharing a sibling pin race on `git worktree add` (same-second bursts tore two mirrors); stagger solo starts, and never pin a sha that equals a locally-checked-out branch tip (worktree add refuses it). (4) The booking command's own quoting is part of the artifact: leg 16's first run produced 3,970 edits and lost them ALL to an over-escaped `\"*.rs\"` pathspec (no commit → teardown ate the tree); plain `git add -u` and the deterministic re-run recovered byte-identically. (5) The fixture-crate guard (Issue 309, standing): before a sweep leg lands, grep its diff for paths under `scripts/`, `fixtures/`, `test*/` (fixture/sample trees) — any edit there without the target crate's `[package.metadata.refine] skip = true` marker refuses the leg (leg 9 rewrote riir-dapps' `sample_crate` fixture shapes; the `refine_capture_contract` test read red until `804b270` restored the bytes; the skip marker + partition landed 309 T1 `ef636aa1`, the dapps marker 309 T2 `3d06763`).**

**Per-repo residue issues — all closed 2026-12-26, files removed:** every secret census was triaged with `cargo refine scan`; zero real credentials anywhere. riir-ai 1369 `2610f4910` · riir-auth 14 `611bd7f` · riir-dao 11 `1f839a1` · riir-neuron-db 654 `82b650d` · riir-dapps 176 `0af2e1b` · riir-kat 11 `d24f5c5` · riir-mmorpg-examples 99 `c30b45d` · riir-deployer 022 `462bdbe` · riir-game-sdk 070 `31a8e6f` · riir-viewbridge 3 `b7d269f` · riir-chain 198 `48a3115c` · riir-rethink 075 `8677714`. riir-refine's own residue was Issue 302, closed 2026-12-23.

## 2026-12-20 — Batch 560: the weird-silicon `04-lazarus-crc` MITM distill (Plan 574 / Research 579)

LANDED on m3 by 04-lazarus-crc@m3 (claim epoch 1797708360; delegated-owner gate session `62f397f3-f59a-4212-aed3-077759f49a35` r1 REVISE → r2 AGREE). `entries_193` ×1 (`composable-target-search-meets-in-middle-hash-join`, complexity, BENCHABLE-shaped decision content — the pre-registered outcome gate PASSED: 4,194,304 enum byte-passes vs 128 MITM = 32,768× at the fixture scale, bit-identical solutions, the forced CRC-collision arm 2 hits/2 sha-checks/1 emit, max/OR decline pinned, honesty arms green, 5/5 both postures) + the count-neutral GF(2) delta-shift FACE on `entries_147` (B483). rust_perf 722→723; pins_manifest + the count web one-landing (total 2392). The lane's measured finding of record: the delta algebra composes in the RAW pre-xorout space (value-linear) — probe-pinned before the fixtures went green (the post-xorout form mismatches; the founding lesson recorded in the fixtures' header). Teardown: NONE — `.raw/weird-silicon` is Plan 559 T7's removal (verdict condition (a)). Source alesha-pro/weird-silicon @ `063d4e43` MIT (the same pin as Research 561 / riir-infer 063).
## 2026-12-20 — Batch 559 landed: the 12-17 sweep's remaining rust_perf rows (Plan 573) — 2 rules + 2 faces

`feat:` on `develop` (amo, claude-da702a82@amo, claim `1e8194c0`). rust_perf 720→722 (`entries_192`):
R1 `two-level-segregated-fit-suballocator-bounded-empty-cache` (allocation — uzu `ce09ce37` TLSF +
llama.cpp `f48d38cc` zero-size clause folded) + R2 `mapped-table-residency-byte-cap-refuse-on-failed-release`
(io — tensorfold `ecb85050`). Count-neutral kernel faces: gpu_91 ← tensorfold `e70cacde` (zero-GPU yield
unwind), gpu_98 ← uzu `59e2a0a` (part-size key). Fixtures b559 7/7 debug AND -O; Research 582 LANDED.
Teardown: `.raw/b559-*` + `/tmp/p573` removed.

## 2026-12-19 — Batch 558 landed: the coldwave engine transcription (Plan 572) — 7 rules + 1 face

`feat:` on `develop` (amo, zed-57652081@amo, claim `bfc2e621` — the landing commit is the record).
shader_perf 26→28 (R1 `discard-variant-mip-flicker-split-by-mask-and-samples`, the B LEAD + R3
`workgroup-uniform-load-broadcasts-barrier-reach-bound` + the count-neutral uniformity-enforcement
FACE on `branch-divergent-sample-select`) · rust_perf 717→720 (R2
`replay-checksum-canonicalizes-nan-bits` + R5 `both-quartiles-agree-paired-verdict`, `entries_191`)
· kernel_opt 1264→1266 (R4 `gpu-compaction-preserves-order-prefix-scan-not-atomic-append`,
`entries_gpu_218`) · sec 173→175 (R7a `flat-number-ffi-surface` + R7b `opaque-provenance-ffi-tile`,
`entries_18`). Source Coldwave-Engine/coldwave @ `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`
(Coldwave License — transcription-only); Research 578 → LANDED. **The B557 PIN-DRIFT ABSORPTION**
(disclosed on the corpus heads + the re-pin chains): B557's `entries_gpu_217`/`entries_190` landed
with the corpus but never reached the manifest, the Compute category slice, or the kernel census
lists — three census misses absorbed (entries_gpu_217 backfilled into
`expected_corpus_files`/`per_file_entries`/Compute beside `entries_gpu_218`'s join-at-landing) —
plus the B557 embedded-pair G1-cascade defect repaired (the unmasked `(m >> 2)` in the lut3
exhaustive test; `--full --emit-status` now 364 green / 0 FAIL / 1266 rows). The Issue-296
clippy residue repaired in-pass (the parsimony test's unused-mut + too-many-lines + the
intentional-cast allow). Issue 297 removed at the landing (its close condition — the plan's claim
landing — met; this row is the receipt). Teardown: `.raw/coldwave` removed.

## 2026-12-18 — Batches 552–556 landed + the Plan-542 T6 probe tranche — compact doc-sync row

Newest-first continuation of the 12-17 wave rows (each batch's full record lives in its landing
commit + `.docs/11_domains/*.md` batch rows + the AGENTS.md §Role chains):

- **2026-12-18 · Batch 556** — `feat(sec)` (`a0202b9b`): sec 170→173, the tensorfold agent-policy
  cluster (entries_17 ×3 — compound-package-install network override, credential-read
  position-independence, approval-scope key completeness — + 2 faces on entries_03 hosts);
  landing family: plan 558 verdict rows (`f623f3f9`), Issue 292 filed + the
  pixel_gemm_goat_cell per-item closure gate (`9942c0ab`), the lease-fold hygiene close
  (`417d185a`), the B556 doc_markdown sweep (`90ad5ab8`).
- **2026-12-18 · Batch 557 prep** — `feat(corpus)` (`7e6fbc54`): entries_gpu_217 + entries_190
  registered, the T2c face folded on entries_05/B83 — plan 559's working-tree registration
  (CLAIMED zed-b559-lop3@4090, T4–T8 at the gate window).
- **2026-12-17/18 · Plan 542 T6 admission-probe tranche** — the ~20-commit claim/verify/reject
  doc series (`d21fb12e`→`5efc1065`): guarded six-rule recovery freeze + the 10%-ceiling MSRV
  verify, Oxil probe verdict + T6 admission close, the deref/byte-length/character-access/split/
  UTF-8/string-dispatch admission families; code fix `266a8d37` (typed Clippy evidence for
  automatic deref edits) closing Issue 293 (`5efc1065`); `74836ac2` (SKILL.md slimmed under the
  main-prompt injection limit).
- **2026-12-20 · Issue 292 closed** — the posture-2 (`--no-default-features --features
  latent_retrieval,points`) compile reds: `band_ood_{eval,cost}` required-features rows widened
  to every domain gate they call (`kernel_opt` is not default-on — they were red in default too),
  `eval_synth` domain-gated imports/tests, `latent_matcher::path_gate_tests` gated on a compiled
  `.rs` domain, one `assert_is_empty` (rust 1.99) via `cargo refine fix`. Clippy ×3 (default /
  posture 2 / `sec`) `-D warnings` green; posture-2 lib 1233 + default lib 4243 pass. Full
  file life: `git log --follow -- .issues/292_posture2_no_default_compile_reds.md`.

## 2026-12-17b — Batches 548–551 landed — compact doc-sync row

Newest-first continuation of the 12-17 wave row above (each batch's full record lives in its landing
commit + `.docs/11_domains/*.md` batch rows + the AGENTS.md §Role chains):

- **2026-12-17 · Batch 551** — `feat(corpus): bound prefill tiles and traverse nested KV caches`
  (`245d99b5`): kernel_opt entries_gpu_214 (the forward prefill tile budget) + rust_perf entries_184
  (nested KV cache quantization); combined compiled-manifest + prose check passed (per the plan-542
  T5.5 reconciliation).
- **2026-12-17 · Batch 550** (Plan 528 integration) — `fb07cb24`: motion, streaming and shader rules
  integrated; pending-motion semantics + plan-528 admission gating tested (`f13a9163`), full-sort vs
  refillable page demand across drain ratios (`7d3541a8`), cross-domain corpus assertions guarded in
  reduced-feature builds (`2f803c7f`).
- **2026-12-17 · Batch 549** (Plan 544, gradiated/grad @ `151d2dd63` MIT client-transport distill) —
  `0d522211`: redirect, retry, framing and prompt-weighting suggestions; verified on amo job `dfc6d0f3`
  (3 clippy configurations, 4,188 default / 30 retrieval / 4,880 wide tests). Research 544 the record;
  plan 544 lease closed `codex-grad@m3` discharged at the landing.
- **2026-12-17 · Batch 548** (Plan 542 T5) — `67c12678`: entries_181 (ephemeral-side-request-must-not-
  evict-hot-session — the pinned slot+byte dual-resource counterexample, T5.1–T5.4 discharged);
  `56317d09` doc_markdown backtick repair; reconciled `c436627b` — verified at `0d522211d` after the
  ancestry check, T6–T16 stay staged under the live claim.

Standing lanes at this row's commit: plan 542 T6–T16 staged (claim codex-b548@m3, 42 h); plan 547
clippy_flatten in flight (codex@amo, 46 h); plans 535/537 same-day lanes live.

## 2026-12-17 — Batches 541–547 landed (the oxil T2 residue lane + the 12-15/16 waves) — compact doc-sync row

Newest-first summary of the landed-batch wave since the 2026-12-15 entry (each batch's full record lives in
its landing commit + `.docs/11_domains/*.md` batch rows + the AGENTS.md §Role chains — this row is the
ledger pointer, per the compaction law):

- **2026-12-17 · Batch 544** (Plan 520 / Research 520, the oxil distill rust_perf half): entries_177 ×2
  (deferred-drafter-state-sync + content-zone-bandwidth-invariant-drafter-selection), faces ×5 count-neutral;
  16 T2 residue candidates staged `.plans/542`. Verdicts cb52cbc9/6a3644e8/54bed5c4 all AGREE.
- **2026-12-17 · Batch 545** (Plan 542 T1): entries_178 ×1 (busy-actor-defers-synchronous-recovery-to-job-boundary,
  B+); the companion atom folded as a count-neutral FACE on entries_141. Verdicts 71ccee6b r1 REVISE folded +
  2fb3cf37 r1 AGREE.
- **2026-12-17 · Plan 530 CLOSED** (owner call, session zed-f9206f4f@m3 — Batch 534 stands LANDED `9b0d963d`, repair `9355fc035`, record `a661cd56`): the parked CUDA conditional fixture leg owner-dropped — CUDA is not a prod target and the cell was never a promotion gate (both landed rows suggestion-only); the arithmetic half stays witnessed by the host smoke (240 runs / 20,736 outputs EXACT vs the materialized ascending-order fold oracle at upstream `share_lo` `d3229b7f` semantics; own-first mutation broke 684/20736 — the cancellation witness). Claim `codex-29fe114737bc@m3` (exp 2026-12-19T12:45:05Z) folded by owner call — holder never surfaced (likely the overflowed predecessor inbox); the 4090 returned 2026-12-17 and the cell stayed optional. Plan file removed (recoverable at `a661cd56`); research Status + queue snapshot rows carry the closure.
- **2026-12-17 · Batch 546** (Plan 542 T2): entries_179 ×2 (commit-width-keyed-on-consumer-emission +
  position-carrying-windowed-cache-skip-span-invalidates-never-bridges, both adjudicated RULE vs entries_177
  per the kinship note). Verdict 14c1e0a2 r1 REVISE folded → r2 AGREE + landing cd608c5c r1 AGREE.
- **2026-12-17 · Batch 547** (Plan 542 T3): entries_180 ×1 (side-output-capture-gated-on-consumer-retention-window;
  rust_perf 693 → 694, annotated 650, workspace total 2337). Verdict session `0b4ab6c1`: pre-reg r1 REVISE
  folded (the entries_131 closest-kin cite + entries_28 cite + the hyphen grep variant) → r2 AGREE + landing
  r3 AGREE. Gates on m3 on battery — disclosed, correctness-only. Landing `0dba156c2`.
- **2026-12-16 · Batches 526/528/530/536/538/539/541** (the kernel/ane/sec waves): entries_gpu_206-211
  (refract ×3, TurboNAX, SoloSpec ×4, Lachesis ×3, omlx #6203, oxil PTX-semantics), the omarchy-ane delta
  wave (ane +3 + faces), the InVeil sec wave (+3) + the ReFlex findings-transcription (sec entries_13 ×5).
  Each batch's verdict + counts: `.docs/11_domains/{kernel_opt,ane,sec}.md` batch rows.
- **2026-12-15 · Batches 503s2/526-rust_perf/529** (entries_175 ×2, entries_174 ×5): the SmartImposter
  impostor-family rust_perf half + the mlx-serve PR-1692 delta batch rust_perf half.

Standing lanes at this row's commit: plan 542 T5–T16 staged (T5 heads the next cycle); plan 520 T11
(floors census) rides the bmo rig queue (job 29cefe80, core-blocked, wake custody 01a281da @ 03:10Z).

## 2026-12-15 — Issue 287 CLOSED + file removed: the B525 census blind repaired + HELD — entries_gpu_204/205 (and 206-208 since) in both goat_g1 lists, range + len-pin tracking each landing

The finding (filed `e65d566f`, the B526 claim session): Batch 525 landed `entries_gpu_204` + `entries_gpu_205` without joining the goat_g1 census — both lists blind at 203, the B379/B402/B404 blind-list class 5th instance, 9 rules + 51 test-tokens invisible to the `MIN_FIXTURE_RULES`/`MIN_FIXTURE_FILES` population bars. The repair wired in the SAME checkpoint commit that carried Batch 526's authoring (`a10a6edc`: range 1..=206 + both list tails + len-pin 207 + the repair comment; first-hand at origin HEAD when filed). HELD + VERIFIED GREEN at closure (origin `49ac1c2b`): Batch 529 extended to `1..=207`/pin 208 (`efba0717`, "goat_g1 census both lists reconciled"), Batch 528's rebase extended to `1..=208`/pin 209 and ran G1 `--full --emit-status` **PASS (357 green / 0 FAIL / 1247 rows)** + `cargo test --lib` 4185/0 + clippy -D clean over the union tree including the repaired files; the repair comment chain (:139-148) carries the issue name for the next lane. The discipline held: entries_gpu_207 + 208 joined AT LANDING by the successor batches unprompted. Issue file removed per the noise-reduction rule; full life `git log --follow -- .issues/287_b525_census_blind_gpu_204_205.md`; the removal also discharges the filing lane's lease (zed-3fc40dc3@amo — the same lease holds plan 522's remaining T4/T6/T7/T8 separately). Requested + confirmed by codex-spacing@m3 (the census repair found at 208). Session: zed-3fc40dc3@amo, epoch 1797273119.


Compacted 2026-10-30: every `##` heading kept verbatim, one compact entry per record (≤2 short lines); the full pre-compaction text is in git history (pre-compaction HEAD 403d72bbb703; the 2026-10-16 pass: cf0f52dbb180). Operational rules live in `AGENTS.md`; removed issue files: git history.

## 2026-12-14 — Issue 222 CLOSED + file removed: the batch-intake diversity arm fully landed — T1 modelless readout shipped, T2 axis (b) corpus-relative + axis (a) trained-v1 both MEASURED NEGATIVE, T2 stays closed

The whole tranche is terminal on this artifact class: T1 `batch_diversity` (modelless hashed-embedding kNN Div readout, report-only) shipped default-side; T2 axis (b) measured NEGATIVE (corpus-relative ratio span 0.9942–1.0065 across kernel_opt/rust_perf — the 8-D hashed embedding saturates spread at corpus granularity, `e2d8744b`); T2 axis (a) trained two-tower arm LANDED `8cdf6d94` + MEASURED NEGATIVE the same day (trained v1 space reads TIGHTER batch-level Div variance than modelless — span 0.25% vs 1.0%, 18/18 batches ≥0.98-saturated, corpus_div 0.8985; kernel_opt coverage 0/1211, rust_perf 145/622 stale) — the span-similarity objective clusters, so distinct-rule batches diffuse near-uniformly. T2 stays CLOSED; the census instrument `batch_diversity_trained_census` adjudicates any future v2 without logic rebuilds; re-open = axis (c) n≥32 batches or a trained artifact v2 over the CURRENT full corpus (kernel_opt included), never a silent swap — triggers carried verbatim in AGENTS.md's feature table. Issue file removed per the noise-reduction rule; full life `git log --follow -- .issues/222_batch_intake_diversity_arm.md`. Session: zed-c70683e4@amo, epoch 1797231250.

## 2026-12-14 — Issue 286 LANDED + file removed: the tensorfold license-label sweep — 88 MIT→Apache-2.0 label sites corrected across the live corpus (license labels only; zero rule/count/spec movement)

The i286 repair (routed by the B521 verdict gate's Q3 condition): upstream ashhart/tensorfold relicensed MIT→Apache-2.0 at `e3ac0eaad` (2026-09-30, v0.6.0) — first-hand verified in a fresh blob-filtered clone (`.raw/i286-tensorfold` @ HEAD `cbb2e25b`, `e3ac0eaad~1:LICENSE` = MIT vs `e3ac0eaad:LICENSE` = Apache); 64 corpus pins ancestry-classified (62 POST — every MIT label on them wrong; 2 PRE — `8c1291cc` gpu_56 and `96c0b0e4` gpu_78, correct-at-pin, left untouched along with all corrective prose NOT-MIT/flipped-MIT forms). 88 label sites relabeled (ΔMIT=88 / ΔApache-2.0=88 exact; 81 line pairs, 38 files: live corpus entries + fixtures headers + tests count-web + domain mod.rs category heads + .docs/11_domains domain docs; AGENTS/README/HISTORY/.distill historical rows deliberately left, this row + the folded issue are the correction of record). Attribution mechanical: nearest-preceding-repo-token window + pin-ancestry gate + prose filters — every other-repo MIT (llama.cpp, vllm, mlx-serve, ThunderKittens, tembo, perence, cubecl, foil, ttsort…) preserved byte-identically. The yielding m3 census lane's handoff folded (watch-m3@m3; their 96c0b0e4 PRE warning matched). Gates: check ✓ · clippy ✓ (1 pre-existing) · lib 5665/3 (ALL 3 pre-existing at HEAD d16a3280 — the 12-12 needless_raw_string_hashes freeze-table T7.5 debt, routed to zed-b522@m3's plan-498 lane by mail) · all-targets compile ✓ · pins_manifest ✓ · fmt_gate ✓ PASSED (1106 files). Executed-provenance fixture law honored: the sweep's rustfmt pass reformatted b496/b459/b459_sec fixtures — caught, restored to HEAD bytes, label-only re-applied (the .issues/223 b345-sec class avoided). Claim `0cf92865`; landing this commit. Teardown: clone removed at this commit. Session: zed-93aa9c7f@amo, epoch 1797226487.

## 2026-12-14 — Issue 278 CLOSED superseded: the G1 census-range + embedded-arm work fully discharged upstream by i282 — the stale-wake chain retired

The B498-era issue (T1 census range 1..=184→1..=191, T2 the 7 latent embedded-arm defects in entries_gpu_185/186/188/189, T3 the per-rule fix recipe) found fully superseded on adjudication: i282 landed the IDENTICAL repair — F-route `72c269aa2` made all 13 embedded arm strings self-contained + green (this issue's 7 + the 6 disclosed pre-existing entries_gpu_183/184 cells), store re-emit `2b6521469` (342 green / 0 FAIL, I282-STORE-PUSHED), close `a82a5d614`; B519's landing `06c3e91c0` re-confirmed 344 green / 0 FAIL after its own census en-range repair 2. Independent re-verification before close (the handoff premise re-derived from source, not trusted): recomputed pair_digest + opt_digest (blake3) over the origin/develop arm strings — 7/7 MATCH the committed store rows byte-exactly; all 13 arm pairs compiled+ran green at rustc 1.99.0 in the harness pair posture (ref + `mod __opt { use super::*; }`, `--edition 2021 --test`). Root cause of the stale wake the adjudication retired: i282's close removed ITS file but never annotated the OTHER file holding the same work, so i278's T2 checkboxes stayed unchecked and the lease-wake recipe persisted on already-merged work (B520's staged-pool quotes carrying the pre-repair fail digests reinforced the ghost). LESSON (for any future wake author): a wake premise block must carry the issue's last-modified commit hash and re-check it before executing — an unannotated supersession keeps the whole wake chain alive on a ghost. The foreign lease (zed-f888178f@amo, epoch 1797052554, exp 2026-12-14T06:00Z) was stolen 2.5h early per the dead-proof rule — holder absent from amo rig status + zero session repo activity since the 2026-12-12T05:15Z claim commit (46h) + the holder's mail confirmed inherited by an overflowed-session window inbox on amo (nearest live lane zed-a52bdc6e@amo: no contrary evidence, proceed); steal notice mailed first, steal claim pushed `7a6d6538f`, close-out this commit. T4-row (deny-gate serde fix) was done at birth. Issue file removed per the noise-reduction rule — this row is the record. Teardown: /tmp/i278 evidence scratch removed (evidence folded here). Session: zed-be8191d1@m3, epoch 1797219065.

## 2026-12-13 — the all-features `--all-targets` standing red CLEARED: the 16-warning origin-red class fixed (i268/i281 files + evidence.rs) + the B516 fixture's fmt-gate inverted record adjudicated

The standing disclosure class (named in several landing notes as the known pre-existing all-features red, B481/B499 lineage) fixed in one commit `c5664bb7`: tests_06 cell C extracted to its own `rust_perf_bench`-gated helper (too_many_lines 102/100; the P20 class caught en route — the first cut missed the cfg gate and the default lib run red E0433, fixed same session), the three `BenchVerdict` wildcard panic arms → explicit `NotBenchable` (behavior-identical), fn2's doc backticks; reward_guard `HackCaseRow` alias (type_complexity); repair_episode dump() → `assert_eq` with the `TrajRowDoc` cast; repair_policy `String::new` / Copy-clone drop / doc backtick / single-string `concat!` unwrap; evidence.rs census asserts → `assert_eq([] as [String; 0])` (the bare `[]` form is type-ambiguous under --all-features — clippy's cast form is load-bearing) + the i<2/==2 if-chain → `match i.cmp(&2)`. Validation: clippy --all-features --all-targets **0 warnings** (was 16) · lib default 4184/0 · 13 touched unit tests · both touched batch470 GOAT cells pass end-to-end (cell A falsifier held, cell C documented tie-or-loss Mixed, cell B passed) · fmt gate PASS. En-route fmt-gate repair: `b516_sec_fixtures.rs` FORMATTED-RECORD red (pre-existing at origin/develop `787710cc`, verified on a clean worktree — the B516 landing's own fmt PASS missed it) adjudicated by the standing b420-b439 entry-clean class: git-verified rustfmt-clean at the landing commit f6cdefc1 AND byte-identical to it, notripwire row added. No rulewright source or corpus touched — no binary rebuild, no freeze/score-bench owed. Session: zed-7a7b9266@amo (continuation), epoch 1797189535.

## 2026-12-13 — Batch 516 LANDED: the subrosa residue — plan 488 T3b's two deferred sec rows (Plan 492 / Research 516 residue) — sec 146→148, entries_08 ×2, ALL suggest-only

`step-summary-bounded-rows-counted-never-silent` (InputValidation — the host-cap counted-past law, the actions/runner#4337 silent-drop cliff; adjudicated vs capacity-exceeded-silent-fallback-not-refusal + probe-unknown-tri-state, compose) + `panic-across-channel-caught-then-resumed` (PanicSafety — the catch-custody-carry-resume triple over a thread/channel boundary; adjudicated vs panic-handler-nested-catch-unwind + ffi-extern-fn-catch-unwind + drop-impl-no-panic + kernel_opt sticky-driver-mode-ends-before-panic-resumes). rebasedinc/subrosa @ `02146cb9` v0.2.0 Apache-2.0, T0 HEAD == pin EXACT, every quote byte-verified. Fixtures b516_sec 15/15 standalone debug AND -O (the gate caught FOUR authoring defects en route). Verdict gate session `1b05582d` r1 AGREE. Gates: lib default 4184/0 · sec-gated 4709/0 · clippy -D ×3 postures · fmt · numbering · dual_allocation · pins_manifest (sec 148) + count web one-landing — all green; the all-features --all-targets posture carried the known pre-existing origin red (16 warnings, cleared same day `c5664bb7`, the row above). Plan 492 COMPLETE + lease folded; plan 488 T3b [-]→[x]; Research 516 FULLY-DRAINED (the subrosa distill done across 510+512+514+516, nothing held). The maintained binary rebuilt to HEAD pre-batch (the B248 bin-age hazard repair). Landing commit `f6cdefc1` (the full record is its message — this row is the HISTORY receipt, added by the doc-sync pass). Session: zed-7a7b9266@amo, epoch 1797187600.

## 2026-12-13 — Issue 281 CLOSED: the div255 cell-B void resolved — the frozen-read arc lands cell B live + the rule classified ARCH-CONDITIONAL (aarch64 BENCHABLE / x86 anti-regime-confirmed)

The arc: commit `bf9690d1` (verdict r1 REVISE folded + the per-arch expected directions PRE-REGISTERED in the issue + the harness-regime remedy — the asm probe had shown BOTH arms compile SCALAR out-of-line over the shared `&Input` (the opaque boundary defeats the no-alias proof), `#[inline(always)]` re-arms the SIMD regime the rule claims, the black_box(input) guard REJECTED with evidence (memory clobber kills the proof), cell A's B469 pass VOIDED as regime evidence); commit `b6c001b7` (the frozen aarch64 read on amo — cell B ParetoDominant 4/0/0 TWICE, 2.39–2.48× at every size vs the runtime-magic baseline, cell A ties ×4 — un-ignore landed in the same session per the verdict's sequencing, cell A's falsifier became the classified arch gate: aarch64 strict / x86 anti-regime-recorded / unclassified strict). Cross-box: bmo confirmed cell A/C (a49b0399, PARTIAL — its `--ignored` pass matched 0 post-lift: the stale runbook class, flagged first-hand by zed-7047b775@amo) and its corrected cell-B leg `ab1a` read ParetoDominant 4/0/0 (2.40–2.48×) — the aarch64 table COMPLETE; the 4090 x86 leg took four bookings to boot (the rig-run booking law, recorded: prose titles parse as shell; the 4090 runner is cmd.exe collapsing the body to ONE line — `#` dies, `REM` swallows the command, one-line `&&`+`set` bodies + a loud completion marker are the shape; `--ignored`-after-lift and `--exact`-short-path both match 0 silently). The x86 verdict (job `5b4d2eca`/`ad08`, exit 0, marker present): cell B ParetoDominant 4/0/0 (4.08–4.27× — the pmuludq magic ladder costlier than NEON's), cell A Slower 4/4 (0.71–0.79) = the PRE-REGISTERED anti-regime arm CONFIRMED (pmulhuw is native multiply-high; the arch-conditional assert carried the classification, no false-red) — `simd-u16-div255-shift-add` classifies ARCH-CONDITIONAL in entries_138's record (BENCHABLE on aarch64, x86 the documented loss shape vs const-div while still winning 4.1–4.3× vs the magic baseline there). Both pre-registered expectation misses recorded honestly (n=4096 Faster arm missed on both aarch64 boxes — tie; large-n Tie missed — every spec size L2-resident). Cells A+C stay live in `batch470_simd_div255_goat_cells`, cell B live in its own fn (pair-key naming exact); the Layer 5c gate executes all three. Session: regime@amo, epoch 1797106851 (renewal-1 superseding the base zed-e0261735@amo lease, folded in the issue).

## 2026-12-13 — Batch 503 slice 1 LANDED: the SmartImposter impostor family shader_perf half (Plan 481 / Research 509, the march-architecture corpus's first member) — shader_perf 19→23, entries GPU-side 4 rules + 1 face, SP3 promotion REFUSED at verdict

4 rules + 1 count-neutral face: `march-coverage-once-per-crossing` (SampleBudget — coverage decided ONCE per crossing at the binary-refined hit against ONE per-pixel threshold drawn per frame; per-step testing biases to max-along-path AND costs a fetch/step; m16 the measured REJECTED arm) + `march-slab-clamp-step-range` (Raymarch — loop indices clamp to the ray∩sub-box slab ±1 margin for filtered reads, the ray-parallel-outside case refuses in one comparison; composes volume-march-analytical-span-bound; m17 counters steps −21-24% / reads −15-17% / hits identical) + `march-handover-shared-random-channel` (BranchCoherence — both LOD passes flip representation on the SAME per-pixel random channel so exactly one answers per pixel; h06 the measured band LOSES under temporal accumulation) + `march-stochastic-view-pick-not-blend` (SampleBudget — the N nearest atlas frames picked stochastically via w⁴-sharpened weights with temporal accumulation as the blender, never blended in one frame); FACE on loop-carried-sample-to-explicit-lod (the pinned-march-mip twin — the corruption mechanism INFERRED-unmeasured, marked on the face; the plan's pre-registered SP3 outcome). SamG-Coder/SmartImposter-WebGPU @ `a7097fd79` MIT (T0 clone HEAD == pin EXACT ×3 incl. desktop a38419b6 + ProcThreeTree bd05b663; quotes byte-verified at the pin; ORIGINAL fixtures only). ALL suggestion-only NotBenchable-by-domain (the dial9/Batch-136 annotation class) — no scanner arms (march-architecture corpus + fixtures authoritative, the B501s2 R12 precedent). Fixtures b503_perf 7/7 standalone debug AND -O (CPU twins, deterministic counters, never wall-clock). Gates: lib 4171/0 (shader posture) · shader_perf_gates 13/13 · clippy -D ×3 postures clean · fmt + numbering + pins_manifest (23) + count web one-landing green. Verdict gate r1 REVISE → fix `2b1e5864` (SP3 standalone-rule promotion REFUSED — the write-down law held, 24→23, the face carries the axis standalone) → r2 lease-line grammar repair `7db18b0f` → r3 AGREE session `8e237a23`. Slice 2 (kernel_opt+rust_perf: KO1/KO2/RP1/RP3 + the RP2 face-or-rule outcome) rides the renewed custody, exp 2026-12-15T19:00Z. Session: zed-05c8b544@amo, claim epoch 1797100650.

## 2026-12-13 — Batch 502 LANDED: the foil bitmap-morphology distill (Plan 480 / Research 508, the raster/UI-render family's occupancy-bitmap sub-axis) — rust_perf 616→622, entries_157, +2 faces

6 rules + 2 count-neutral faces in `entries_157`: R1 `bitwise-chebyshev-dilation-word-carry` (arithmetic, BENCHABLE — the GOAT lead) + R2 `placement-scan-collision-jump` (complexity, BENCHABLE) + R3 `solver-budget-cut-jitters-downstream-decisions` (measurement-honesty, the measured-negative anchor) + R4 `scale-normalize-before-absolute-geometry-constants` + R5 `bit-equal-weld-before-topology` (layout, kin entries_126) + R6 `contiguous-leaf-precomputed-edge-bvh-record` (layout, DECISION CONTENT — the source's own visibility stage was flat; kin kernel_opt entries_gpu_157, the verdict's entries_gpu_158 kin line corrected in-rule); F1 on entries_101 hasher-choice + F2 on entries_06 bounded-batch-buffer-pool. codepawl/foil @ `0ab1d816` MIT. Fixtures b502_perf 10/10 (9 arms) standalone debug AND -O, the R1 exhaustive-equivalence gate per the Batch-59 law green; lib 4171/0; pins_manifest + fmt + numbering gates green; verdict gate `f3db16b2` r1 REVISE → r2 AGREE. Landed by the close-out lane after a 13-min idle-watch handoff (the landing edits sat uncommitted in the tree; the close-out re-ran every gate, re-verified T1 dedup at HEAD, completed the T6 records (research 508 outcome row + the queue-snapshot landing row) and landed).

## 2026-12-13 — Issue 280 CLOSED + file removed: the div255 cell's load sensitivity fixed by the median-of-pair-ratios bench template (suite green under load 17.9→28.4, ×2); the residual solo-regime flip is a DIFFERENT defect — cell B voided loud + routed to the new Issue 281

The fix lane (zed-e0261735@amo, claim `3dd43769`, epoch 1797103229, scope fix path 1) replaced the generated bench template's sequential arm windows (`src/domains/rust_perf/bench.rs` TIMING_LOOP) with interleaved POSITION-ALTERNATING pairs aggregated by MEDIAN-OF-PAIR-RATIOS (each pair's buggy/fixed ratio cancels its own wall-clock window; alternating the first slot per pair makes the residual position bias alternate sign; emitted `buggy_ns` = ratio_median × fixed-window-median, JSON schema byte-identical, alloc axis untouched). Two intermediate designs were measured and recorded as fails on the way (fixed-order pairing: one falsifier leg at load ~14; per-arm position-balanced medians: bimodal, legs lost SOLO — the pair design's reason is in the template comment). Acceptance: full rust_perf_bench suite green under a contended box (4209 passed / 0 failed at loadavg 17.9→28.4, ×2 runs) ✓; solo green ✓ for the suite with ONE loud exception — the div255 CELL B comparison proved VOID ON AMO (posture-bimodal margin: ties/wins under load, ParetoDominated 4/4 at 0.85–0.88 at clean solo, four template designs, one binary, one day), so cell B moved to its own `#[ignore = "…"]`ed test (`batch470_simd_div255_goat_cell_b_runtime_magic`, reason + route in-source) while cells A + C stay live (cell A stable in every posture). That residual is NOT 280's class — filed as `.issues/281_div255_cell_b_margin_below_noise_band.md` (the asm-probe + cross-box re-adjudication lane; paths 2/3 of 280 refused by measurement: the cell flips solo too, and the falsifier is binary — no bar to dual-pin). Suite state on amo: 4209/0/28-ignored at the rust_perf_bench posture, clean solo AND loaded.

## 2026-12-13 — the b501s2_sec_fixtures fmt-gate INVERTED record resolved (born-clean class) — no issue file, the exclusion row is the record

The B502 close-out's fmt leg red on `src/domains/sec/fixtures/b501s2_sec_fixtures.rs` (FORMATTED-RECORD: reads rustfmt-clean at HEAD while the sec/fixtures class expects entry-dirty). Git-verified: the B501s2 landing `c7a4a8a6` is the ONLY commit on the path, HEAD bytes byte-identical to it (diff 0) — there is nothing to restore; the lane authored it rustfmt-clean PRE-entry, so the class's executed-provenance expectation does not apply. Resolution: a `notripwire` born-clean row in `scripts/fmt_exclusions.txt` citing the git evidence — the same class as the b489/b474/b439/b420-b424/b454/b325 rows (20+ precedents). "Restore without reformatting" was adjudicated vacuous: the executed bytes ARE the committed bytes.

## 2026-12-12 — Batch 495 LANDED: the egui/epaint UI-render transcription (Plan 450 / Research 484, the family's FOURTH source) — rust_perf 606→609, the R1 cell PASSED

Three rules in `entries_153`: R1 `hypot-normalize-to-sqrt-on-bounded-domain` (arithmetic, B BENCHABLE — the pre-registered cell bench 185: bounded-sqrt 1.51–2.02× hypot at every size, ZERO losses, the demote clause never fired; equivalence 1 ulp; the anti-regime floor gate; the honest BIMODAL 1.95×/1.53× spread disclosed — both wins, uncorrelated with load/order, the libm dispatch the likeliest mechanism; the critique-of-source posture, P113) + R2 `prerasterized-disc-substitution` (caching, suggestion-only NotBenchable-by-domain) + R4 `subpixel-bin-quantized-cache-keys` (caching, suggestion-only — the CJK/color-glyph carve load-bearing). 5 count-neutral faces on their OWNERS (entries_02/138/06/01/124); AN1/AN2 in the module doc; the entries_142 pending-F5 + R5 riders DISCHARGED. SESSION PROVENANCE (the lease-law arc): the claim was stolen from zed-aeb3c928@amo on dead-proof (absent from the live thread census + 35h repo silence since the b101bce1 renewal) — the holder contested, then CONCEDED the steal with the epoch recount and handed over the T0 stage (the first-hand cite list) + two authoring part files (the /tmp paths it named were already gone — the drafts never reached disk content we could fold; the corpus content is this lane's authoring over the carried stage). Gates: lib 4171/0, clippy -D 0 (lib + all-targets), retrieval floors HELD 30/0, fmt PASSED, pins_manifest --write + prose one-landing (AGENTS/README/.docs/health_views/tests_02/tests_04/tests_05/kernel witness), fixtures b495_perf 10/10 debug AND -O, PROVENANCE quoted (bench 185). Research 484 → RECORD; plan 450 closed + lease folded; `.raw/egui` teardown rides this commit. Session: zed-a97e4870@amo, epoch 1797034780.

## 2026-12-12 — Issue 243 CLOSED: the G3-cell evaluation trinity arms closed GATED-NO-GROWTH — the file folds, the arms re-fire at the next regrowth event

The trinity frame (`src/trinity_frame.rs`, T1 retention-hit × T2 window-mass × T3 identity; Bench 160 `160_issue243_trinity_frame_validation.md` validated all arms) and the next-cell adoption closed GATED-NO-GROWTH per katgpt-rs plan 633 T3.4: the 12-repo adoption-armed growth sweep produced ZERO new window rows — the fleet maintains its surfaces clippy-clean (the Bench-150 finding reproduces), and Issue 243 forbids re-adjudicating the executed cells on their own windows. The arms re-fire at the NEXT regrowth event; nothing further is owed until then. Standing surfaces unchanged: `trinity_frame.rs` + `examples/adoption_trinity_frame.rs` stay the in-source machinery (issue-citation comments remain valid — the number stays allocated in history). Issue file removed per the resolved-issue law; this row + bench 160 are the receipt. Session: zed-a97e4870@amo, epoch 1797034760.

## 2026-12-11 — the fmt-drain lane LANDED (zed-1e2bd02d@amo, same day as i277): the fmt gate RED on develop drains to GREEN — 5 unpinned files formatted + the b474_sec_fixtures born-clean notripwire row + the identity-gate test's required-features row gains `admin`

The gate failed 5 UNPINNED + 1 FORMATTED-RECORD at the shared head, all PRE-EXISTING committed drifts from other lanes' landings (verified: tree clean before this lane, none of the files touched by i277's fix). `src/lib.rs` + `tests/kat_identity_gate_cli.rs` were i276's own landing (5501e56b) — this thread lineage's predecessor missed fmt on its own files; repaired first. `examples/b483_flint_crc_cell.rs` (B483, 13b51a61) + `src/domains/sec/corpus/{mod,tests}.rs` (the ca58cc16 corpus-split refactor, tests.rs 3476-line churn) formatted (content-neutral; compile-gated at default + sec + the b483 example posture, clippy -D clean, lib 4166/0). The b474_sec_fixtures.rs trip: git-verified byte-identical to its entry commit 98b70046 AND rustfmt-clean → the born-clean class (20+ precedent rows) — rowed notripwire with the measured reason, never re-formatted (nothing to restore). Found EN ROUTE: the identity-gate admin-exemption test could never pass at its own required-features posture — the admin lane is compiled out without feature `admin` (DEFAULT-OFF), so the bearer-env refusal naming "admin call" never appears; the row gained `admin` and the test runs 6/6 at the amended posture (the P43 build-only audit never executes the body — the class note recorded). Gates: fmt gate PASSED (1051 files, 0 drain, 18 tripwired records clean-inverted OK), bin tests 39/0, lib 4166/0, identity-gate test 6/6, clippy -D clean at every touched posture. Session: zed-1e2bd02d@amo, epoch 1796996240; the commit this row.

## 2026-12-11 — Issue 277 CLOSED LANDED (zed-1e2bd02d@amo, file removed same landing): the kat_service-without-kat_transport posture compiles again — 8 E0425 fixed with no-transport twin helpers, not call-site cfg piecemeal

`cargo check --features kat_service,latent_retrieval,rust_perf,clippy_lints --bin cargo-refine` failed 8 E0425 (`learn_root`/`dialed_ledger_hex` 4× each at heal.rs 4530/4532/4716/4718/4781/4783/6973/6975): the two helpers are `#[cfg(kat_transport)]` while `run_kat_stake`/`run_kat_unstake`/`run_kat_vote`/`run_kat_wetrun` are `#[cfg(kat_service)]` (kat_service does NOT imply kat_transport — only the reverse). PRE-EXISTING at pristine `origin/develop` (found by the zed-fd1e531e housekeeping sweep's isolated-worktree verification; NOT introduced by the i276 lane sharing heal.rs). Fix: no-transport twins beside the real definitions (`all(kat_service, not(kat_transport))`-gated `learn_root` no-op + `dialed_ledger_hex` → `None`) carrying the EXACT degraded semantics the composers already handle for a failed read — every degraded path (stake `--info` local read; vote queueing the SIGNED intent; unstake/wetrun refusals) stays byte-identical, every transport posture keeps the real reads. Same-lane repair: i276's ungated `ensure_identity_host` was dead at the points-only posture (every caller is kat_service/kat_transport-gated) — the fn joined the `#[cfg(kat_service)]` gate, warning gone. Gates: 0 errors at the broken posture + kat_transport + points-only + required-features postures; clippy -D clean at the required-features AND kat_service postures; rustfmt clean; bin tests 39/0. Session: zed-1e2bd02d@amo, epoch 1796996240; claim efa9632a, the fix commit this one.

## 2026-12-11 — Issue 270 CLOSED LANDED (zed-509d7747@amo, lease ec43c8d3→ec5b4295, file removed): the E0425 single-candidate rename playbook + the `unfulfilled_lint_expectations` delete-dead-expect playbook — the fix-compile ladder's first lint-code arm

The Tier-1 batch's two follow-ups (C3 routed the code here, never the P21 allowlist). **Capture census REGENERATED 2026-12-11 on the pinned 1.99.0 toolchain — the bench-169 miss intake had rotted off every box** (amo/bmo/4090 probed, the misses dirs gone); scratch-crate census at the oracle's exact posture: E0425 typo suggestions are `MaybeIncorrect` span==primary replacements (cargo fix declines → net-new, territory Uncontested), rustc's similar-name engine emits exactly ONE candidate even with two similar names (the oracle ranks, the template never self-ranks), item candidates carry the oracle's definition-label span, and struct-LITERAL typos are E0422 (the corpus carries the tuple-struct constructor call instead). **T-A** (`e0425-similar-name-rename`, `35dc47e9`): rename-only template — exactly-one-suggestion gate, the span↔message pin (drifted spans refuse), and the feature-combination law (the candidate must resolve under EVERY feature combination) via the new shared `src/text_scan.rs` (`d2341a06` — enclosing_fn_body + cfg scans + is_plain_ident in ONE home, deduped with the unused_mut casualty gate; the move is BYTE-VERBATIM — a negative-depth shortcut added in flight reds `unused_mut_macro_and_range_reads_under_cfg_consume`, caught by the full suite, reverted); two-feature-set proof-tests flip both casualty shapes (gated local `special`/a5, gated fn `cleanup`/a6). **T-B** (`lint-expect-unfulfilled-remove`): the diagnostic is ONE-per-unfulfilled-lint with the primary span = exactly the lint name (multi-lint attrs converge one removal per keep); the lint name is recovered from the oracle's rendered caret underline (the JSON carries no name; tabs refuse); single-lint attrs lose the whole attr, multi-lint lose ONLY the named segment; the THREE feature-casualty classes refuse at admission (cfg_attr wrapper — the wrapper IS reported on 1.99.0, measured, so the arm is load-bearing; cfg above the attr; cfg in the covered item) with flip-proof-tests; reachability is the crate-denied posture only (plain cargo check never sees the allow-by-default lint — inert otherwise, never a guess). **Corpus** (`bba25895`): `gen_e0425_typo_*` 5 kinds × 4 capture-verified typo styles × 5 names = 25 + `gen_ulfe_*` 4 rustc-native shapes × 5 = 20; territory rows for both codes; `FRONTIER_LANDINGS` ×2 (the evolve ratchet); the stratified-family floor extended. **The real-driver gate** (`tests/rustc_errors_playbooks_i270.rs` + its [[test]] row, `ec5b4295`): every case materialized as its own scaffold crate, the isolated CompileDriver loop over it — clean exit + ground-truth behavior + declared-code integrity, green debug AND release; the gate caught FOUR corpus defects en route (a literal `{v}` GT, a mut-less multi_one, case-distinct const/static typos the similar-name engine misses, the E0422 struct literal — each a work-item the fixture lane exists to catch). **Measured limitation recorded: the BOTH-unfulfilled multi-lint shape is unfixable through the driver's strict-decrease keep rule** (1 unfulfilled lint → another reads as no progress → revert) — covered by the playbook's unit fixtures, surfaces as misses (the intake signal for a future keep-rule lane). **The `clippy::` tool-lint namespace is untracked by plain rustc** (an unmet tool-lint expectation emits NO diagnostic, measured) — the corpus uses rustc-native shapes. Gates: lib 4158/0, clippy -D clean on all touched files, rustfmt clean, driver gate 2/2 at both postures. Score-bench/freeze NOT owed (the rustc_errors corpus is not a retrieval-domain corpus). Session: zed-509d7747@amo, epoch 1796806769; commits d2341a06, 35dc47e9, bba25895, ec5b4295, the close commit this one.

## 2026-12-09 — Issue 271 CLOSED LANDED (zed-79101f8d@m3, verdict session `b421b88f` 3 rounds, file removed): the suggest fix CTA REPLACES the pct with an honest stop line on zero-anchored runs

Discovered on the bench-1313 pixel lane (riir-ai `pixel_compare.rs`: 360 heuristic retrieval leads, CTA `🛠️ ~40% fixable`, real clippy feed 0 diagnostics, `--repo-posture` fix 0 edits — the count had no referent). The fix: `suggest_fix_cta`'s zero-anchored branch (`clippy_feed.is_some() && n_oracle_spans == 0`) now returns `0 clippy findings — {total} retrieval lead(s), not findings (\`cargo refine fix\` applies only visitor-confirmed edits)` — no pct, no 🛠️, and deliberately NO "nothing fixable"; the mixed and no-oracle postures stay byte-identical. The verdict arc reshaped the plan twice (recorded so no future lane re-proposes it): rounds 1–2 approved then demanded a plain-fix guard (exit 2 → decline exit 0 + `--apply-heuristic` opt-in); round 3 REFUTED the guard's premise by reading the code — the fix lane's edits come from AST visitors over `FIXABLE_RULES`/`FIXABLE_LINTS` (heal.rs:17711/:17808; proposers/mod.rs:197 "A visitor match is the confirmation — retrieval scores only report/prioritize"), retrieval spans never drive edits, so "plain fix drafts at heuristic spans" does not exist and a decline would have BLOCKED valid visitor edits on clean trees. The refutation was then EXECUTED, not just argued: a /tmp cargo fixture (`Vec::new()` + push in a nested if) landed 1 compile-gated `vec-with-capacity` edit at 0 oracle-anchored on plain fix. Standing follow-up note (the reviewer's own concern, unmeasured): plain fix applies clippy-lint visitor edits clippy itself didn't flag — `--repo-posture` exists for that posture; a change to plain fix's default is its own issue with its own measurement. Tests: `suggest_fix_cta_discloses_heuristic_only_runs` rewritten (zero-anchored replacement arms + the mixed/no-oracle byte-identity arms; asserts absence of "% fixable", "🛠️", "nothing fixable"). Gates: bin tests 39/0 at the required-features posture, clippy clean on the touched file (2 pre-existing tests_06 findings at the --all-targets lib-test posture, the B476 class, not this landing's), rustfmt clean. Dogfood: pixel_compare.rs suggest prints the new line; the fixture re-run lands the same edit (plain fix untouched). AGENTS.md roll-up row amended. Session: zed-79101f8d@m3, epoch 1796807378 (the filing commit 2dcd788e4; the fix commit is this landing).

## 2026-12-09 — the Tier-1 residual-closure batch LANDED (zed@m3, verdict session `336f3121` AGREE w/ C1–C3): the P21 rustc-builtin allowlist (`unused_mut`) + the feature-casualty gate + the `too_many_arguments` draft advisory — the LLM-Rust iteration loop's lint residual closes

Motivated by a live agent transcript hand-fixing an E0502 + three lint-denied diagnostics across several compile rounds (the owner's "can we do better" question; the borrow family was already 100% — benches 045/091/169). Round-1 REVISE folded: (1) `unused_mut` routes through the EXISTING P21 lane, never a new token-delete template — `clippy_feed::RUSTC_LINT_LANE_ALLOWLIST` (verdict C1: the parser's `strip_prefix("clippy::")` dropped every rustc lint; the widening is NAMED, `unused_variables` test-pinned rejected both directions) + FIXABLE_LINTS membership with NO dispatch arm and NO corpus row (the dispatch falls through `_ => Vec::new()`; the LINT_GROUPS row `("unused_mut", "unused")` derived from the driver, the first rustc-builtin row); (2) the feature-casualty refusal (verdict C2: the fix_verify P13 casualty class at ADMISSION time — `unused_mut_casualty_refusal`: refuse when the binding has a textual mutating occurrence (assignment/compound/`&mut`/method-call) AND the enclosing fn carries any cfg, an attribute above the decl/fn names the lint, the shape is non-`let`/multi-binding, or no enclosing fn is found; the P20 cfg audit is the backstop, never the refusal); (3) `too_many_arguments` DOWNGRADED to the draft advisory — `too_many_arguments_advisories` renders the allow-with-reason attribute with the reason left for the drafter, NEVER applied (no corpus row → the bench_003 OUT_OF_CORPUS premise is untouched, no swap owed; the heal.rs emission rides the P34 disclosure family). Round-2 conditions: C1's allowlist law + C2's casualty-location law (the `let` sits OUTSIDE the gate; refusal keys on uses under cfg — realized conservatively since when the lint fires any textual mutation is in a cfg-stripped region) + C3's pinned T0: `unfulfilled_lint_expectations` carries NO MachineApplicable child (captured live 2026-12-09, prose-only help spans) → routes to the playbook fallback, NOT the allowlist (issue 270 files the E0425 single-candidate template + the playbook follow-ups). The real rustc span shape captured: `remove this mut` covers `mut ` (4 bytes incl. the trailing space) — the verbatim P21 deletion lands `let x` clean. Fixtures: 10 new clippy_feed tests + the two-feature-set rustc compile proof (the refused fix breaks the `--cfg feature="f"` build while the default stays green — the refusal is load-bearing; skips loud without rustc). Gates: default lib 4113/0 (the worktree lane: the shared checkout was held by the sibling B478 lane's in-flight corpus — my lane compiled in `/Users/kat/git/riir-refine-t1` at HEAD + my files, torn down at close); clippy -D default posture clean on my files; all-features posture clean on my files (2 pre-existing tests_06 findings VERIFIED pre-existing at clean HEAD, the 475/476 class, not this landing's); fmt PASS; pins_manifest exit 0 (the 3 rust_perf prose-drift lines are the sibling B478 lane's in-flight state, not this landing's). Score-bench/freeze NOT owed (zero corpus delta — FIXABLE membership only). Count web one-landing (AGENTS bullet + README row: 99 `--fix` — 98 corpus + the oracle-consumed member). Issue 270 filed (+`.highwater` 269→270). Session: zed@m3, epoch 1796798057.

## 2026-12-09 — Tier-1 CROSS-CHECK round 2 LANDED (zed@m3, verdict session `fb28106c` round 1 REVISE): the mutation check INVERTED to the safe-context pole + the clippy_verify oracle-path fix for rustc lints

The owner-requested landing cross-check confirmed C1/C3 and the freeze call, and found two real defects, both fixed same-session (`4136`-class follow-up on the same lane): (1) **the mutation-check holes** — the original known-mutating allow-list missed `x[i] = v`, `*x = v`, the `FnMut` call `x()`, and `write!(x, …)`'s first argument, each a silent pass on the exact casualty class; the check is INVERTED per the verdict's directive — an occurrence is SAFE only in a known read-only context (terminators `)` `,` `;` `]` `}` `?`, binary operators, `as`, ranges, block openers, the fn's tail-expression empty-after) and NEVER as a macro invocation's first argument (paren-depth backscan finds the innermost unclosed `!(`; a `,` between it and the occurrence proves a later argument — `write!(x, …)` refuses, `format!("{}", x)` consumes); `&mut x`/`&mut *x` before-contexts refuse directly. One refusal fixture per hole + a macro-later-arg/range positive companion + the compile-proof's second fixture (index-assign + FnMut-call, real compiling code at both postures, broken at feature-on by the deletion). (2) **the clippy_verify oracle path could never verify a rustc lint**: `run_clippy` emitted `-W clippy::unused_mut` (E0602 unknown lint; under `-D warnings` extra args it fails the whole package's run) and the finding match compared `clippy::X` while cargo JSON spells rustc codes BARE. Fixed: `compile_oracle::clippy_warn_flags` skips allowlist members (warn-by-default already) + `clippy_feed::oracle_finding_target` matches bare `X` for them; unit tests both halves + the REAL run_clippy integration test over a scratch crate (no E0602, bare code present, no prefixed spelling). (3) the LintLevels `all` nit: `#![allow(clippy::all)]` no longer reads as silencing a rustc builtin (the `all` clause excludes rustc-lane lints; the lint's own rustc group `#![allow(unused)]` still matches via the group arm) — test-pinned both directions. (4) the FIXABLE-denominator note the verdict asked recorded: the three `FIXABLE_LINTS` consumers (`instantiation_rerank::probeable`, `headroom_probe::is_fixable`, `retrieval_eval`'s cross-fire set) are per-rule membership predicates, never printed bench denominators — the only `.len()` print is `usage_text`'s dynamic listing; no denominator moved. Gates: full lib 4122/0 debug (+9 tests), compile_oracle posture 12/0 at −O (the spawn test real), fmt PASS, clippy -D clean on all touched files (default posture). Session: zed@m3, epoch 1796798057.

## 2026-12-08 — Batch 474 TRANCHE 1 LANDED (zed-a3206cbf@amo, Plan 452 / Research 486): the perence serving-engine distill tranche 1 — 7 rust_perf rules + 1 sec rule, rust_perf 566→573, sec 124→125

PcificLtd/perence @ `72e5739f` (MIT; WIP-repo caveat "under active architectural overhaul until V12"; T0 re-clone .raw/perence 2026-12-08, HEAD == pin EXACT, every quote re-verified by the authoring lanes; clone KEPT for tranche 2's T2.0). rust_perf: R1 `prefix-eviction-value-cost-per-page` (caching BENCHABLE-lead — per-page value normalization of eviction candidates, floor-amortization crossover T≈300, min-by + LRU tie-break + the partial-eviction loop; FOUR-arm pre-registered bench: timed pair value-density vs decayed-frequency-LFU + LRU + B461 tail-first control arms; both falsifiers in-rule: hit_count never decayed in the source + the GDN bonus is auto.is_none() transcribed as typed `pinned: bool`) + the corpus-ZERO measurement-honesty family R3-R8 (censored-quantile +inf/InsufficientN; preregistration-Holm report gate; harness-lag canary validity gate; throttle-probe tri-state; TOST crossover/ABAB design recommendation; hash-chained run ledger + the side-file-cross-agreement face). sec: R2 `deletion-fence-cache-commit-gate` (the run_fence three-site delete law + tombstone read-fence + monotonic floor; composed vs B462 both directions). Authored by two parallel subagents with disjoint write scopes (rust_perf: entries_140 + fixtures 33/33 debug/-O; sec: corpus + fixtures 5/5), landing lane did the count web (tests_02/04/05, kernel_opt tests.rs, health_views, README, AGENTS, both .docs), pins_manifest --write, gates: default lib 4099/0, sec-feature 4606/0, rust_perf_bench lib 4136/0, clippy -D ×3 postures clean, retrieval floors 30/0 HELD, fmt gate PASS, score-bench run 110 appended, frontier snapshot appended, freeze NOT owed (zero clippy_lints delta). R1 BENCH CELL: three runs — ParetoDominant (load 9.1, debug: 1.03/1.15/1.12), Mixed (load 10.8: 1.02/1.07/0.97), ParetoDominant (load 6.2, release: 1.08/1.01/1.19) — VERDICT-SENSITIVE-TO-LOAD, the fold clause NOT adjudicated (two of three PD, the Mixed run was the highest-load window); the quiet-window two-run-stable re-run owns the final tie-clause decision (plan 452 T1.4b); grade stands B+ provisionally with the load sensitivity disclosed. Claim lease closed same commit. Session: zed-a3206cbf@amo, epoch 1796729128.

## 2026-12-07 — Issue 269 CLOSED LANDED (amo-idle-i269, this commit, file removed): the spec→binary FV-closure POC SUCCESS — the 152-byte twin atom's refinement proof kernel-checks (no sorryAx), the artifact committed at `.proofs/i269/`

T1 (2026-12-06, `35e19149`+`49aeb48e`) chose the leaf and extracted the atom; T2 (2026-12-07) closed the proof: **`binary ⊑ spec` kernel-checks green** — `.proofs/i269/I269Refinement.lean` (core Lean 4.35.0 only, NO Mathlib; `lean-toolchain` pin + README recipe beside it; warm compile 4.0 s on amo, exit 0 / 0 errors). What it proves: the 38-instruction AArch64 twin atom of riir-dapps `split_burn_with` — sha256-pinned byte literal, closed-subset decoder/interpreter (33 typed instructions all `decide`-pinned, 16-shape `execI`, bounded `run` fuel 30) — writes exactly `Split.lean`'s four share terms into ret slots 0–3 (accept arm; mega-simp with the load-bearing `set_option maxRecDepth 1000000`), every ret slot ≥ 4 = 0, both refusal arms write nothing (`total ≤ 0`; invalid partition), and the spec corollaries are INHERITED: `binary_partition_exact` (no-inflation) + `binary_minted_le_total` (mint ceiling). Axiom footprints: the five components on `[propext, Quot.sound]`, the `refine` dispatch on `[propext, Classical.choice, Quot.sound]` — the standard triple at most, NO `sorryAx` (the `#print axioms` block rides the file). The proof's real work was the arithmetic, as pre-registered: `machineQ` — the mulh+asr11+lsr63 composite equals `n / 10000` on the machine's domain (LLVM strength-reduced the div into madd/msub pairs over `M = 3777893186295716171 = ⌈2^75/10000⌉`; floor-division equality, Python-fuzzed 450k cases / 0 divergences). The last wall (the ∀-branch residual) was SPELLING, not mathematics: the unrolled ret-chain's if-conditions carry the stpRet index shapes `k = 2*1+1 / 2*1 / 2*0+1 / 2*0` — closed by `simp only [if_neg (by omega : k ≠ …)]` over those spellings (+ the literal fallbacks; a non-firing simp lemma is silent, a failing rw is not — the dual set makes the closer spelling-robust). TCB: model coverage 100% of the atom's instruction classes (T1 census); NOT modeled: PAC/BTI bits (call-free leaf, none present), memory beyond the abstract param/ret arrays, and the twin↔shipped struct-layout gap — the standing caveat: the proof binds the TWIN's bytes; the shipped ledger carries it modulo that gap. T3 routing: the follow-on filed in the OWNING repo (riir-dapps Issue 170 — the twin→shipped closure for `split_burn_with`; its success gates the fleet-wide FV proposal over the other four `.proofs/` instances: katgpt-rs public FV + riir-ai/riir-chain/riir-neuron-db); riir-refine stays the methodology lane, artifact at `.proofs/i269/`. T4 (corpus-residue guard: re-run the dedup greps if any i269 corpus candidate ever enters a mining batch) stands in the removed file's git history — the `.distill/001_mining_queue_snapshot.md` verdict line stays the pointer. Cleanup: `.raw/i269/` deleted (durable copy committed), /tmp scratch deleted. Session: amo-idle-i269, epoch 1796680400.

## 2026-12-06 — Issue 268 CLOSED LANDED (amo-i268-t5, file removed): the FrogNano repair harness Phase 0 COMPLETE — T5 verdict 0.0%, the zero-training baseline number plan 392's G0 must beat

T1–T4 (driver/oracle/guard/rollout, 2026-12-05) + T5 (2026-12-06): the policy driver (`repair_policy.rs` — RepairPolicy seam scripted+loopback-chat, episode loop, pin measurer), the baseline runner + task miner (revert-repair + pedantic-group discovery), the 20-task cell across 8 fleet repos (posture-matched `-W clippy::pedantic` pins, site-deduped counts). Two rig cells, both 0/20: cell 1 = thinking-budget exhaustion (Qwen3.5-Chat reasoning block ate max_tokens, content empty — serving artifact, fixed by the no-think posture `cc0f6b7e`); cell 2 = the honest cell (0 malformed): **305 read_file / 0 apply_patch / 0 done — a read-loop; the raw 0.8B chat model explores but never commits an edit under the 5-tool contract**. Full record: `.benchmarks/176_issue268_t5_zero_training_baseline.md`. En-route fix in the landing: fix_verify's `DiagSpan` read `primary` where cargo emits `is_primary` — every real clippy finding was empty since 037-T2 and every kept clippy edit read Certified (`5e0ff7f9`, regression fixtures + rename); second en-route fix: the miner's F2P key spelling (`clippy::<name>` vs the grader's `clippy:<name>` — a false pass caught by the smoke cell, `753693a7`). Episode rows live in the repo's `repair:` trajectory namespace for riir-train; plan 392 Phase 1's follow-up axis (contract-variant cell before GPU spend) recorded in bench 176. Commits: `7ae587f5`, `5e0ff7f9`, `ae2b1c86`, `6e788b05`, `a0491813`, `753693a7`, `cc0f6b7e`, `2755c4fd`. Session: amo-i268-t5, epoch 1796500658.

## 2026-12-03 — the suggest fix CTA discloses heuristic-only runs (zed-79331213@amo): `— heuristic matches only, 0 clippy findings` suffix when the oracle anchored zero spans

The misleading-UX incident that prompted it: a clippy-clean 3-file scoped dry run on katgpt-rs (i1259 landing) still cited 111 heuristic retrieval rows and printed `🛠️ ~27% fixable` — read by the owner as "27% of findings auto-fixable, ignored". The evidence census: `0 oracle-anchored` (the clippy oracle ran, found zero diagnostics), the rows' `→` snippets are the corpus rules' EXAMPLE code (e.g. `needless_range_loop → fn sum_vec(&Vec<i32>)` — zero occurrences in the scanned files), and the scoped `cargo refine fix` attempt itself kept 0/0 ("verify: nothing to verify"). The CTA's `pct` was ALWAYS citation-based (`fixable_clippy/total` over `DomainTallies::citations`) — documented as such — but on a zero-findings run that number reads as findings. Fix: the CTA carries the suffix when `clippy_feed.is_some() && n_oracle_spans == 0`; helper `suggest_fix_cta` + test `suggest_fix_cta_discloses_heuristic_only_runs` (4/4 run_rollup). Session: zed-79331213, epoch 1796355200.

## 2026-12-08 — Batch 471 LANDED (zed-sweep@m3, Plan 449 / Research 483): the Slint SoftwareRenderer batch — 4 rules + 5 faces + 1 annotation, rust_perf 562→566

slint-ui/slint `internal/renderers/software/` @ `5be8ace9d` (triple license GPL-3.0-only / Royalty-free-2.0 / Software-3.0 — transcription-only, outbound-PR FAIL-CLOSED; T0 HEAD == pin EXACT; the UI-render/simd-raster family's THIRD source). R1 `swar-byte-scale-lane-mask` (arithmetic, the lead — B BENCHABLE at the pre-registered wasm32-no-simd128 primary: corrected-u64 0.333x / corrected-usize 0.607x vs the per-byte loop, wasmtime 45.0.1 + rustc 1.99.0 pinned, verdict-stable x3, the demote clause did NOT fire; the aarch64 control 1.68-1.77x LOSS pre-registered-and-disclosed — per-byte auto-vectorizes; validator-axis NotBenchable-by-platform, bench_spec None, the dial9/419 class) + R3 `sort-key-fn-pointer-shared-instantiation` (layout) + R4 `painter-occlusion-truncate-front-most` (complexity) + R5 `dirty-region-alignment-over-inflate` (complexity). **THE UPSTREAM CARRY-CORNER FINDING (the batch's headline):** the source form `(((t + ((t>>8)&LOW) + ONES) >> 8) + (add&LOW)) & LOW` lets a lane's (div+add) carry escape into the neighbor when the neighbor's garbage high byte is 255 — 22,804/2M mixed-byte tuples native, 1,583/200k wasm32 — their own 256x256 exhaustive test (`scale_add_is_exact`) is STRUCTURALLY blind to it (uniform inputs make the corner products unreachable: 64769 = 239*271, 65024 = 2^9*127 need a factor > 255); the ONE-MASK fix (`& LOW` after `>> 8`) is exact everywhere (0 divergences same walks, both word widths) and is the form the rule carries. FACES count-neutral on their OWNERS (entries_137 + entries_138 x2 + entries_01 [the T1-corrected host — no `const-fold-loop-bound` rule exists] + entries_109); the sampled_sigma annotation recorded in the entries_139 module doc; T0b residue: the tiled-repeat run loop (draw_texture_line) examined-DROPPED (Bresenham-textbook). Fixture `b471_perf_fixtures.rs` 7/7 standalone debug AND -O (r1a uniform exhaustive both forms/widths; r1b mixed-byte corrected-exact + the source-form divergence range-pinned; r1c the deterministic corner; r1d width equivalence; r3/r4/r5 mechanism pins). Gates: default lib 4097/0 + rust_perf_bench 4133/0; clippy -D x2 postures clean; retrieval floors 30/0 HELD no re-pin; pins_manifest --write (rules 562->566, notbenchable 396->400); count web one-landing (AGENTS + README + .docs/11_domains + health_views + the tests chains); fmt PASS; score-bench appended; freeze NOT owed (the freeze atoms() factory reads build_seed_corpus() — zero clippy_lints delta). Bench 177 = the wasm32 primary cell record (PROVENANCE quoted). T3/T8 executed BEFORE authoring — the demote clause informed the grade. Records: Research 483 -> RECORD, Plan 449 closed, queue snapshot LANDING row. Teardown: `.raw/slint` + `.raw/b471_bench` + `/tmp/b471_target` + fixture scratch removed at this commit. Session: zed-sweep@m3, epoch 1796760000.

## 2026-12-02 — Batch 449 LANDED (zed-m3-ane-b449@m3, Plan 436 / Research 469): the ANE M2 numerics wave — 3 rules + 2 faces, ane_rules 29→32

123-code/Apple-Neural-Engine @ `57c9eb1e` (NO LICENSE — transcription-only, decision content only; HEAD == pin at the batch T0). R1 `ane-mac-parity-reference-is-chip-model-not-host-ieee` (the A− LEAD, Validation — the MAC-class parity reference is the CHIP'S ARITHMETIC MODEL, never host IEEE: 2^-16-grid ties-away products, exact 32-bit signed fixed-point sum, sticky ±Inf at |sum| >= 2^15, NaN keeps its own sign, denormals kept, drop at Ea+Eb < -16; R2's generation-pinned arithmetic FOLDED as its regime clause, M1's model 26/56 on M2 probes) · R3 `ane-activation-tables-measured-no-closed-form` (Numerics — 65,536-entry measured tables, PWL ~40 ulp / segmented tanh ~0.75 ulp, gelu(0) = -0.000754, sigmoid ~0.003 class; in-rule adjudication vs kernel_opt B189 + B436 both directions) · R4 `ane-epilogue-contract-bias-in-accumulator-scale-after-conversion` (Numerics — bias-first as the lane (bias, 1.0), one fp16 ties-away conversion, separate ties-away scale mul (zero -> +0), ReLU on fp16; distinct-from ane-fp16-range-scale-folds both directions). Faces: cold-wake ~260 ms → ane-prediction-gap-fewer-bigger-calls (DEC_KA_HOLD_MS the GPU-side positive form); the per-dispatch DRAM weight stream (int4 2.37x / sparse 1.55-1.64x) → ane-weight-palette-depth-retention-gate. Fixture `b449_ane_numerics.rs` (named for the batch, not the plan's nominal 448 — the number was re-derived at the claim): 16/16 standalone debug AND -O, the four-arm discipline (the host-IEEE falsifier fails the discriminating rows, the all-safe arm passes, the tampered golden caught); the port differentially tested vs the source's Python scalar reference — 11,822 cases, ZERO mismatches. Gates: lib 4056/0 default, ane corpus 38/38 (the new b449 presence/parse gate incl.), retrieval floors HELD (Layer-5b2 posture 30/0 by name), fmt PASS, clippy −D clean, dual_allocation 0/0/0, numbering PASSED; count web one-landing (AGENTS bullet + README row + health_views stdout/tree pins — the tree ORDER swaps: ane 32 > docker 31 in the stable biggest-first sort — + the total 1961→1964). Score-bench/freeze NOT owed (zero clippy_lints delta); kernel G1 census NOT owed (zero kernel_opt surface). EN-ROUTE REPAIR: the prior overflow session's interrupted edit had eaten the Batch-376 wave header + the int8 rule's `AneRule {`/`rule_id:` lines (syntactically broken tree) — repaired from git HEAD before authoring resumed. Companion katgpt-rs Plan 642 (`ane_m2_numerics` oracle primitive) NOT landed — separate future lane. `.raw/apple-neural-engine` removed at close. Session: zed-m3-ane-b449, epoch 1796211071.

## 2026-12-02 — Batch 445 LANDED (zed-73f80079@amo, Plan 434 / Research 467): the ane-cgtools direct-framework ane transcription — 7 rules + 5 faces, ane_rules 22→29

computer-graphics-tools/ane @ `319b2cba` (MIT; uzu `exp/ane`'s dep layer; the family's 6th source). Rules: `iosurface-variable-weights-mutable-without-recompile` (the A− lead — caller-mutable IOSurface weights, constant_bytes==0 no-copy proof, bind gates, acquire-before-submit, to_bits + byte-check + decoy exactness; the on-device hot-swap reference, lane-intel recorded-not-filed) · `cse-admits-sourceless-ops-only` (value identity only for sourceless ops) · `exact-fp16-hex-literal-emission` (narrow-first + hex positional; the MIL emitter IS gpu_83's pre-registered string-compiled-JIT graduation class; condition-a sink difference survived) · `fp16-narrowing-finite-preservation-gate` (refuse ONLY finite→non-finite; condition-b compose) · `objc-exception-boundary-tri-state-typed` (the FFI tri-state + the capability-probe face, ONE rule + ONE face per condition c) · `foreign-tensor-graph-identity-refusal` (the T0b raiser) · `buffer-output-refuses-storage-conversion`. Faces: the mapped-request reuse-pole (→ ane-host-output-pool, condition d fold), the compile-share pole (→ rust_perf entries_74 — **the plan's `ane-entry-point-weight-share-verify-per-runtime` target does NOT exist: verdict-stage mis-reference recorded, never invented**), the pad-stride pole (→ plane-row-pitch), the census primitive (→ compile-cache-cap), the composition silent-wrong gate (→ int8-matmul-silent-wrong). **T0: HEAD == pin at re-clone, tip UNMOVED, anchors re-verified same-sha. T0b: the fail-closed framing VERIFIED in amended form — graph-layer typed Unsupported* refusals + memoized fail-closed probes; `IrError::Lowering` is a DEAD VARIANT (zero construction sites), no rule cites it.** Fixture lane = the ane corpus shape arms (no standalone rustc fixture dir — the B399/B401 convention): 8 arms landed and executed green (129 ane tests 0 fail; ORIGINAL Rust shapes, syn-parse green over all 29 entries). Score-bench/freeze NOT owed (zero clippy_lints delta, zero new rust_perf rows). The heavy gate battery ran at the sibling gate-i1291 exclusive's quiet-window discipline (light ane suite beside it in the isolated target; the full battery + pins_manifest --write at the quiet window — the landing row carries the status). Doc-sync: AGENTS ane head + README row + .docs/11_domains standing total + .docs/12_ane/ecosystem.md substrate facts. `.raw/ane-cgtools` removed at close.

## 2026-12-01 — Issue 263 CLOSED LANDED (file removed): i722 T1 (the `ev:` landing-evidence capture writer) LANDED `eead6660fc9` 2026-11-29 — AGENTS.md carries the record; T2 is train-side, spec-complete, now CLAIMED in train 722 (zed-063355c6@amo). Folded by the lease sweep (the lapsed T1 lease covered completed work)

## 2026-11-28 — Issue 262 CLOSED LANDED (zed-r1262@amo, `5b233814` + `119b62a1`, file removed): the let-chain mis-heal class closed on BOTH emission surfaces

The 1254-lane incident (an edition-2021 riir-infer bin healed into Rust-2024 let-chains, KEPT by the compile gate) decomposed into: (a) the emission half — ALREADY LANDED `dcc53e93` 2026-11-27 (the edition-gated collapsible_if fold; the 4090's global binary predates it — measured stale `build: 8a32c41d44c6` 2026-11-09 v0.5.0, the bin-age law's exact casualty); (b) the SECOND emission surface the incident could ride — the P21 oracle lane's verbatim MachineApplicable consumption had NO edition read, and its whole-file parse gate cannot see the hazard (syn parses let-chains edition-blind) — LANDED `5b233814` + the thin-posture build fix `119b62a1`: `oracle_edits(…, allow_let_chains)` declines the let-chain replacement at the oracle door BEFORE the parse gate on edition-blind postures (measured live: the manual-feed 2021 arm drops, nothing written; the 2024 arm consumes + KEPT + clippy-clean); clippy 1.99 itself only emits the collapse on a 2024 crate (measured), so the guard is hand-fed/future-clippy armor; (c) the KEPT-for-non-compiling half — ALREADY LANDED `d7a065ad` (i259 T3, verify-at-derived-required-features + the P43 audit); the incident's KEPT is the stale-binary compound. Gates: lib 4025/0, clippy -D clean, pins_manifest AGREE, clippy_feed 38/38; the maintained release-set binary rebuilt at HEAD and the repro re-verified against it. Remaining: the 4090 binary rebuild (routed as a rig job). En-route repair (blocking, pre-existing at HEAD, the plan-421 lane's, disclosed in-landing): e07965c9's 4 sec Numerics rules landed with mangled escapes in the round-to-odd concept string — the corpus did not compile under any lib test; repaired data-only + the rows[0].total pin moved 1891→1895 (the lane's stale pin). Full text: `git log --follow -- .issues/262_refine_fix_let_chain_misheal_edition2021.md`.

## 2026-11-26 — Issue 258 CLOSED LANDED (file removed): the wrong-heal `&*x`→`&x` cudarc LaunchArgs class (6× E0277, the 4090 lane)

Remedy 1 landed upstream riir-train `740cbebc` (the working-since-`2d0eab54` reborrow spelling restored on the 6 `grad_q` sites); remedy 2 landed here `6401ef1a` — the `explicit_auto_deref` kind-1 arm narrowed to REFUSE-ON-UNCERTAINTY (fires only on owned-by-construction operands or bare paths proven owned by a non-reference-init `let`; projections and unproven paths refuse; kind-2 `&**` unguarded — drops the whole borrow, no re-reference possible). Lib 4011 green + clippy -D clean at the landing; record fold `dc0a1e98`. The windows-gnu typecheck blind-spot note stays as context for that lane discussion — not a refine deliverable (the macOS gate cannot see `not(target_os = "macos")` module bodies; the 4090 build remains the only working gate). Lease `zed-d56b2230@amo` (epoch 1795716116, was-expiry 2026-11-28T12:00Z) folded at close by the lane's overflow successor. Full text: `git log --follow -- .issues/258_rulewright_arg_reborrow_rewrite_breaks_cudarc_launchargs.md`.

## 2026-11-25 — Issue 260 CLOSED (amo-idle-i260@amo, this commit): the kernel_opt G1 store's 8 fixture fails — all repaired, store re-emitted 289/289 green / 0 fail, the emit-status landing rule adopted

The B419 full-run emit had surfaced 8 fixture fails riding unrecorded since the last store emit (B400 `7276a689`): 4 pre-existing-at-HEAD (replay-group-eligibility + patch-validity-against-declared-resource-contract [entries_gpu_153, B341], accelerator-backend-first-tile-acceptance-gate [entries_gpu_154, B345], sah-tree-depth-bounded-by-traversal-stack [entries_gpu_157, B362]) + 4 from B410/B411's unrecorded landings (winograd-admission-budget-floor-routes-to-generalist + logical-reduce-width-bitcast-float-carveout [entries_gpu_166], per-row-bounds-bitmask-hoisted-loader + dilation-base-table-tap-odometer [entries_gpu_167]). Every fail was a corpus-embedded-string defect (the Issue-193 class the standing harness exists to catch) — the standalone batch preflights (`fixtures/b4XX_fixtures.rs`) were SEPARATE consistent models with their own arithmetic, and the transcription into the entries files introduced fresh bugs; the drift claim verified against the preflight files at triage. The 8 repairs: (1) winograd — the test's working-set constant disagreed with its own comment's arithmetic (512 KiB forces safe_n=23, not 2; 23×10 ≥ 32 so the floor correctly fires no refusal) → `48 * 1024` matches the comment; (2) logical-reduce — `ReadType` lacked derives for `assert_eq!` → `#[derive(Clone, Copy, PartialEq, Eq, Debug)]`; (3) per-row-bounds — the masks[3] expectation mis-modeled the W mask (row (0,5,3): H taps at ih 5..7 lose kh=2 → 0b011, W taps at iw 3..5 all fit → 0b111; the axes are not symmetric) → (0b011, 0b111); (4) dilation-base — the ref arm's congruence used `(i·2·kdil − 1 + kdil·t)` (4i−1+2t) where the law's congruence (the opt's own cross-check) is `(i·str − pad + kdil·t)` (2i−1+2t), AND the expected vector was the phase sets in reverse order → signature carries str_/pad, expected `[2,5,1,4,0,3]` (the opt table's bases (2,2),(1,2),(0,2) name the same sets by first tap); (5) replay-group — `Dispatch<'a>` lacked Copy for `&[good, bad, good]` + `FallbackReason` lacked `Default` (IcbDiagnostics derives Default) → both derives; (6) patch-validity — `PatchError`/`Aspect` lacked Debug/PartialEq → derives; (7) accelerator-backend — the opt arm carried a DUPLICATE `adopt_naive` returning BackendVerdict that shadowed the ref arm's Verdict-returning twin the test's `Verdict::Accepted` pattern targets → duplicate deleted, the pair glob resolves the ref arm's (the harness's designed cross-arm shape); (8) sah-tree — the ref builder seeded `Vec::new()` so the first split aliased the root slot and the leaf branch clobbered it (the original "depth 14" was the broken linking's accident) → seed the root slot like the opt builder + the pathological split is the one-per-level peel (the opt's own "pathological peel the mock models") so the naive arm genuinely exceeds the 45 budget (~9999 deep). Validation: per-rule --filter runs green ×8; FULL `--full --emit-status` PASS — census OK, 289/289 fixture rules green / 0 FAIL / 844 parse-only / 1133 store rows; lib 4001/0 default + 4032/0 rust_perf_bench; clippy `-D` ×3 postures clean; fmt PASS; pins_manifest agrees (no count delta); Layer 5b2 retrieval suite 30/0 (incl. `retrieval_precision_regression_gate` + `fixture_counts_meet_the_issue_floor`) + the priced synth floor PASS — floors held, no re-pin. The landing-row convention note (the issue's T4): **`kernel_goat_g1 --full --emit-status` rides every corpus-touching kernel_opt landing in the same commit** — recorded in AGENTS.md (kernel_opt ledger head) + .docs/11_domains/kernel_opt.md (Corpus); the B402/B417 misses were the census half of this shape, Issue 260 closes the store half. Issue file removed per noise-reduction; full text: `git log --follow -- .issues/260_kernel_opt_g1_store_unre_emitted_six_batches.md`.

## 2026-11-25 — Issue 242 scorer lane LANDED (amo-i242-scorer@amo, `44bdd8a0`): the rule-rebuild description-fidelity audit instrument — the run stays owner-gated

The Issue-259 row's "corpus-lane follow-up" resolution rode this landing: the 6 pre-existing `--all-targets` clippy findings in `rust_perf/corpus/tests.rs` are FIXED (4 mechanical via the release rulewright — the doc-list indentation ×3 + the backtick ×1 — + the two `too_many_lines` allows per the file's own exhaustive-registration-table gate style; no pin rows added, none needed). The scorer lane itself: the `rule_rebuild_audit` opt-in feature (NOT default, NOT release set) — `src/rule_rebuild_audit.rs` + `--rule-rebuild-audit` (cap/seat/consent refusals naming their pieces; `replay` = the no-seat self-test) + `tests/rule_rebuild_audit_gates.rs` (14 hermetic gates over `FakeOracle`, incl. the renamed-equivalent posture across ALL 30 frozen rules proving the alpha normalizer + the std-macro renaming + the test-item removal on the real corpus). Verdict-negotiated design (3 rounds, AGREE-with-conditions): mandatory compile leg, alpha-primary columns never pooled, authored-tests behavioral witness (splice-fail = UNDECIDED-signature), pre-registered ranking, fence refusal, replay/hosted writer seam over `HostedExpertL4` (cap REQUIRED pre-run, effective = min(arg, env)). Pre-run census (verdict round-3 condition, dated in `assets/rule_rebuild_audit/README.md`): scoreable 30/30, UNSCOREABLE none; vacuous 24/30 per arm disclosed. Validation: gates 14/14, default lib 3998/0 (floor held), clippy `-D` clean both postures, fmt gate PASS, pins manifest agrees. The hosted RUN stays owner-gated on the credential (token + R1 row + egress consent — the gating decree's only owner class). The Issue-259 row's binary-rebuild note stands; no score-bench owed (zero clippy_lints/proposer surface — the lane is report-only over the frozen asset).

## 2026-11-25 — Issue 259 CLOSED (zed-efbee190@amo, `ad233685` + the T3 close-out): the rulewright's `while_let_on_iterator` rewrite moved an iterator the body still reached

The measured E0382 class (riir-train `aad54860`, hand-repaired `1a6a4fb8`; riir-train Issue 470 the same shape): a locally-defined `macro_rules!` whose definition tokens read the iterator (`next_str!` = `argv.next()`) expanded to a body use the `for`-move invalidated; the rule's use-check only saw direct `ExprPaths` (syn never visits into macro tokens). Three riir-train examples (feature `bonsai_clippy_l4`) stopped compiling; the compile gate missed it because the examples are required-features-gated and the batch verified default-only (the green-zero class).

Landed in two commits. **The rule fix (`ad233685`, T1+T2):** the rule declines whenever the body reaches the ident through macros (local definitions with `$`-metavariable skipping, invocation argument tokens — `println!("{}", argv)` was the same pre-existing hole — nested local-macro recursion, depth-capped) OR when anything after the loop in the enclosing fn mentions it (post-loop use, a second while-let — the same E0382 under the move; text scan + hidden macro uses). `.by_ref()` is deliberately NOT emitted: `for x in it.by_ref() { it.next(); }` compiles (probed — rustc accepts by_ref+body), but `it.by_ref()` post-loop breaks the non-`mut` `&mut I` binding shape (E0596, probed), so decline is the sound answer everywhere the ident escapes the loop head (T1's "or do not fire" branch). Sequential while-lets coordinate asymmetrically: the first refuses (the second's text is in its post-scan), the second converts (the first stayed `while let`, consuming to exhaustion — the original semantics; the mixed pair rustc-verified). Seven-fixture battery, full lib 3998/0, clippy `--lib -D` clean, fmt gate PASS, score-bench appended (heal 0.964, decline_correctness 1.0), e2e: the real incident shape fixes 0 edits byte-identically.

**The verify-posture fix (T3, the close-out commit):** a rulewright batch touching a required-features target now verifies AT that target's features, never default-only — `derive_pkg_missing_features` (the shared `manifest_gate` parser; the user's `--verify-args` set honored; escalated `--all-features` packages skipped) feeds the baseline AND every round `--features <derived>` per package; `VerifyReport.verified_features` records the proven posture and the P43 audit reads the augmented set (covered edits stop being marked unverified). A pre-broken gated baseline (pre-existing breakage in the gated targets) falls back to the invocation posture, disclosed on the new `VerifyReport.feature_fallbacks` (the i250 escalation doctrine: disclosed, never a refusal; the P43 marks stay). Healed runs print one derived-posture line beside the P43 audit. Test battery `tests/fix_verify_feature_derivation.rs` (own `[[test]] required-features` row in the same commit — the P30 discipline it exists to enforce): fake-cargo argv recording proves the derived posture, the fallback shape, and the ungated no-op; matrix 13/13; `cargo clippy --lib --features fix_verify -- -D warnings` clean. The maintained release binary rebuilt with both fixes (`--version` stamp == HEAD at push).

En-route discovery (reported, not fixed here): `src/domains/rust_perf/corpus/tests.rs` carries 6 pre-existing clippy findings under `--all-targets` (test-cfg only; the `--lib` posture is clean; tree-verified pre-existing at HEAD) — the batch lanes' "clippy -D x3 postures" do not include `--all-targets`; corpus-lane follow-up.

## 2026-11-25 — Batch 414 LANDED (plan 388): the relate storage/durability distill — rust_perf 406→412, the R1 tiered-word-set GOAT lead ParetoDominant 3/0/0 two-run stable

relatedb/relate @ `144a9c14de` Apache-2.0 — RE-PINNED at the batch T0 past the verdict pin `c20fc310`: the tip moved ONE docs-wide commit (#742, ADR frontmatter + wiki-link conversion + scripts/skills additions) that ALSO refactored commit.rs (replica encode-before-publication, `begin_commit_publication`, the admission.rs module) and checkpoint.rs (+432/-143, split + tests tree); every quote re-verified at the NEW pin, line cites corrected for the moved files. The lane was a LAPSE TAKEOVER: plan 388 staged 2026-11-18 (verdict AGREE round 3, YES A−), the predecessor lease zed-m3-relate lapsed 2026-11-25T00:00Z unexecuted (the plan-385 window it awaited cleared 11-22), folded + re-claimed by zed-b020af55@m3 03:50Z, landed same session. Batch commit `b4fc98a17` (pushed): R1 `membership-set-inline-words-tier-promote-at-seventeenth` (entries_101, layout, the BENCHABLE lead — GOAT cell `.benchmarks/166`: ParetoDominant 3/0/0 TWO-RUN stable, allocs 0/0 bytes 0/0, G-det stable ×3 both runs; PROVENANCE power=AC load=4.84 powermode=2(high) ane=ok; the ≤16-word `[u64; 16]` inline tier + the branch-free 16-lane mask probe (masked NOT sentinel-compared — word 0 is a valid payload; fixed trip count vectorises) + promote-once-at-the-17th to a presized-32 table, upward only, hasher fixed at construction; adjudicated vs entries_72 dense-id (compose on a registry) + entries_33 + entries_66 + entries_30 in-rule) + R2 `torn-tail-trim-atomic-replacement-never-truncate-in-place` + R3 `tolerated-tail-taxonomy-active-only-integrity-tolerance` (the four-regime decision table; ADR-0114's never-trim-undecodable law) + R4 `group-flush-barrier-latch-skip-synced-segment-barrier` (the `synced` latch; in-rule vs entries_08's barrier-BATCHING axis both directions) + R5 `hasher-choice-by-key-provenance-not-habit` (the seeded-FxHash rejection: Fx compresses through fixed constants BEFORE the seed) + R6 `checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound` (ADR-0183: the manifest bound keeps apart files that miss one file together, else two-to-three whole-unit encodes per checkpoint; the measured incident 5,497 shard files / 3,704-of-4,133 fcntl) — all io/complexity suggestion-only NotBenchable-by-domain + 3 count-neutral faces on their OWNERS (entries_56 exclusive-mkdir += the exclusive-temp/close-before-rename file twin [ADR-0098]; entries_75 pack-store-gc += the manifest-proof face [ADR-0089]; the fxhashmap proposer doc += the seeded-Fx-rejected annotation). Seeds the WAL/durability-integrity family 2→8 members. Fixtures b414_perf 6/6 standalone-compiled AND executed pre-entry (debug AND -O, ZERO warnings; the gate caught THREE arm defects: the F4 counter-erasure bug — rotate replaced the LogFile carrying the counters; the F6 encode-count model error — the honest model broken 3 encodes/cycle vs bounded 2; the F4 relaxed-rotate expectation — the relaxed rotation skips BOTH the tail barrier and the header sync). Gates: lib 4166/0 batch posture + 3988/0 default, clippy -D ×3 postures clean, fmt clean, pins_manifest --write (412/143/269) + prose agree, count web one-landing (AGENTS + README + rust_perf.md + health_views 412/1814 + the kernel-side witness + five batch-gate re-pins + two annotated-census pins 361), numbering + lease-lint clean. Score-bench/freeze NOT owed (zero clippy_lints delta); release-set binary rebuild disclosed to the next maintained-binary lane. Teardown in-landing: .raw/relate + /tmp/plan388 + the fixture binaries removed. Plan 388 CLOSED, lease folded in-session. Session: zed-b020af55@m3, epoch 1795578675

## 2026-11-24 — Batch 408 LANDED (Plan 407): the TKCC road-blog transcription — rust_perf 393→396 + 5 count-neutral kernel faces

together.ai/blog/road-to-together-compiler (2026-11-16, POST-ONLY — the URL the pin per the B353/B363 live-fetch precedent; every quote byte-verified against the live text at T0). rust_perf +3 measurement-honesty, all suggestion-only NotBenchable (`entries_98`): `benchmark-input-distribution-realism` (zeros AND randoms are BOTH lies in opposite directions; embedding zero-ids 2.1× fast, MoE grouped-GEMM 4–21%, top-k histogram 20 µs→62 ms; the workload face live-found at T0 unstaged-disclosed: freezing +10–26% at batch / −49% at batch-1) + `isolated-bench-cache-state-vs-live` (flushed isolated benches 39–58% slower than live, the four-row witness; select in-situ, report both) + `harness-overhead-contaminates-us-kernels` (THIN-BUT-KEPT: a no-GPU-work op reads 2.5 µs, readings exceed Nsight by ~3.6 µs, the Triton-over-cuBLAS pick shipped −15%; in-floor selections refuse). kernel_opt count-NEUTRAL +5 faces: gpu_23 (fine-grained wait-before-first-read 98% recovery + the barrier census 3-full+1-effectively-full+1-fine), gpu_111 (the sync-cost ns decomposition; megakernel 646/795 vs graphs+PDL 645/642 — worse on B200's dual die), gpu_57 (the split-from-fused POSITIVE pole: K3 copy-engine +6.9%, MegaMoE +17%; the preloading costs: 1.3 µs loader-warp spin, the 2.2 µs bandwidth-saturated wash), gpu_44 (the fixed-launch-envelope 1.2–1.5× GEMM cliff, tcgen05 exempt), gpu_156 (the icache-thrash disease). TWO staging corrections carried: the 13–38%-experts datum NOT re-verifiable in the live text — dropped; the barrier census paraphrase sharpened. Fixtures b408_fixtures 10/10 standalone-compiled AND executed pre-entry (debug AND -O; the gate caught five arm defects: the -O constant-fold of the heavy op, the F2 posture-variant output divergence, the F1 mid-bin break + L1-resident tamper table, the F3 tie-counting flip). Count web one-landing: pins_manifest --write (393→396, notbenchable 251→254), README/AGENTS/.docs/health_views/corpus-tests pins (annotated 342→345 ×2 + the serde pin, corpus totals 393→396 ×6 + the kernel-side pin, the tree total 1780→1783), 3976/3976 lib GREEN, clippy -D GREEN, fmt clean. gen-1 score-bench #257 FLAT (heal 0.9643 / created 0.0179 / edits 70); freeze gen2 (49 s) + gen3 (19 s) e2es PASS no table movement. Two scratch probes left by a sibling lane (.tmp_i005_*.py) untouched. Session: zed-amo-i407@amo, 1795480316

## 2026-11-20 — Issue 254 CLOSED WATCH-ROW (file removed): lepski-cascade per-span adaptive K — kill-check against Bench 141 fired NO-GAIN at current scale

The kill-check resolved per the issue's own fork. **Cost axis: adaptive K cannot move it at today's sizes** — corpus is 8–1093 rules/domain (pins_manifest at close; Bench 141 measured 112–1073, same picture) vs the ~32k-bucket LSA crossover 30× away; the prefix form keeps ONE retrieval at K_max (the incumbent fixed-K fan-out's retrieval, unchanged) and only ADDS σ̂ (bulk MAD over ranked scores) + O(log n) prefix folds to a non-binding axis. The saturation-overhead shape was already MEASURED upstream — katgpt-rs Issue 1229 PoC G2 FAIL: end-to-end vs fixed-K_max 0.591/0.910/1.027 at n=64/256/1024, k̂ saturating at grid-max at n=1024 so "nothing is saved to pay for the σ̂ selections" (route-only overhead +6.7–11%, stays opt-in, no promotion). The heal corpus would saturate identically: the global K≥6 floor is set by QUALITY (K-sweep ≈52% mass), not cost, so spans want K_max on average and k̂ → K_max. **Quality axis: no demonstrated headroom on the heal corpus** — the fixed-K incumbent passes every pinned retrieval floor (re-verified at Batch 376's landing: 30/30); Research 681 itself grades prefix-truncated scoring on corpus surfaces as an unverified HYPOTHESIS; the only G3 cell (paired heal-success vs fixed-K) exists as the parked reflex consumer (riir-reflex Issue 130, unclaimed, needs a quiet rig). **Re-open triggers (watch, never tasks until fired):** (a) SCALE — rules/domain approaching the ~32k crossover (the standing Bench 141 item-F trigger; dense-write advantage inverts and per-span depth becomes cost-relevant); (b) QUALITY — a reflex Issue 130 G3 PASS on the corpus-is-the-model serving surface, which revives the heal-lane case with the same `katgpt_core::lepski_cascade` primitive (wire, never fork). Secondary watch carried from the issue: `elo_k_eff` per-rule adaptive evidence floors (n_floor 16 → widen while successive Beta-LCB estimates shift ≤ τ̂, Research 681 §2.3(b)) — rides the same triggers. No corpus change, no benches owed (report-only adjudication). Full file life: `git log --follow -- .issues/254_lepski_cascade_per_span_adaptive_k.md`. Lease zed-m3-i254kill@m3, 1795200165 — folded at close, kill-check executed in-session. Session: zed-m3-i254kill@m3, epoch 1795200165

## 2026-11-20 — Issue 188 CLOSED MOOT (file removed): the normal-user migrate lane parked out by the pivot; T1–T4 + the leaf follow-up stood, T0/T5 never fired

Owner call "staled, all done" — verified and closed. LANDED and standing at HEAD: T1–T4 `6a319e22` + `3cd516a1` (bare `cargo refine migrate` = the device-flow-offered normal flow, the Issue-146 provider-bind automatic on a `.keys` miss, browser-first venue, `tests/kat_migrate_normal_gates` 9/9) plus the leaf re-export follow-up (riir-auth `8637810` + riir-kat `9321f28` + refine `15d9aa54` — the issue's `befb39d7` was a pre-rebase prose hash; landed shape verified on disk: `src/kat_migrate_normal.rs` calls the leaf's `ssh_picker::keys_body_lists`, the local `.keys` parser + `CLIENT_ID_ENV` literal retired). T0 (the owner's one-minute Enable Device Flow tick) was never spent — probed `device_flow_disabled` 2026-11-04 (`1b14d38ef`); T5 (devnet rehearsal) stayed blocked on it and never ran. The park's world then disappeared twice: mainnet frozen (issue 175 removed 2026-10-31, routine rotation routed to the riir-ai plan 302 re-genesis ceremony) and the 192 public-goods pivot LANDED + CLOSED 2026-11-10 (`1046966c4`, "no more mainnet") — both of the park's reopen triggers required an owner mainnet un-freeze the pivot retired. The park itself was the delegated-verdict record `8128454e8` (zed-m3-ownverdict, 2026-10-30). The device-flow + provider-bind machinery stays live substrate (riir-auth `provider_login`, the leaf re-exports); a future account rotation re-plans fresh from the re-genesis ceremony. `.proposals/026`'s "issue 188 carries the un-freeze note" line now resolves through git history to this record. Full file life: `git log --follow -- .issues/188_migrate_normal_user_flow_device_login.md`. Session: zed-m3-i188close, 1795172218

## 2026-11-20 — Batch 374 LANDED (plan 390): the laya re-distill — rust_perf 369→373 + sec 77→79, the R1 batching GOAT lead ParetoDominant 3/0/0 two-run stable

NandhaKishorM/laya @ `416dd9ed` Apache-2.0 (2 commits past the v0.5.0 tag — Research 425's "0.4.35" label corrected at T0; T0 two reader subagents, 25 quotes byte-verified, 8 record corrections carried into the research note's status line). Batch commit `17b6782c1`: R1 `batch-mixed-length-pads-to-longest-group-by-length` (entries_87, complexity, BENCHABLE — GOAT cell `.benchmarks/163`: ParetoDominant 3/0/0 TWO-RUN STABLE 6.08×/5.88×/5.81× at [1K,16K,256K], uniform control Ties, G-det stable ×3, alloc axis disclosed as the sort's index-vector price; box AC, powermode 2, no competing cargo) + R2 `confidence-threshold-bucketed-by-answer-shape` (measurement-honesty, the R3 tri-state face folded in-notes) + R5 `long-doc-window-aggregation-picks-deciding-window` (complexity) + R6 `budget-room-from-constructed-artifact-not-configured-cap` (measurement-honesty, the `len_derived` genus's budget face) + R8 `request-amplification-guard-before-expensive-path` + R9 `callable-naming-wire-fields-refused-not-dropped` (sec InputValidation) + R4 port-parity face on `gateway-type-forces-security-check` + R10 calibration-fallback face on `capacity-exceeded-silent-fallback-not-refusal`. R7 unicode-parity honest T0 DROP (thin — the standalone fixture cannot pull the parity crate). R9's "(face)" annotation corrected at authoring (no host owned refuse-not-drop — its own rule, disclosed). Fixtures b374 18 arms standalone-compiled AND executed pre-entry. Gates: 4462/3935/4431/1080 across postures, clippy -D clean, fmt PASS, pins_manifest --write in-landing, count web one-landing, numbering + dual-allocation clean. The T9 pin-refresh disposition resolved by this lane pre-batch (reflex 128 PIN HELD, `a1fc4a5a`/`17463a3d`). The T0 unread sweep's 7 tier-1 candidates staged to the queue snapshot for the next batch. Lease folded with plan 390: zed-6ef0ba37@m3, 1795173677, closed in-session.

## 2026-11-20 — Issue 190 CLOSED DONE (file removed): the Mozilla Human-Scale AI Incubator proposal SUBMITTED (owner, deadline day)

Owner reported the proposal in on 2026-11-20; the T10 HOLD receipts (benches 152 + 159: crates.io 25 dl, dist 2★, zero external issues/PRs, zero T4 sign-ups, consult unsent) stood as the decision record and the submit-anyway override was exercised at the T8 moment. Every remaining owner-side leg is moot post-submission: T4 send, T5 entity, T7 consult, T8 prose, T12/T13 Posture-B verifications. Landed and standing at HEAD: T3 evidence pack (`.docs/01_orientation/mozilla_evidence_pack.md`), T14 regular bar (bench 123 + `scripts/charitable_gate.sh` at `dd3efe8c`) + T14a/T14b (`e7cf72ea`/`a96a293f`), T11 repo-free (2026-11-03), T9 one-proposal scope (rethink Proposal 005 parked), T1/T2 decided (issue 192 records). Standing artifacts: the readiness playbook (`.docs/01_orientation/mozilla_grant_readiness.md` — task-issue link repointed at git history, SUBMITTED status line added), Proposal 025 (the submitted application), benches 123/152/159, plan 324 residual site work (T2.1/T2.3 + the gen2 deploy, product-side). Decision notice late Feb 2027; a shortlist re-plans fresh (full application + T5 entity docs), no issue file held open. Full file life: `git log --follow -- .issues/190_mozilla_grant_readiness_gaps.md`. Session: zed-m3-i190close, 1795172493
## 2026-11-20 — Issue 221 CLOSED (file removed): crates.io lane + old-lane deprecation complete; P4 ruled KEEP

The full arc landed 2026-11-09→11: katplane/ragplane vendoring (the default build resolves zero private deps) → the 9/9 katgpt publish cascade → cargo-refine 0.5.0/0.5.1 on crates.io (→ `riir-refine` per issue 244) → deprecation steps P4-agent/P5/P6/P7. The last owner row — P4 step 1, the binary-lane retire-vs-keep — was RULED by delegated verdict `d9c2bb28` 2026-11-18 (issue commit `33513103`): **KEEP, secondary-but-functional**; the single retire trigger is CAPABILITY PARITY (the crates.io build carrying the contribution tier — `points`/`net`/`seat_rerank` — AND a self-update equivalent), never a release count; the homebrew-shadow + install-probe hazard guards stay tracked while both lanes coexist. The tap/bucket freeze-archive row is MOOTED by KEEP (archiving them would break the coexisting secondary lane). At close, verdict-round-2 decision D6 executed (the EULA retires at P4 — binaries built from MIT source cannot take rights back): `release/LICENSE.md` deleted `6ab8ffc6`; `release.yml` + `manual_release.sh` stage the root MIT LICENSE beside THIRD_PARTY_LICENSES.md (the cargo-about accepted-licence gate remains the bundled-dep compat check D6 asked for); `about.toml` + `Cargo.toml` comments flipped to the landed state.

## 2026-11-20 — Issue 252 CLOSED: blueprint strata `written` undercount (katgpt-rs-93@amo)

Under a verify run the blueprint row took `strata[rule].written` and `outcomes.edits_written` from `fixstat_rules`, which counts only KEPT edits (it feeds the stats lane as applied fixes, and that use is unchanged), while `reverted` came from `report.reverted`. All-reverted rules therefore read `written: 0` (11 strata in 7 runs fleet-wide). The fix derives both counts from ONE source, `blueprint::verify_rule_counts` over the verify batch and its per-file revert state (the same state `kept` uses), so `reverted ≤ written` per rule by construction. `(whole file)` stays a per-file marker. `ROW_VERSION` is now 2; rows before it carry the undercount. Unit pin `verify_rule_counts_written_covers_reverted`; clippy clean at the installed binary's feature set and at a no-`fix_verify` posture. Bench 162 got a correction note (revert share 34.9%, not 53.5%; the T1a FAIL stands). Lease katgpt-rs-93@amo, 1795120000, expires 2026-11-22T00:00:00Z — folded at close.

## 2026-11-18 — Batch 372 LANDED (Plan 310 / Research 349): the infinity tokio-family rust_perf distill

rust_perf 365 → 369 (`entries_86`, hydro-project/infinity @ `1abc6fcff` Apache-2.0, clone read at the pin): `closed-channel-select-arm-gate` + `inline-actor-futures-pool-not-spawn-per-actor` (with the no-yield-idle-recheck rider + the recv-drain face completing the wake-economics triangle) + `defer-deferrable-inputs-while-work-in-flight` (concurrency, suggestion-only) + `streamed-chunk-tail-coalesce-kind-gated` (allocation, the BENCHABLE GOAT lead — the kind-gated tail-extend coalesce, alloc-axis bars pre-registered) + 2 count-neutral faces (cancel-sender-registration on the entries_06 oneshot host; stopped-thread admission on the entries_44 host) + the honest DROP of the dedup-ID discrimination candidate. Fixtures b372 12/12 pre-entry (the gate caught the wake-per-wave model among three arm defects). Full record: the .distill/001 Batch-372 row + the plan.
- The B371-R1 wip debts repaired en-route (disclosed, attributed): the default-posture compile break (entries_85's bench-spec fn ungated vs the cfg-gated bench mod — E0433 at HEAD) + its CRLF line endings (fmt-normalized, content-neutral) + the three stale count pins (annotated/benchable-message/kernel-witness/health-total, each repaired to measured truth with the chain).

## 2026-11-18 — Issue 246 CLOSED LANDED (file removed): `--help-all` no longer names verbs the build refuses — usage_text rows cfg-gated

**246 — help-all names kat_service/points verbs in builds that lack the features** (found gating the generated agent skill, the 244 follow-up): `usage_text()`'s verb rows were unconditional, so every build's `--help-all` advertised commands its own binary refuses into the build stamp's exit-2 (the user-facing `--help` had been gated since the 190 T14b discipline; `usage_text` predated it). **The fix gates every verb row to its runtime feature set** (`src/bin/heal.rs` — 19 cfg-gated fragments, row bytes unchanged, visibility only): kat_service rows (`--info`, login/account verb+detailed rows, claim + `--tx`, `sync --export`, the config rows + `--net`, `--key`), kat_transport rows (refill verb + `--refill`/`--refill-wait`, stake/vote/unstake/pay/topup/buy, the `kat`/totp/migrate rows, tuna, faucet/wetrun, the sync push row), `any(points, kat_transport)` (update verb+detailed row), `all(kat_service, score_bench)` (`--candidates`, matching its dispatch refusal), `admin` (get|send), `all(kat_transport, clippy_verify, latent_retrieval)` (replay). offline/online/off/on stay unconditional (the Plan 342 posture verbs — the only truly ungated commands). **Correction to the issue's original note:** it listed update/sync/config as ungated, but the runtime refuses all three outside the kat/points postures (`Update|Sync` refuse kat_transport in the kat match; `config` refuses kat_service at dispatch) — the gates follow the runtime, not the note. The verb-first law pipe drops `refill` (still declared by its gated verb row, so the generator's cfg-independent source scan + two-sided adjudication are unchanged — dump-verbs byte-identical). `tests/agent_skill_md_fresh.rs`'s `OPS_EXEMPT` (the 20 ops verbs the public skill omits but help-all printed) deleted with the wart — the binary help surface is now a strict subset of the skill with no exemption list. **Validated by byte-parity**: at `latent_retrieval,kat_service,kat_transport,admin,score_bench,clippy_verify` the new `--help-all` is byte-identical to HEAD's except the one designed pipe line; at latent-only it prints ZERO ops verbs and zero kat/tuna words (the charitable output bar now holds on --help-all too). Gates: agent_skill_md_fresh 5/5 + heal_usage_flag_parity 3/3 (latent), clippy clean on the touched surfaces; the tree-wide `-D warnings` reds (rust_perf corpus tests + the ane_pregate_g2 E0432) are pre-existing on HEAD, identical in a clean HEAD worktree. **Numbering note:** first filed as `.issues/245_help_all_…` the same day a 4090 session allocated 245 for the co-fire PoC (closed NEGATIVE-sparse, Bench 161) — renumbered 246 before close so each number keeps one holder per stem; highwater 246→247 rides this commit (the allocate-and-close counter witness).

## 2026-11-18 — Issue 244 CLOSED (file removed): install name `cargo-refine` → `riir-refine` on crates.io, Homebrew and Scoop

`refine` is taken on crates.io (rsalmei's file renamer) and in homebrew-core (a grammar checker); `riir-refine` was free. The binary stays `cargo-refine`, so `cargo refine` is unchanged. The publish surgery now sets the package name (`NAME=riir-refine`) and the binary name (`BIN=cargo-refine`) separately (`adf946bb`).
- crates.io: `riir-refine` 0.5.2 (0.5.1 tree + hint, tag `cratesio-riir-refine-0.5.2`/`5eb86299`), then **0.6.0 from develop** (`9913bcc5`, tag `cratesio-riir-refine-0.6.0`) after the katgpt cascade katgpt-core 0.6.0 + types 0.3.1 / sense 0.3.1 / micro-belief 0.2.3 / assign 0.1.1 (katgpt-rs `fd36af96c`, semver-checks-chosen: core had 5 majors). Pointer `cargo-refine` 0.5.3 tells legacy installs to run `cargo install --force riir-refine`. Install tests on amo are green for both releases.
- Publish from amo, not m3: m3 uploads at 218 KB/s, so a 7 MB crate takes about 32 s, and crates.io's 30 s Heroku limit returns 408. The token stays sealed on m3; Touch ID `exec` pipes it over ssh stdin. `p1-cascade` was re-sealed with `riir-refine` in its crate scope after a 403. Scope probe 2026-11-18 (owner ask): the sealed token is UNSCOPED in effect — a publish-new probe against a nonexistent crate (metadata deliberately missing description+license, the server check that runs AFTER auth and BEFORE the create transaction) returned 400 missing-metadata, i.e. auth passed — the token CAN publish new crates; if crate-scoping is wanted it must be set dashboard-side at the next re-seal.
- Homebrew: tap `Formula/riir-refine.rb` + `formula_renames.json` (`4ae9879`); Scoop: `bucket/riir-refine.json` + `deprecated/cargo-refine.json` (`836e422`); dist repo `a6c8da1`/`5ed711b`; release lane writes the new names (`3c56e457`). T10 verified landed on the remote scoop-bucket 2026-11-18 (the hand-off summary's open-T10 claim was stale); residue fix scoop-bucket `876bafb` (deprecated note → `cargo install riir-refine`, autoupdate v-tag prefix + SHA256SUMS hash line; pinned 0.5.0 rows untouched — v0.5.0 is still the latest binary release, everything newer ships via crates.io).
- Site: refine.riir.ai deploys `35da7018` + `3e8d51dc` (riir-dapps bench 018); the copy contract exempts the exact word `riir-refine`.

## 2026-11-18 — Batch 369 LANDED (Plan 384 / Research 417): the sybil inference-optimisation-skill measurement-honesty distill

rust_perf 358 -> 364 (entries_84: token-count-from-authoritative-counter-not-stream-chunks the A− lead + degenerate-output-invalidates-throughput-claim + gpu-residency-summed-beyond-process-and-cgroup-accounting + specdec-composite-decomposed-into-per-step-time-and-accepted-length + unique-prompts-defeat-prefix-cache-and-cold-warm-reported-separately + work-removed-build-is-not-a-valid-lower-bound, sybil-solutions/inference-optimisation-skill @ fda968e7 MIT — ALL suggestion-only NotBenchable bench_spec None, the metric-mismatch class); +3 count-neutral FACES (local-drift + warmup-discard halves onto wall-clock-ungated-shared-ci-noise-floor entries_79, input-pinning half onto aa-control-prices-the-fidelity-instrument entries_08); fixtures b369 26 arms standalone; retrieval floors 30/0 HELD (router-annotation floor re-derived per its own Plan-030 convention: 105/188 = 55.9%, floor 100/188); lane-intel OFFERED never auto-applied (specdec ceiling-template + draft-vocab-pruning → 1179, gated on 1183's owner verdict). THE SHARED LANDING: the corpus/fixture/count-web content landed inside the batch-370 landing commit 29e264366 (the batch-370 kernel lane carried both lanes' coordinated staged sets, disclosed on both plans + the queue snapshot; the count web merged there — health_views 1696→1702 carries BOTH halves). Plan 384 closed a2f82a5f102 (post-handoff); T0/T1 re-verified at landing HEAD (dedup zero owners, six axes).

## 2026-11-18 — Batch 370 LANDED (Plan 383 / Research 415): the mlx-learn certified-KNN + compensated-numerics kernel_opt distill + the sec clamp-accounting transcription

kernel_opt 1089 -> 1093 (entries_gpu_158: certified-prefilter-omission-bound-escalate-exact + device-fp64-absent-two-float-compensated-accumulation + exact-ordering-escalating-precision-ladder + overflow-guard-authoritative-sum-repair-after-loop, tabulai/mlx-learn @ 07054ce3 Apache-2.0) + sec 76 -> 77 (clamp-emits-tail-error-term); +2 count-neutral faces (B105 output-verify arm + B111 decisive-axis/both-counts/class-exclusion arm); fixtures 17/17 + 4/4 standalone; retrieval floors 30/0 HELD; the batch staged nominal 369, RENUMBERED 370 pre-landing (the plan-384 sybil lane allocated 369 first-push, 76811c50 — first-allocation wins); NC2/NC3 dropped at authoring; six T0 citation corrections carried (full record: the snapshot landing block + Plan 383 + Research 415).

## 2026-11-16 — Issue 239 CLOSED (adjudicated dead, file removed): the cond-geometry diagnostic axes never wire here — axis (i) DEMOTED by the Plan 638 T2.7 upstream verdict, axis (ii) folded into Issue 222's T2 unblock (a)

Verdict (delegated 2 rounds AGREE, katgpt-rs Plan 638 T2.7): at the genuinely-curved decision arm BOTH the `cond_id` two-ball form AND the spectral incumbents fail (incumbents mis-order PR 7.53→11.11; cond_id d̂_B 8.86 vs the 4-plant at n=128) — no complementary signal on any shape measured. The primitives stay landed katgpt-core-side (`estimators`-gated, `3eb1cb713`); axis (i) re-opens only under Plan 638's 4 recorded triggers. Axis (ii) — the batch_diversity cond-ID ratio rider — was always gated on a richer rule embedding, the SAME condition as Issue 222 T2's unblock (a); the rider's intent preserved as a fold line in 222's T2 row. Source chain: Research 675 (arXiv:2608.25166) → Plan 638 → this issue (the refine-side consumer record; never had code here). Removed per the noise-reduction rule; full life `git log --follow -- .issues/239_cond_geometry_diagnostic_axes.md`. Session: amo-idle-i239, 2026-11-16.

## 2026-11-14 — Plan 377 LANDED: the `ane` domain + `ane_pregate` — the owner's two-pass ask ("code scan for ane first pass before apply second pass like kernel")

The owner's call converted Research 409's kernel_opt routing: ANE is now the EIGHTH retrieval domain (`DomainId::Ane`, `DomainMask` u8 bit 7 — the const guard pins the ceiling; `ALL` built by a const fold, the u32-cast spelling refused by `cast_possible_truncation`). Seed = the six Research-409 candidates (R1 fixed-window-mask-stateless-streaming B+ two-source lead + R2–R6), suggestion-only, `NotBenchable-by-domain` disclosed in every rule's notes, parse-only validator, no proposers, zero new deps; eval fixtures + router-eval + demonstrability T3_DOMAINS[9] + pins manifest `ane_rules: 6` + the `--info` corpus row (🧠 ane). The pregate (`ane_pregate` = ["ane"]): ONE recall-biased scan per file — 10 pinned CoreML/ANE needles + `neural engine` prose + the BOUNDARY word `ane` (letter-boundary-checked; `lane`/`plane` never signal) + the path-word signal — then the domain joins the fan-out only on signal-line ± 24 spans; `span_allow` widened to two gates with the same empty-set fallback; `RIIR_ANE_PREGATE=0` DEMOTE-only from birth; `--domain ane` bypass. NOT promoted (the G2 cost leg is pre-registered in Plan 377 P2.1, unrun). Gates: clippy −D warnings at no-default/default/ane/lone/ane_pregate+latent/all-features (0 NEW warnings — the all-features pre-existing set verified by a −u stash A/B), lib tests 3908 default / 4548 wide posture (defaults+ane_pregate+latent+kernel+sec, 1220 s wall — Issue 238 filed on the wall time), deny gate PASS, pins manifest regenerated (ane_rules 6 + the concurrent Batch-362 counts), numbering PASSED.

**COEXISTENCE (the shared-checkout arc, disclosed):** the zed-m3-b362-threert Batch-362 landing (`976fde867`) landed MID-FLIGHT on this checkout — their commit explicitly staged only their write-set (HEAD-based blobs on health_views/pins_manifest carrying only their hunks, "the ane_rules hunk unstaged"), attributed the kernel-side rust_perf witness 338 re-pin to this lane ("value verified, attribution theirs"), and folded this lane's `entries_78.rs` `cache_path` repair into their landed file (the broken-test compile error that blocked every `--all-targets` lane at their wip commit `711e0c447`; the nested test-local helper is the fixed shape's identity law verbatim, disclosed in-code). This lane's landing rides cleanly on top: the ane hunks on their baseline, the manifest diff carrying BOTH counts, `active_set::KNOWN_DOMAIN_KEYS` + the path-gate parity tests extended to the second gate (the same treatment the kernel gate got at Issue 208), the eval-fixture labels verify arm, and the `too_many_lines` allows for the two surfaced-by-repair data tables (their entries_gpu_157 + their batch361 pin test).

En-route + follow-ups: Issue 238 filed (the 23-min wide-posture wall — measure per-test times, nextest isolation audit, rig routing; claimed this session); research 409 status records the owner routing decision; plan 376 redirected (the domain home moved — its remaining scope is the measured-cell hardening feeding Plan 377's fixtures); the G2 cost leg + promotion verdict stay pre-registered in Plan 377 P2 (amo, bench_preflight PROVENANCE).

## 2026-11-13 — Issue 235 CLOSED LANDED + removed: the wrong-heal class repaired — the `unnecessary_get_then_check` proposer now classifies the receiver before it splices (R1) and the gate-posture lesson is verified-covered (R2)

**R1** (the rule): the proposer gained a bounded parse-time type census (fn params, typed `let`s, consts/statics, in-file struct fields + aliases, impl `Self`) and picks the output form from it — map-like (`…Map`) heals to `contains_key` verbatim; index-like (`Vec`/`VecDeque`/slice/array) heals as the BOUNDS comparison (`i >= recv.len()` / `i < recv.len()`, complex args parenthesized, borrowed args decline); `String`/`&str` decline (`str::get` is also a char-boundary check — the comparison is not equivalent); every unresolvable receiver (the decstat casualty class) DECLINES to manual repair. 21 tests (the issue's evidence fixture `Vec<String>` + `get(usize).is_none()` never produces `contains_key`). The corpus entry is typed and unchanged; the gen-1 score re-run is byte-identical to run 252 (heal_rate 0.96428573 — corpus atoms unaffected, no regression); freeze statuses loud-and-green. The divergence is recorded in the cargo-refine skill table.

**R2** (the gate lesson, verified — the P20 disclosure already names the missing feature): the decstat file is gated by its PARENT's `#[cfg(feature = "decstat")] mod decstat_verify;` — the issue-182 module-decl spelling the audit already covers; the render augments the given `--verify-args` with the missing feature. Pinned by `module_decl_gate_partial_verify_args_names_the_missing_feature` (the exact incident shape, re-run line asserting `--features serve-encoder --features decstat`). The lesson recorded: the disclosure is report-only and was disregarded in the incident — the audit line is the pre-landing bar, not a suggestion.

En-route: the rulewright's own fix lane missed `elidable_lifetime_names` ×3 on the touched file (fixed manually) — filed to the post-mining intake. Removed per the noise-reduction rule; full life `git log --follow -- .issues/235_refine_heal_contains_key_on_vec_wrong_class.md`.

## 2026-11-13 — Batches 352 + 353 + 358 LANDED: the LoNE ANE-numerics sec distill, the FORGE Lab std memory-safety sec distill, and the splash lane-B ANE/host rust_perf transcription (6f6e0363 / 5c0dddcf / bc2e6655)

**352.** LoNE ANE-numerics (Apache-2.0, Research 395): sec 61→65 — four suggest-only Numerics-family rules (fp16-subnormal rescale, wide-reduction precision split, fused-activation expansion with the mandatory GLU-fusion adjudication, position-keyed cache mask), fixtures 15/15.

**353.** FORGE Lab std memory-safety post (CC BY 4.0, Research 397): sec 65→69 — `unsafe-invariant-panic-exposed` (PanicSafety, the lead) + two NEW TrustedImpl-family rules (call-once-keep-result, derived-property-validate) + `process-global-write-under-shared-lock` (ProcessState family); fixtures 17/17. The both-landings rebase repair `199843a1` + the issue-224 reshape incident arc (`2223646e` → revert `4d4248bf` → clean-worktree redo `391f73cb` — the shared-checkout law re-proven).

**358.** splash lane-B ANE/host rust_perf five (incoai/splash @ `cabbad27`, Research 345 lane B, Plan 369): rust_perf 322→327 (entries_74 — the memory-layout, split-calibration, lost-breaker, writeclass-partition, spin-degrade laws, all suggestion-NotBenchable); fixtures 5/5.

## 2026-11-13 — guard Layer 9 LANDED: the bin-target feature-combo compile gate (issue 231, `3c6359ea`) + housekeeping repairs

**231.** The Layer-9 gate (two scripts + guard wiring): every bin target's `required-features` set compiles under the DEFAULT posture — a required-features row naming features the bin's own build never enables compiles the binary to nothing; a narrower-than-workspace feature set downgrades the shared artifact. Allocated + closed in-commit. En-route: the run-250 frontier-snapshot row recovered (`f0d93666`), the plans checkbox hygiene pass (`e2623335`), the pins-file gate re-verified post-revert by the integrity-check lane.

## 2026-11-12 — Issue 229 CLOSED MEASURED-NEGATIVE + removed: PUCT selection withdrawn per the pre-registered decision rule (`66721278`, plan 368)

T1–T5 executed to the full pre-registration (verdict AGREE ×2 + round-1 REVISE, session a8204575). The cell: dose-response monotone (c=2.0 catastrophic +84.7% even at the oracle prior — c=0.2 the only measured-good dose, now the named hard ceiling); thin-phase regret crossover located (bar first clears at ρ* ≈ 0.544, linear interpolation); falsifiers with teeth (shuffled-prior control +103%, Entropic separation clean). The raw G2 read (+39.6%) was a forking-paths read the verdict refused; the round-1 folds (the ρ̂ instrument `examples/rho_real_stream` — Spearman +0.24 / Pearson +0.31 at N≥3, selection-bias-inflated UPPER bound; locator cells ρ ∈ {0.4,0.5,0.6}) resolved ρ̂_upper ≈ 0.31 < ρ* 0.544 ⇒ **NOT PROMOTED, §8 WITHDRAWN** — variant, scoring path, builder, constants, both harness binaries removed; BetaPosterior stays default; no zombie mode. **Re-open = a real prior ≥ ρ* ≈ 0.54 on the deployment stream (the named candidate: the seat-rerank head, Bench 119), in a NEW pre-registered cell at the c=0.2 dose ceiling — never a re-flag.** Durable: the crossover-law pricing + the ρ̂ instrument (kept as the re-open's first read). Goat-audit row RECORDED NEGATIVE (Research 396 §7). Lease folded: amo-idle-i229.

## 2026-11-11 — Issue 223 CLOSED + the fmt gate LANDED: rustfmt style-2024 is now drift-gated (guard Layer 8, `186661be8`)

T4 (the gate question, parked owner-gated) decided per the 2026-11-11 gating decree via delegated-owner verdicts: **AGREE `95ae0195`** (the decision of record, 7 binding conditions: one machine map; edition from Cargo.toml never hard-coded, never `cargo fmt --all`; inverted tripwires on record classes; blindness floors incl. missing-rustfmt blocking; sentinel untouched; drain list empty + only shrinks; AGENTS/README pointers) — plus a second session **REVISE `e2c0b216`** whose three corrections are folded (same ADOPT core). Landed: `scripts/fmt_gate.py` (batched per-chunk rustfmt `-l` — per-file spawns measured 6–17 min whole-tree, batching 42.8 s quiet / 29 s warm; per-file redo attributes refusals to their file), `scripts/fmt_exclusions.txt` (measured per-class adjudication: dot_per_row/.benchmarks/.proofs entry-dirty → tripwire ARMED; corpus/fixtures measured entry-clean-legitimate → notripwire + git history as the post-entry detector; sec/fixtures row ADDED), guard Layer 8 (sentinel untouched), AGENTS §Formatting + README pointer, 9 post-sweep drift files formatted, drain list started EMPTY. **Provenance violation found + fixed: the T3 sweep `0d7c97eb` had reformatted `src/domains/sec/fixtures/b345_fixtures.rs`** (executed-provenance; the map missed sec's path shape) — diff proven format-only, pre-sweep bytes (`a95e8c26`) RESTORED, tripwire reads it dirty again. Collision adjudication: the claim holder zed-m3-i223t4 woke at its own timed wake mid-cycle and landed the verdict half while the continuation thread (zed-a647854c) landed the gate — coordination mail both ways, the implementation yielded by the holder, ONE landing, no dueling verdict re-runs. Session: zed-a647854c@m3, 1794461335.

## 2026-11-11 — Bench 149: the plan-633 T3.2 G3 re-run under the issue-994 tie rule — ALL THREE pre-registered bars PASS

The Bench-148 store was LOST (windows never committed; m3's working-tree `.refine/` dirs gone from every probed box) — the cell's own growth loop rebuilt the store on amo: adoption-armed fix sweeps over 8 repos (64 rows / 51 accepted / 13 rejected / 17 tags; five sweeps landed as `fix:` commits in viewbridge/reflexer/dapps/neuron-db/rethink; kat/deployer/instinct revert-only). Under the T3.1 strict-`>` tie rule: (1) the α=1 endpoint tie class is EXTINCT (zero-rejection windows hold REFUSE through α=1); (2) zero tie-PROCEEDs at the default α; (3) every accepted-carrier demote REFUSES. `adoption_gate` stays opt-in — the instrument's aggregate G3-b/c/d lines still fail on mechanisms OUTSIDE the T3.1 registration (interior α-crossovers — evidence-driven, next-cell pre-registration material; thin-window noise fragility unchanged; abstain path unexercised). Instrument gained the α-flip crossover disclosure (report-only, bars byte-identical). Two runs byte-identical. Record: `.benchmarks/149_plan633_t32_g3_rerun_fresh_windows.md`; plan 633 T3.2 adjudicated + lease folded. Sessions: katgpt-rs-33@amo, 1794417000.

## 2026-11-11 — cargo-refine 0.5.0 FIRST PUBLISH to crates.io (issue 221 P3) + the site flips to the Cargo lane (P5)
## 2026-11-11 — Batch 350 LANDED: the 0sec-labs/0 sec-corpus distill (Plan 356 / Research 388, `29fc2aa3f`)

sec 51 → 56 (five suggest-only, ALL-ANNOTATED): `sql-identifier-interpolation-unallowlisted` (the corpus's FIRST SQLi rule — the identifier-position two-regime law, "you can't bind an identifier") + `predictable-rng-for-secret-material` + `ecb-block-mode-selection` + `jwt-alg-family-confusion-allowlist` (the DISABLED-vs-WRONG-allowlist adjudication in-rule) + `untrusted-content-interpolated-into-prompt` (the R6+R7 conjunction's lone survivor; NO new SecFamily) + the weak-hash co-occurrence rider face. 0sec-labs/0 @ `f7020eb2`; 6 recorded drops (R5 SSTI = an attack playbook, R7, 4 routing/annotation classes); fixtures 16/16 executed pre-entry; gates green (default 3842/0 · sec 4248/0 · clippy −D ×4 · retrieval floors 29/0 no re-pin · pins_manifest + prose same-commit · score-bench FLAT); release-set binary not owed (sec ∉ RELEASE_FEATURES). The plan's owner-GO wait DISCHARGED per the 2026-11-11 gating decree (delegated verdict AGREE, session 6a5380ae). Session: zed-m3-b350.

## 2026-11-11 — Issue 224 T1–T4 + Issue 226 CLOSED: index_cache PROMOTED to the release set (`09ee1a61`)

The per-run matcher rebuild (~1.3 s of a 1.37 s warm run) is now cached — opt-in `index_cache` (224 T1–T3): content-addressed on-disk snapshots keyed blake3 over the resolved corpus entries + retrieval config + embedder id + format versions (the leased epoch number deliberately excluded), corrupt/stale entries refuse loud and rebuild (ndb primitives first: `90ab1ba` batch index, `7e98f4a`/`658b3f5` digest-before-parse snapshot wire), per-user auto-corpus stamp (T3). T4 GOAT: G1/G2/G4 PASS, G3 FAIL as written (cold +69%) → delegated verdict restated G3, filed 226 → store-after-print + byte cap `RIIR_REFINE_INDEX_CACHE_MAX_MB` (default 256) + LRU; G3 re-cell PASS (+1.4% cold / −46% warm), corroborated ×2 (zed-9050d127's parallel cell +2.1%/−46.7%). T4 promotion: the release trio moved in lockstep (build_stamp/release.yml/manual_release.sh; Cargo/AGENTS/README rows flipped) — release set only, not bare Cargo default (the `latent_retrieval` implication; the span_shape_dispatch precedent). Demote `RIIR_REFINE_INDEX_CACHE=0`. Ships with the next release — 224 T5 (the riir-dapps hero-timeline re-capture) rides the release cut (owner credential lane; the publish itself is `cratesio_publish.sh` + owner token). Sessions: zed-amo-i224 (224) · zed-9050d127@amo (226 T1–T3) · katgpt-rs-33@amo (226 T4).

## 2026-11-11 — cargo-refine 0.5.0 FIRST PUBLISH to crates.io (issue 221 P3) + the site flips to the Cargo lane (P5)

`cargo install cargo-refine` is live: published from `origin/develop` via `scripts/cratesio_publish.sh` (registry-mode gate GREEN on amo — zero path deps, release build, package list 661, dry-run ✓; owner Touch ID, `p1-cascade` token), unblocked by katgpt-core 0.5.0 (katgpt-rs Plan 635: 414 → 278 features). refine.riir.ai install tabs by lane (riir-dapps `82b9cad`, gen2 `ffe5cf1b`); dist/tap/bucket carry the crates.io notice (`6133242`/`d2dba2e`/`8a6ec59`, templates `8fa2b35b`); BOUNDARY's "source secrecy" invariant replaced by the two-lane Distribution invariant. Patch 0.5.1 same day (issue 225: the crates.io lane marker — `--version` stamps the published commit + names the lane, the update alert gains the cargo-install route; `bbcf719e`+`191ddfa9`; install smoke green, `upgrade` routes to cargo).

## 2026-11-11 — Issue 216 CLOSED + PROMOTED: span_shape_dispatch rides the release set (Bench 144 T4 PASS ×2)
Issue file removed at this commit; full record: `.benchmarks/144_codegram_span_shape_dispatch_landing.md`.

## 2026-11-10 — issue-994 consumer half: the adoption gate's tie demote now REFUSES (producer flip, ties → incumbent)

The producer primitive flipped (`katgpt-rs` `TIE_GOES_TO_CHALLENGER = false`, delegated-owner AGREE round 1 session `4f46f545-8eb9-433f-a10a-e775957bff06`; the comparison is SELECTED by the constant — a plain `&&` would have disabled adoption entirely): ties are no-evidence windows and KEEP the incumbent, decline-first; strict improvement adopts unchanged. Consumer surface: only `demote_verdict` maps the decision — the all-rejected 0=0 tie demote (Bench 148's measured default-α harm) now refuses; readmit/seat-swap decide on `repeated`, unchanged. Landed: `src/adoption_gate.rs` refusal-predicate doc + the `adoption_gate_gates.rs` G-flip pin (Refuse, comment rewritten — decline-first correct, not a regression) + the header fixture-name row; `g1_demoting_a_pure_reject_adopts` still green (1.0 > incumbent, strict); `adoption_g3_cell` example builds clean. Pre-registered bars for the next G3 re-run live in katgpt-rs plan 633 T3.1. Pre-existing (NOT this lane's, disclosed): 4 clippy warnings at HEAD in `approx_constant.rs` ×2 + `rust_perf/corpus/tests.rs` ×2 (pedantic-implied; B349-era files, untouched here). Session: zed-m3-i994@m3.

## 2026-11-10 — #2968 lane: run-7 freeze + G-PR2 CLEARED (AGREE at `e289bc6`) — the send awaits the owner's G-PR4 go

The sccache backend-backoff PR (bench 128 / issue 218) finished its whole pre-send pipeline in one night: round-2 verdicts from BOTH sessions (213ab38b + fa1243e7) merged into one fix set and landed (per-level gate + shared deadline `8547ae4`/`74d2648`, the drop-guard timer race + Any-downcast revert `cdf65b0`, the run-6-caught Full-mode reset fix `150885e`, the client-side `get_raw` gate `30f9af0`); run 6 (battery) discarded honestly — its functional catch was real; run 7 = the freeze bench at preflight PASSED load=1.96 (two load-58/34 REFUSED probes recorded first): standalone 33.483/4.299/33.482 (7.79×), chain disk,webdav 33.658/4.589/34.209 (7.34×), invariants exact (timeouts=32 every arm, hits=16 through the outage, 3 outage GETs, `L0 (disk) timeouts:0 hits:16` / `L1 (webdav) timeouts:3` verified against raw stats JSON); body + SVG re-frozen at run-7, B1 re-closed (the "16 new tests" catch — the patch adds 17, 638+17=655 matches the gate); round-3 verdict (session 6b90f309) REVISE on 2 stale comments only → fixed `e289bc6` (comment-only delta, patch regenerated + apply-verified, clippy ci.yml:19 zero with the green-zero defended) → round 4 #Verdict AGREE, G-PR2 CLEARED. Three should-fixes recorded not-blocking (generic `gated<T>` helper, disk-share doc clause, "first probes" wording) for the maintainer conversation. Remaining: the owner's G-PR4 go (+ B9/B11 re-checks at push time). Commits `684d47bde`/`8989bad82`/`aa9b7f23a`; record dir `.benchmarks/128_mozilla_rustperf_day2/` frozen at `e289bc6`. Session: zed-m3-i218.

## 2026-11-12 — Batch 351 LANDED: the foxguard sec transcription (Plan 361 / Research 394, `15cbe3a5`) + the 227/228 fidelity close-out (`7aa938d1`, `90b99aec`)

sec 56 → 61 (`fixtures/b351_fixtures.rs`): the 0sec-labs/foxguard v0.14.1 distill (MIT OR Apache-2.0 @ `fbeab16`) — `sql-query-value-interpolation-unbound` (the VALUE-position sqlx half, bidirectional adjudication vs the B350 identifier rule) + `quantum-vulnerable-primitive-selection` (the PQ family seed: skip list, leading-word boundary law, CNSA 2.0 table; fires at home on the SSH Ed25519 surface) + `regex-backtracking-engine-untrusted-pattern` (the regex-crate-linear anti-regime) + `server-connection-without-read-timeout` (the slowloris law; per-CONNECTION vs peer-KEYED adjudication) + `open-redirect-unvalidated-target` (the route-name safe half + the constant-binding law); the R6 program-identity face + the jwt decode-without-verify honest drop; four new families seeded. Yield arc: the amo-zed-b351 lane claimed 9074fb0a, yielded unpushed to the later-pushed claim (e4289cff — the push-is-the-arbiter law), and the landing beat the verification lane's must-fix mail by ~40 seconds (a race, not an ignore). The close-out: issue 227 (D1–D7 — block descent in all four stmt-walking proposers, R3 explicit-path precedence, the R1 const-binding suppression implemented, ROUTE_BUILDERS aligned to the source five, byte_range spans, the F1 identifier-vs-value fixture pair, dead stub; fixtures 21/21) + issue 228 (D-a the feature-gated decline arm asserting unconditionally, D-b the no-default unused-macro allow, D-c the index_cache clippy trio, D-d the all-features posture — the dual-net overlap guard's 5 test skips + the kernel_route_narrow store-skip made posture-aware; all-features 5073/0 was 8 failures). The landing's T6 missed the README sec prose row (56 stale) — repaired same-commit as 227; pins manifest+prose agree; retrieval floors 29/0 re-held; score-bench run 246 appended (gen-1 SATURATED); release-set binary not owed (sec ∉ RELEASE_FEATURES, build_stamp verified). Sessions: amo-idle-i361-cargo (the claim holder) + zed-7423d19b@amo (the verification/close-out lane).

## 2026-11-10 — Batch 349 LANDED: the encoders rust_perf distill (Plan 360 / Research 393, `78e5b3113`)

rust_perf 312 → 314 (`entries_71`): `deferred-integer-lane-pooling-per-row-exponent` (MEASURED ParetoDominant 9.35×/9.28×/15.9×, allocs n→0) + `incremental-prefix-hash-wordpiece-scan` (MEASURED ParetoDominant 1.73×/2.01×/4.30×, allocs 0/0) + the pre-named rider-face fold on `ascii-run-swar-block-skip` (candidate 3's atoms owned); fixtures 9/9 executed pre-entry (three self-caught fixture defects: the u16 lane bound off-by-one — 257·255 == u16::MAX exactly, LLVM eliding the naive temp until black_box, the overlong UNK shape); gates all green (clippy ×3, retrieval 29/0 both lanes no re-pin, pins_manifest + kernel witness + health_views same-commit), score-bench #238/#239 FLAT, freeze not owed (zero clippy delta); release-set binary rebuilt + installed (`build: 78e5b31134da`, the charitable set per build_stamp). Claim `825afd9e4` (restated in the snapshot landing row — `e7e661eba`'s shared-file race deleted it) discharged. Session: zed-m3-b349.

## 2026-11-10 — Issue 192 CLOSED + removed: the public-goods pivot is LANDED; the tracker's own header said it dies on completion

All directives executed or housed: MIT on disk (`license = "MIT"` + LICENSE verified 2026-11-10); CLI surface SHIPS (join/leave/rank/info/upgrade verified live; `corpus`/`update` PARTIAL → issue 203, landed per AGENTS.md — every points-bearing build); GAP 10 vocabulary law landed 2026-11-06 (`--mine`/`--unmine` REMOVED, join/leave is the surface); GAP 11 crates.io = issue 221 (live lane); freeze residue + seal moat posture landed (T16.7/T16.8). Residue has named live homes: websites Phase 2/3 = Plan 324; page-prose class = riir-dapps 157; adoption-gate intake = issue 220. The durable model lives in Proposal 025 §"The points plane in full" — the file was the TASK TRACKER, removed per its own noise-reduction note; `mozilla_grant_readiness.md`'s inbound link repointed to HISTORY in the same commit. Claim (zed-riir-docs) expired 2026-11-03, folded. Session: amo-idle-i1191mid.

## 2026-11-09 — Batch 345 LANDED: the LocalSR distill (Plan 357 / Research 389; content carried by `a95e8c265`, record corrected `91b9f2c41`)

rust_perf 307 → 312 (`benchmark-spread-above-threshold-reports-unstable` + `macos-pressure-reads-footprint-not-rss` measurement-honesty pair + `slow-consumer-latest-value-single-slot` tokio +1 + `untrusted-download-verify-then-atomic-install` + `ui-event-stream-sampled-gate-terminal-forward`) + sec 50 → 51 (`execution-artifact-trust-ladder-before-deserialize`) + kernel_opt 1075 → 1076 (`accelerator-backend-first-tile-acceptance-gate`); HerRei/local-upscale @ `cf6f8b55` MIT; every rule bench_spec None (the metric-mismatch class). The batch content was swept into the sibling 221 lane's commit by the shared-index race — verified byte-identical, the landing record corrected in `91b9f2c41`. Session: zed-m3-localsr-b345.

## 2026-11-08 — Batch 342 LANDED: the harness-adapters/safeagents sec distill (Plan 352 / Research 385, `23155b1da`)

sec 48 → 50: `credential-material-in-command-argv` (SensitiveData — the EXPOSURE axis; the fix is the TRANSPORT, never a cleaner argv) + `egress-control-bypass-flag` (InputValidation — the CONTROL-DEFEAT axis) + 2 count-neutral faces on the spillway `read-output-trust` host (host-sanction-provenance + authored-only scoping); candidate 3 honestly dropped at authoring. huggingface/safeagents @ `0de8e22d` Apache-2.0 + atif-scan @ `0228cd9d` MIT — the agent-egress-guard family's SECOND source. Landed from the 4090 (en-route: the standing zero-risk reclaim freed 49G on E:, the B337 reuseaddr prose repaired, B341's missed fixture committed as addendum `bfb66cd3a`). Session: shikuwa-4090-b342.

## 2026-11-08 — Issue 198 CLOSED + removed (noise rule): the outcome poller fired — #2977 MERGED, ledger updated, post-mortem lives in issue 218

PR #2977 (the CACHEDIR.TAG goodwill PR) merged 2026-11-07 12:31:11Z by sylvestre (`907230be`, API-verified) — already recorded in the [bench 127](.benchmarks/127_mozilla_wetrun/README.md) ledger's MERGED poll row + the accept-rate table, and the failure-class post-mortem moved to issue 218 when it was filed the same day, so the file carried zero remaining obligations. The six-round arc stays in git history (the file's full life: `git log --follow -- .issues/198_mozilla_outbound_pr_wetrun.md`). Same commit: issue 190's stale T14 checkbox ticked (regular bar LANDED 2026-11-01 bench 123; strict bar owner-gated by the 2026-11-04 D3 verdict, status quo kept — no lane work remains).

## 2026-11-07 — Issue 214 CLOSED + removed: the kernel pregate's `@compute` needle fires (fold fix), KEPT after G5 PASS (Bench 143)

T1 `8e781fce0` (ASCII-letter-only fold; `@` rides in `NEEDLE_FIRST_BYTES` as itself; pins `at_compute_needle_signals_alone` red-before/green-after + `lone_backtick_never_signals`), T2 census `examples/kernel_pregate_census.rs` (registered walk 0 file flips / 72 span-seat self-matches; riir-shader/mmorpg-render 0/0; riir-gpu UNSEEN on m3/amo/4090), T3 G5 on bmo via the amo jump — OLD vs NEW fold, 3 interleaved rounds, added p50 ≤ 0.025 / p95 ≤ 0.403 ms/file, all PASS ⇒ `@compute` stays in `SIGNAL_NEEDLES`. Instrument: `g5_cost_math.py --code-axis` (the feature-delta guard INVERTS for a source A/B — stamps must be identical). Bench 131 annotated (appended) with the corrected effective set. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 213 CLOSED + removed: `shader_perf` PROMOTED to default + the shipped release set (DomainMask path gate; Bench 143 G2 + G3 PASS)

T1/T2 the `DomainMask` path gate (the Issue-145 `applies_to_path` contract applied BEFORE retrieval — `.rs` spans no longer pay the shader/docker/dist indexes; the needle-set design superseded pre-measurement), T3 G3 PASS `c56c11e6` (4359 external spans, applying domains rank-1 byte-identical) + G2 PASS on bmo (added p50 0.086–0.170 / p95 0.798–0.973 ms/file vs Bench 140's 1.10–1.28 / 5.30–5.92, all 3 rounds; the amo jobs were cancelled unrun — Bench 143 is the only G2 record). T4: `default` + RELEASE_FEATURES + release.yml (build + licenses) + manual_release.sh in lockstep. T5: ndb Issue 643 closed NO-promotion — `sec` stays opt-in on its own Bench 140 cost axis (no latent-leg shortcut). Session: katgpt-rs-f5.

## 2026-11-07 — Issue 215 CLOSED NEGATIVE + removed: budget-gated try-next-on-compile-fail refuted at G0 on BOTH pools (Bench 142)

G0 census, full populations (405 v2edit + 29 score-bench): `heal_with_pool` pools differ densely (0.844 / 0.966) but STRUCTURALLY — corpus snippets don't merge; the proposer member (appended last, idx 4–5) is the one that compiles → try-next K≤4 recovers 2/405 (`74c1c86e`); the production seat-lane rule-book pool (`bin/heal.rs`, builder factored to `LatentMatcher::seat_rule_book_pool` unchanged, `01fb2c1f`) differs 0.235 / 0.172 and try-next recovers 2/405 at ANY K (a failed first pick nearly always means an all-fail pool). G1–G4 never run; the outcome harvest would teach only the known "proposer compiles, snippets don't". Not shipped: a proposer-first pool REORDER (341/342 oracle-reachable at 1 compile) — no production consumer picks by pool order (seat presentation cap 8 ≥ width 6) and it would move frozen-pool BLAKE fixtures for zero measured gain. **Re-open trigger:** a consumer that picks from `heal_with_pool` BY ORDER (or a measured seat position-bias) → pre-register the proposer-first arm. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 211 CLOSED + removed: the huacnlee/cargo fork DECLINED, blaze FAIL (Bench 138/139)

Pilot measured: fork worktree amortization real only at dep-heavy scale (sge 6.95× on the 2nd worktree) with a 2.0×/3.3× first-build tax → crossover at the 3rd worktree; sccache no wall gain; the CARGO_TARGET_DIR hazard reproduced and NOT prevented by the fork (Bench 139 Part A `c26f9690`); blaze 0/14 valid arms (Part B); sha-law verified-negative on both cargos (`3f37c4a5`); hygiene residue `b43a3c32` + ndb `04fc3c8`. Delegated-owner verdict 4785a7a0: DECLINE, `cargo-hc` uninstalled. Moot rows (pre-registered adoption bars, 4090 install) dropped with the decline; the first-build-tax repro (amo `200b5b44`, curiosity-grade) moved to Bench 138 §Anomalies. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 209 CLOSED + removed: the c′ referee is a STANDING read, not a task (`.docs/10_self_evolve/corpus_referee.md`)

T1–T5 landed `a6eb6be0` + `a7307895` (certificate + telemetry/DiD state machine + `corpus_diagnose --referee/--enroll`, case #1 `hashmap-with-capacity` @ ac280021 enrolled). T6 was the only open row and it is passive accrual (last read 2026-11-07: PENDING BelowSupport 2/30, batches 3/8, controls 8) — moved to the doc's enrolled-cases table with the operating runbook; a verdict (PASS/FAIL at n ≥ 30 or UNDECIDED-by-starvation at 8/8) is recorded there + here. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 200 CLOSED + removed: the root-package workspace + fixer/trainer tier crates landed; owner acts moved to Plan 335 P2.0

C1 `4f2de6e80` (workspace + tier stub crates + Layer 5t + BOUNDARY tier law) + C2 `18ba1e644` (`fixer_regate` → fixer crate, `kat_drain` → trainer crate, surface repairs); tier KAT surfaces default-OFF. The three remaining rows were owner acts only (fixer bin name → Dist artifact under it; TUNA point-weight table, owner-armed per Proposal 025) — carried verbatim into Plan 335 as P2.0 with the design notes (onboarding UX, self-host runbook, native-only tier bins). Session: katgpt-rs-f5.

## 2026-11-06 — Batch 340 LANDED: the SPILLWAY sec+rust_perf distill (Plan 349 / Research 381, `206a9ebf1`)

rust_perf 302 → 304 (`paired-closer-precollect-gates-lazy-wildcard` — the closer-existence GATE over the lazy-wildcard scan, measured ladder 6.3×→1655×, the faked first-draft adversary caught by the fixture's own census + `rare-delimiter-anchored-token-scan` — the ANCHOR over the per-start scan, run-pole ~5e4×, the DENSE anti-regime 0.75–0.81× carried in-rule) + sec 46 → 48 (`removed-span-veto-outscopes-recovery-path` + `read-output-trust-inherits-argument-taint`); saintmachines/spillway @ `0fc9f55f` — the corpus's FIRST agent-egress-guard source; every quote byte-verified at the pin, zero corrections; T9 outbound-PR deferred (the fix is the law's restructure, in-rule). Landed via worktree rebased onto B337's `441105845`. Session: zed-m3-b340.

## 2026-11-06 — Batch 337 LANDED: the jitengine MLX/Metal kernel_opt + sec conversion (Plan 346 / Research 376, `441105845`)

kernel_opt 1068 → 1073 (`verify-parity-position-pure-grid` GOAT lead + `compiled-vs-eager-per-op-exactness-admission` + `gdn-state-snapshot-per-position-verify-early-exit` + `command-buffer-declared-input-pacing` + `compute-experts-before-router-lookup-fixup`, +5 count-neutral faces on their owners) + sec 45 → 46 (`conditional-reuseaddr-after-liveness-probe`); skydiscover-ai/jitengine @ `2c34508d` Apache-2.0; T0 caught FIVE record corrections (quotes re-verified at the pin); fixtures 6/6 executed pre-entry; score-bench #231 FLAT. Session: zed-m3-b337.

## 2026-11-06 — Issue 212 CLOSED + removed: `ruliology_search` promoted to default; `sec` + `shader_perf` FAIL the G5 cost leg and stay opt-in (Bench 140)

T1 `5f985649` (generic `scripts/g5_domain_cost.sh` + shared `g5_cost_math.py`, `kernel_goat_g5` stamps `compiled_features`, G3 arm takes a feature), T5 `76b6af81` (elo_k_eff comment re-pointed to `280f15766`; shipped-binary inert EMA learning half disclosed), T2–T4 `615744da`: sec added p50 1.95–2.16 / p95 9.18–10.31 ms per file, shader_perf p50 1.10–1.28 / p95 5.30–5.92 (ceilings 1.0/5.0, all 3 interleaved rounds FAIL; G3 byte-stable both) — axis: the domain corpus joins every `.rs` span's matcher fan-out (lever: a pregate/scope, `.wgsl`-only for shader). Measured on amo under load (bmo offline, preflight REFUSED — disclosed in Bench 140); a quiet-rig re-run is the open confirmation if a scoping lever is attempted.

## 2026-11-06 — Issue 210 CLOSED + removed: the `fix`-verb docs sweep is workspace-complete; `--fix` stays a quiet alias (no hard removal)

The last rows landed: mmorpg-remake `8fec50de` (was blocked on sibling WIP — landed from a clean develop worktree, the sibling branch untouched) + three repos the original list missed, found by the closing workspace grep: riir-ledger `f4f5bfa`, riir-llm `b1ccdb3`, riir-mmorpg-examples `d0631a2`. Re-grep: zero AGENTS.md rows teach `cargo refine --fix` (only `*-i172` scratch worktrees + dated records). The deferred `--fix` hard-removal (owner-gated #OwnerGate 1) is DECLINED, not deferred: the removal buys nothing (the flag is already untaught, the parser alias costs one arm) and breaks every pinned script/muscle memory — `--fix` stays a permanent quiet alias. Session: katgpt-rs-18.

## 2026-11-06 — Issue 191 CLOSED + removed: the kernel_opt GOAT gate is fully passed and the domain is default-on (via kernel_pregate)

Every pre-registered bar now holds: G1 248 green / 0 FAIL (Issue 193 repairs), G2 GPU-host median 1.3774 ≥ 1.06 (Bench 135; the CPU-portable axis closed with disclosure per the 11-04 D1 verdict), G3 byte-stable (`2ff3c0a61`), G4 structural, G5 utility 15/15 + cost cleared under the pregate posture (Bench 137, p95 3.99/3.44 ≤ 5.0 confirmed alone). Promotion shipped as `kernel_pregate` (25d90f2b — implies `kernel_opt`; scan-first scoping, so non-kernel files pay no latency); the stale "not promoted" `kernel_opt` Cargo.toml comment rewritten in the closing commit. Standing harnesses stay: `kernel_goat_g1`/`g2` examples + `tests/kernel_goat_g1_smoke.rs`. Session: katgpt-rs-18.

## 2026-11-06 — the kernel pregate + kernel_opt PROMOTED to default + the shipped set (Issue 208 CLOSED + removed; owner call)

Owner call, verbatim: "any gain no perf hurt must enabled by default, dont make good goat sad" — the Bench-137 composed posture (GATE+SCOPE+LINE_CAP=2+QUERY_TEXT_CAP=2048; fence cleared 1.07× headroom confirmed alone, floor 15/15) ships as the in-code defaults: `kernel_pregate` joined the crate's default features (implies `kernel_opt`) and the release set in lockstep (RELEASE_FEATURES + release.yml build line AND licenses line — dep:regex enters the shipped license graph — + manual_release.sh, pinned by the build_stamp tests, all green); the three envs became DEMOTE-ONLY (exact literal `0` restores each axis's pre-promotion behavior byte-identically; 4/4096/1024 remain accepted tunings). The 109/664 rank-1 flip class is disclosed and accepted by the same call (census 462→538/1061 cited; the non-lossy complement stays riir-neuron-db Issue 642); the real-corpus kernel-GOAT validator stays open as hygiene, not a blocker. Gates at the landing: default lib 3434/0 · flag-OFF 2352/0 · clippy −D clean (2 doc-backtick findings fixed by the rulewright, compile-gated) · build_stamp 14/14. Issue 208 removed per the noise-reduction rule (git history is the durable record). Consuming session: zed-m3-kernel-promo.

## 2026-11-05 — Batch 331 LANDED: the hindsight round-2 pool (Plan 339 / Research 368 + addendum, `40e05c069`)

rust_perf 297 → 298 (`batch-retry-ladder-classifies-failure-before-permanent-state` concurrency — classify FIRST: PROPAGATE a provider control signal at first sight, FAIL_FAST a deterministic failure, the bounded ladder for transport-shaped only) + sec 44 → 45 (`externally-authored-edits-by-id-not-counted-index` — an index the author counted from a rendered view cannot be range-validated into correctness; address by a COPIED id, validity is identity membership, never range membership); vectorize-io/hindsight @ `841979df`; pool candidates A/B confirmed drops citing Research 368's own Drops rows. Session: zed-m3-r2pool-b331.

## 2026-11-05 — Issue 191 T6 EXECUTED + CLOSED: the GPU-host G2 re-gate PASSES (Bench 130 prereg → 133 sources pin → 135 run; lease closed in-window)

The 4090 exclusive run (`67fbe2e7`; the first attempt `a419844b` FAILED AT BUILD — zero timed chunks, no prereg violation, the toolchain alignment fixed + retried same-session): correctness 23/23 PASS on CUDA, 23/23 measured (MIN_MEASURED_PAIRS=12 satisfied), **leg median 1.3774 ≥ 1.06 → the G2(GPU-host) leg PASSES**; thermal clean (49 °C idle/31.4 W → 51 °C load/122.7 W); per-rule regressions recorded, never pooled (8 pairs < 1.0: P121-A 0.0127×, P117-C 0.1219×, P125-A 0.2441×, P136-A 0.4949×; wins P135-A 459×, P134-A 44×, P112-A 39×, P138-A 37×). Both G2 legs now closed (CPU tranche-median 1.0000 disclosure stands, never re-run; the GPU-host leg the 11-04 D1 verdict re-opened is measured). `kernel_opt` STAYS opt-in: the re-campaign remains blocked on G5-cost only (Bench 129/132). Lease `zed-m3-i191t6` closed `b5ecb3456`; scratch cleaned both boxes. The 131→133 dual-allocation collision (the pregate prereg took 131 first) resolved by FIRST ALLOCATION `3d5aff179`, sources renumbered 131→133, bytes + digests untouched.

## 2026-11-05 — Issue 208 T1–T3 LANDED: the kernel pregate (Bench 131 prereg → Bench 132 run) — median leg GREEN, p95 leg FAIL, the fence stays UP

The Bench-129 named lever (b), owner-directed: `kernel_pregate = ["kernel_opt"]` (default-off) — file-level recall-biased kernel-signal detector (`.wgsl` always; `.rs` by the pinned needle set) gates the kernel domain's fan-out, ±24-line span scope inside signaled files, `--domain kernel` bypasses, detector cost counted in every ON arm. Bench 132 (Bench 131's preregistration executed, `8582b176a`): added p50 **0.191 ms (GATE) / 0.036 ms (GATE+SCOPE)** vs the flat 33.127 — the median leg flips GREEN for the first time (173×/920×) — but added p95 **FAIL 122.5/92.4 ms vs the ≤ 5.0 ceiling**, utility floor HOLDS 15/15 both arms. Fence verdict: FAIL — `kernel_opt` stays opt-in; issue 208 T4/T5 ticked, the per-span cap lever (a) promoted to T6 as the active path (lane OPEN, claim zed-m3-i208pregate exp 11-07).

## 2026-11-05 — Issue 207 RESOLVED same-session (option b): the narrow posture gets its own blended floors — the silent-drift hole closed

Found by the Issue-191 T7 validation, reproduced on CLEAN develop with T7's files reverted (byte-identical ratio both states — the adoption is retrieval-neutral). The narrow posture (kernel_route_narrow, the Bench-126 replication-only lane) labels its OWN population (172 spans vs the flat 142) and no pinned suite runs its gate, so the corpus growth since the Issue-196 pin (B323→B333) spent the flat constants' margin UNNOTICED: blended top-3 measured 156/172 (0.906977) vs the flat pin 129/142 (0.908451). Fix (option b, the structural one): `mod floors` cfg-split — narrow `BLENDED_TOP1/3/5` = 149/155/157 of 172 (measured − ONE span, the Issue-063 convention, full attribution in-code), else the flat 123/129/131 of 142; the per-domain asserts (clippy/perf/kernel) cfg'd to the flat posture only — at narrow they are disclosure rows (flat-population constants over a different labeled set; the routed pool's structural rank-1 loss is Bench 126's own R2 finding — pinning them narrow would encode the refused lane's deficit as a floor). Gates: narrow 1/0 (was 0/1) · flat 1/0 · retrieval battery 27/0 · clippy −D ×2 postures. Residual disclosed: no pinned suite runs the narrow gate (the drift hole itself) — re-arming a suite row is the owner's call. Issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-05 — Issue 191 T7 EXECUTED: the scratch-reuse twin landed, the G5-cost fence re-measured and still FAILING (Bench 129; promotion stays refused)

The riir-neuron-db Issue-642 twins (`retrieve_for_scoring_into` / `RetrievalScratch` / `DiverseScanScratch`) adopted into the per-line suggest loop (`77f7e46a9`: `SuggestScratch.retrieval`, `retrieve_scored_into` routes the scratch twin; the Issue-196 narrowed index + its diagnostic test updated; byte-identical by contract test and by measurement). Floors held at every standing posture (latent_retrieval 3036/0 · kernel_opt 3390/0 · narrow 6/0 · clippy −D ×4). Bench 129: added p50 33.127 ms flat / 37.306 narrow vs the ≤ 1.0 ms fence — the lever is −9%/−19% on a LARGER corpus+walk (Bench 126: 36.346/45.849), the remaining cost is the per-line query mass (structural: query_for + O(N) scan per line query at 1053 rules; heal.rs-class files drive p95). Per the 2026-11-04 delegated verdict D2 the ceiling is never re-registered: the fence STAYS failing, kernel_opt stays opt-in, and the re-campaign stays blocked on both G2-GPU-host (T6, parked) and G5-cost. Next lever named (per-line query cap/batch, cheaper scan key, narrowed-at-reduced-K) — a retrieval-contract design change, owner-visible. Side finding: Issue 207 (the narrow-posture blended top-3 floor decayed pre-existing on clean develop — byte-identical with/without T7). Validated in worktree `riir-refine-i191t7` (the shared tree's test posture was blocked by the sibling's in-flight Plan-342 WIP, untouched; the worktree was removed after the maintained binary was rebuilt at `77f7e46a9e6e` with the complete release set through the `~/.cargo/bin` symlink target).

## 2026-11-04 — Issue 202 CLOSED LANDED + REMOVED: the traj-store score-run toolchain axis (option a: stamp fields, key unchanged)

The 197-followup landed `c4f7ccd31` (zed-m3-issues-fixall, owner reassignment "do 10", the issue-197-takeover precedent — the foreign amo claim reassigned + discharged inside its window): `ScoreRunRow` carries `rustc_version` + `clippy_driver_version` (serde-default `None` = unknown-toolchain for pre-202 rows), `From<&HistoryRecord>` mirrors the pair verbatim (new rows stamp through the dual-write tail; the jsonl side stamped since plan-329 P4-a), and `score_runs_share_toolchain` is the store-side bucket rule (exact-pair match; `None` pools only with `None`; a clippy-only difference is its own bucket). Gates: schema-identity extended (the pair rides, pinned both directions incl. the legacy no-key decode) + the pooling G1 (truth table + store round-trip + detect_saturation anchor rule, both anchor directions); default lib 2817/0 · traj battery 49/0 · retrieval 27/0 · schema+G1 3/3 at score_bench · 47/0 all-features · clippy −D ×3 postures clean. Renumber note: this issue held 198 first (`7702625e` 2026-11-03) and lost the first-allocation COLLISION to the wetrun (`531b83af` 2026-11-02; citation_weight agreed) — the wetrun keeps 198, this file renumbered 202. Issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-04 — Issue 205 FOLDED NEGATIVE + REMOVED at its pinned base-rate gate: campaign failure decomposition (LEAP × Research 649 fusion; katgpt-rs Research 650)

The demotion law fired pre-PoC exactly as pre-registered: measured over the ENTIRE blueprint era on this box — 38 campaigns across 12 repos (2026-10-27..11-03, the lane's full history; the pinned ≥20 floor met by the whole era) — **0 witnessed refusal/loop-exhausted events**; 19 at-risk campaigns (verify posture on + edits written) kept 100% of their edits with real compile checks (≥2 each); the era's entire failure incidence is **1 benign revert** (riir-refab 10-28: the loop caught a breaking edit, reverted 1, kept 3 — the machinery SUCCEEDING, nothing left for a recovery vocabulary to do). 0% << 5% fold bar under every denominator (0/20 window, 0/38, 0/19 at-risk). Witness mapping: refusal-spawn class = `posture.verify && !verify_ran && edits>0` (exact); unverified-kept subset = `kept>0 && checks==0` (strict subset); blind spots stated — the blueprint row counts checks not check-outcomes (kept-under-failed-final-check unwitnessable) and the traj store over-counts (`verified=false` = all failures incl. benign reverts — no separative power), no `.refine/misses/` queues ever harvested (weak absence). Filed from katgpt-rs Research 650 (sweep record `e7a746274`, filing commit `52126109`, verdict round-1 REVISE addressed + round-2 AGREE session `6a18619e`); the fold outcome recorded in 650 §8 (the pre-registered kill home). Sibling issue 206 UNAFFECTED (separate referee, separate failure class); its corpus-binding module-half landed same day (see the corpus_binding entry). File-removal attribution: the `git rm` deletion was swept into the sibling batch-330 claim commit `0182f9d7e` (shared-index race — this fold commit `e2188729` carries the record; the removal diff-tree lives in the sibling's commit).

## 2026-11-04 — Issue 198 close-out + the 190/191 delegated verdicts + the 198-collision renumber (issue 198 stays OPEN on the PR poll)

Mozilla outbound wetrun Phase 1 closed: mozilla/sccache#2977 polled OPEN at round-5 head `903f0be` (five rounds: the owner REVISE→KEEP slop verdict, maintainer rounds 3/4/5 fixed + replied, Claude AGREE ×2; goodwill-only per the owner verdict — outside the campaign ledger; the four send gates bind all future sends); T7 intake landed (P113 upstream-state check + P114 walk×strict-parse sec candidate); T8 executed — Proposal 022 Status + Proposal 025 self-grade evidence lines, `.raw/mozilla-heal` removed (16 GB, the sccache clone verified at the pushed fork head first). Delegated-owner verdict (session fe55a9d0, claude_code reviewer, AGREE): D1 kernel_opt re-campaign G2 = GPU-host 4090 microbench (the CPU-G2 axis closed with the tranche-median-1.0000 disclosure; the ≥ 6% bar unchanged; three pre-registration conditions now issue 191 T6); D2 G5-cost fence kept (the ceiling never re-registered; the clearing lane = the refine-side scratch-twin adoption of riir-neuron-db Issue 642 + the registered-corpus re-measure, issue 191 T7); D3 190 T14 strict bar = status quo + the wording law ("no payment or token surface; the riir-kat secret-scanner tier is present", never "zero kat crates") + the riir-kat-internal leaf-crate strict-path option; D4 190 T2 recorded CONFIRMED-BY-ACT (`aea8e270`, issue 192 v5) with delegated ratification, owner veto noted — 190 T1 ticked as bookkeeping via issue 192's owner decision. Issue 191 T3 verified LANDED while recording (`context_notes` G1 annotation + `verify.rs` verdict-store consumption). Numbering: `198_traj_store_toolchain_key.md` renumbered → 202 (COLLISION with the wetrun issue; first-allocation decides — wetrun `531b83af` 11-02 vs traj-store `7702625e` 11-03; citation_weight agrees on direction, 5 UNRESOLVED sites disclosed; highwater → 202; the plan-329 cite moved in the same commit). 192 T16.7/T16.8 ticked (both were already done on disk).
Commits: this commit; issue 198 stays OPEN on the outcome poller.
## 2026-11-04 — Issue 201 CLOSED NEGATIVE + REMOVED: the ρ-embedder alignability lane — verdict half MATCH, savings arm FAIL (riir-reflex 106/107 + katgpt-rs 978 T5)

Verdict-reproduction half MATCH (ρ_diff(struct4)=0.4657 < 0.5 ⇒ NOT-ARMED = Bench 115's recorded refusal; ranking rows measure cleanly — struct4 ρ=0.3810, 21× above the hash4 noise baseline 0.0178; 14 single-row families excluded BY NAME; deterministic ×3). Savings arm FAIL — both ledger halves at/below the 5 ms resolution bound: the d=8 transport is too cheap to gate. Commit `25832570`, revised `e02dfa35`; session zed-b860ef72@amo; lint-clean lease folded. Consumer records: riir-reflex 106/107 (Bench 172 pair + Bench 173); katgpt-rs 978 T5 carries the cross-repo verdict (T4 promotion REFUSED — the primitive stays opt-in). Issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-04 — Issue 199 REMOVED (CLOSED 2026-11-03): the heal→rulewright coin landing + vocabulary sweep — all tiers landed; one gate residue fixed next day

The owner-deprecated "heal/healer" vocabulary swept to the three coins — **rulewright** (the product), **rulegram** (the artifact), **the refinery** (the plane) — across every doc surface: Tier A refine AGENTS/README/BOUNDARY/orientation (`771e7ad15`), the heal-seat→rerank-seat rename in instinct (`1862743`), katgpt-rs skills doc-sync/build-hygiene/research (`47e71ce78`), Tier B the 41-file deep-book + five skills sweep (`f9727c207`), the fleet-wide "## Lint fixing" header act across 16 sibling AGENTS.md files (`c6d258115`, the sibling idle lane), the coin landing in riir-ai's glossary/twinarm docs (`4d185a863`), and the KAT node-tier rows ("Rulewright client"/"rulewright-proof") on the owner call. KEEP-list (deliberately un-swept): code identifiers (`HealDomain`/`HealPipeline`/`heal()`/`heal_with_pool` — API stability, a code rename is a separate owner-gated act), metrics/history prose (`heal_rate`, recorded bench rows), MAPE-K self-healing (riir-neuron-db's autonomic-loop term), the retired record file names. One residue: the sweep reworded this repo's AGENTS.md clippy_lints row ("heals" → "drafts fixes for") without updating `scripts/pins_manifest.py`'s PROSE_SITES regex — ci_feature_guard Layer 7 red 2026-11-03→11-04, fixed `2509e797` (regex rides the new wording; counts never drifted).
Commits: `771e7ad1`, `1862743`, `47e71ce78`, `f9727c207`, `c6d258115`, `4d185a863`, residue fix `2509e797`; issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-03 — Issue 193 REMOVED (CLOSED 2026-11-01): the 65 kernel_opt fixture repairs — G1 gate clean, re-campaign path step 1 done

**Status: Resolved.** All 65 defective fixtures repaired (zero demotions, zero asserts weakened); full G1 248 green / 0 FAIL / 803 parse-only in 100.8 s, rustc 1.99.0; the G1 verdict store regenerated over the green population (`d84578aa` R6) and the close recorded with the full commit roster (`320ec193` — R3/4/5 waves E/F and the rest in the fix series 1a966e6f/a66f40a7 and siblings, all pushed 2026-11-01; lease zed-4090-193 closed). Feeds Issue 191's re-campaign path (next: the owner-gated G2-convention decision, then re-run G1+G2+G5). The file's malformed lease block (a `Claimed:` line with the close prose jammed after it — the shape `claim_lease_check --lint` reds) is removed with it.

## 2026-11-03 — Plan 329 LANDED: the Mozilla-quartet methodology port, T0b (issue 197; P4-b → issue 198)

The uniffi-checksum / sccache-mock / vet-aggregate ENGINEERING doctrines ported onto the healer (issue 197's T0b; execution reassigned to zed-m3-24c8b43a by owner directive, the amo lease superseded, agent-mail 01a19ed3). **P1** the corpus pins manifest: `scripts/pins_manifest.py` + `.benchmarks/pins_manifest.json` derived from the compiled builders (`src/pins_manifest.rs` dump test) — every count assert reads the manifest (`crate::pins_manifest::count`), the prose half gates AGENTS/README/.docs live rows, ci_feature_guard Layer 7, `--self-test` proves both red directions; first run caught README's stale "100 corpus lints" (live 112) and the kernel total's 35 duplicated re-pin sites collapsed to one manifest diff per batch (the B308 class, closed structurally). **P2** `VerifyReport.refusals: RefusalTally` (7 classes) + the `verify refusals:` roll-up + `tests/fix_verify_failure_matrix.rs` (9 arms + the two-sided completion-sentinel G1); ⛔ labeled fail-closed delta: `run_check` refuses zero-JSON output regardless of exit (the empty/garbage-success shape used to read CLEAN and keep the edit). **P3** `DOMAIN_REGISTRY` + dist/docker exemptions (deletions-only ratchet) + 5 wiring tests in `src/domains/mod.rs`. **P4-a** `HistoryRecord.{rustc_version,clippy_driver_version}` + `ToolchainVersions` capture + **generation 0 = the LEGACY UNPINNED sentinel** + the `detect_saturation` pooling split (never pool on toolchain ∨ generation); row #220 carries both versions live; the pinned row RESETS the gen-1 saturation series (1/6, honest) and an all-legacy history refuses v1 admission. **P5** audit verdict ALREADY-SATISFIED (per-entry fire+re-parse, per-rule shape goldens, BLAKE3-frozen `fixed_code`, label-drift detection — stronger than byte-snapshots; the byte lane deliberately not built). **P4-b** filed as issue 198. Gates: default lib 2807/0 · pins posture 3668/0 · matrix 11/11 · clippy −D ×4 postures 0 (three committed pre-existing lints fixed en route). Concurrent-session note: a sibling's uncommitted rustfmt-style sweep (~60 files) ran during the landing — out-of-scope files stay uncommitted; two sibling-dirty files needing lint fixes staged as HEAD+fix blobs per the shared-worktree doctrine.

## 2026-11-02 — Batch 325 LANDED: the uniffi-rs FFI-hygiene conversion (Plan 327 / Research 361; sec corpus 31 → 35)

FOUR suggest-only sec rules: `arc-refcount-across-raw-boundary` (DropLeak, the A− lead — the borrowed/consume two-regime custody law, `into_raw` round-trip suppresses, `ManuallyDrop` custody suppresses; detector `arc_raw_boundary`) · `ffi-callback-invoke-outside-lock` (Ffi — the invoke-under-live-guard cross-FFI ABBA deadlock, adjacent-distinct from `host-lock-across-reentrant-blocking-call` per the mandatory in-rule adjudication note; detector `callback_lock_invoke`) · `out-param-manuallydrop-not-maybeuninit` (Ffi — the caller-init repr(C) contract; full-write fires, partial field-init keeps MaybeUninit; detector `outparam_init_contract`) · `panic-handler-nested-catch-unwind` (PanicSafety — the handler path self-guards; detector `panic_handler_guard`). Two honest non-conversions: #5 `null-sentinel-companion-conjunction` (dropped at its own conjunction-or-demote bar — a named FFI-batch lead) + #6 `vec-promote-manuallydrop-not-forget` (thin, perf-neutral). Gates: default 2800/0 · sec 3080/0 · all-features 4466/0 (the b324-missed kernel-side rust_perf witness repaired en route 289 → 292, the B266/B271/B305 class) · clippy −D × postures · score-bench #220 FLAT (freeze NOT owed) · binary rebuild NOT owed (sec not in the release set) · retrieval floors re-pinned in-code (self-variants 35/35 top-1 — the out-param fixture's status-code return keeps it out of the catch-unwind proposer's unit-return territory; router annotation 84/195 → 85/210 at measured 90/210, the B131 sec-centroid mechanism recorded). Fixtures ORIGINAL (never uniffi source verbatim — license hygiene + binary-only rule). Claim `22ae33d8` folded to the landing commit.

## 2026-11-02 — Proposal 022 outbound fix-PR wetrun #1 SENT: mozilla/sccache PR #2977 (issue 198 open, Plan 331 — filed as Plan 329, renumbered 2026-11-03 first-allocation collision loss — bench 127 the record)

Owner-directed wetrun over the Mozilla quartet (025-grant evidence). Scan: ALL targets clippy-clean at their own posture (uniffi-rs 0/598 @ pinned 1.94.0; sccache 0 @ their CI flags @ MSRV 1.91.0; mp4parse 0; rca dormant-skip; supply-chain data-only) — the 022 mechanical gate yields zero clippy PRs, honestly. Pivot to the issue-driven lane: sccache#2975 (CACHEDIR.TAG) healed on branch `refine/cachedir-tag` @ `b97bcc0` (80 insertions, 1 file, +2 tests; tag bypasses the LRU so eviction can't delete it, and the size limit so tiny caches init); G1 at their toolchain: 598 lib tests green, their exact CI clippy flags 0 findings, fmt clean. Fork `riir-ai/sccache` (org repo-create confirmed) → **PR https://github.com/mozilla/sccache/pull/2977 open 2026-11-02T10:05Z** (mergeable: true, 0 comments at open). Distill coupling: intake P113 (upstream-STATE check for mining candidates — Research 362's A-lead was sccache's OWN landed fix); the uniffi waker lead WITHDRAWN pre-PR (RawWaker contract, not a defect). `.raw` clones stay until the PR resolves (rework posture), then T8 removes them.

## 2026-11-03 — Issues 196 + 197 REMOVED (both CLOSED with durable records): the route-narrow measured-negative + the methodology port landed

- **Issue 196 (the kernel_opt route-narrowed matcher index): CLOSED MEASURED-NEGATIVE** — Bench 126 (2026-11-02): the narrowed index FAILS the pre-registered G5 ceilings (added p50 45.8 ms vs flat's 36.3 ms vs the 1.0 ms bar) and 14/15 on the utility floor; the flag stays opt-in for replication, never default; the G5 cost fence's next lever named (substrate-side score-only retrieval, riir-neuron-db's lane). The full verdict + the two standing by-products (the embedding-dot-routing refutation 16.7% ≈ random; the K≥6 quality datum) live in AGENTS.md's `kernel_route_narrow` bullet (lease zed-riir-g5 closed 2026-11-02 in-file).
- **Issue 197 (the Mozilla-quartet methodology port): CLOSED 2026-11-03** — T0b landed (P1 pins manifest + P2 VerifyReport.refusals + P3 DOMAIN_REGISTRY + P4-a toolchain capture + P5 audit already-satisfied; P4-b filed as issue 198; verdict round 2 AGREE; execution zed-m3-24c8b43a by owner directive, the amo lease superseded via agent-mail). The full landing is the Plan-329 HISTORY row above (2026-11-03); the issue file added no fact beyond it.

Folded from `.issues/196_kernel_route_narrowed_retrieval.md` +
`.issues/197_engine_mozilla_methodology_port.md` (removed per the noise-reduction rule — the AGENTS bullet and the Plan-329 row are the durable records).
Commits: the landings (Bench 126's; `7d0752b07` for T0b), this removal.

## 2026-11-02 — Issue 197 CLOSED: the pre-existing develop reds healed (file removed per the noise-reduction rule — this row + commit `3c5004fb9` are the durable record)

T5 pin moved `rust:1.98.1-alpine` → `rust:1.99.0-alpine` (riir-chain `de1b3d9f` bumped the tag deliberately; the file's own dated-comment precedent). All-features clippy: the Issue-153 doc comment re-attached to `run_update_surface_hooks` (orphaned by the Plan 325 insert `7b8aebe51` — root cause, not lint-silence), `doc_markdown` backticked, `cast_precision_loss` house-allow. Reproducers re-run green: docker_t5_control 10/10 · all-features clippy clean · points wired posture 3018 · regime 7/7. Claim `1c0a2c671` folded to the Lease-closed row.

T5 pin moved `rust:1.98.1-alpine` → `rust:1.99.0-alpine` (riir-chain `de1b3d9f` bumped the tag deliberately; the file's own dated-comment precedent). All-features clippy: the Issue-153 doc comment re-attached to `run_update_surface_hooks` (orphaned by the Plan 325 insert `7b8aebe51` — root cause, not lint-silence), `doc_markdown` backticked, `cast_precision_loss` house-allow. Reproducers re-run green: docker_t5_control 10/10 · all-features clippy clean · points wired posture 3018 · regime 7/7. Claim `1c0a2c671` folded to the Lease-closed row.

## 2026-10-31 — Issue 175 REMOVED (mainnet frozen for refine): owner directive "no more mainnet" — the migration defers to this record + plan 302's re-genesis posture; proposal 023 status now DEFERRED-FROZEN. STANDING DIRECTIVE carried out of the file: any key ACTUALLY EXPOSED rotates NOW regardless of the freeze; routine rotation belongs to the re-genesis ceremony. Full file life: `git log --follow -- .issues/175_refine_mainnet_account_migration.md`. Part of the public-goods pivot (issue 192).

## 2026-10-30 — AGENTS.md compaction: the Role-bullet per-batch rule arcs (Batches 282–319) moved out of AGENTS.md

rust_perf: B282 Plan 286 · B283 Plan 287 · B284 Plan 288 · B288 Plan 293 · B298+B305 Plan 289 (entries_52) · B308 Plan 313 (entries_54) · B316 Plan 316 (entries_55) · B318 Plan 318 (entries_56) → 287 rules. kernel_opt: B283 Plan 287 · B284 Plan 288 · B286 Plan 291 · B288 Plan 293 · B295 Plan 300 · B296 Plan 301 (gpu_132) · B297 Plan 303 (gpu_133) · B299 Plan 304 (gpu_134) · B302 Plan 307 (gpu_135) · B303 Plan 308 (gpu_136) · B304 Plan 309 (gpu_137+138) · B307 Plan 312 (gpu_139) · B309 Plan 314 (gpu_140) · B310 Plan 315 (gpu_141) · B317 Plan 317 (gpu_142) · B319 Plan 319 (gpu_143) → 1033 rules.
Rule-by-rule arcs: the batch plans + the pre-compaction AGENTS.md at `403d72bbb703`.

## 2026-10-30 — Issue 189 tails DONE: the wire-KAT census render + the E-5 live refusal + plan-302 T1 ticked (file removed per the noise-reduction rule — plan 302 + this row are the durable record; T3b + promote stay owner-parked in plan 302)

Three tails of the Issue-175/plan-302 T-E2E battery, landed `1efc918d` (session zed-m3-189-tails): (1) the two census render sites (`kat_migrate_client.rs` …)

## 2026-10-28 — Issue 186 CLOSED: structure-grounded synthetic retrieval-eval fixtures land as `draft::eval_synth` (file removed per the noise-reduction rule — Research 339 is the durable record)

The STAIR recipe (arXiv:2609.03874 via ndb Research 311) landed tier-1: gold derives from the corpus's own structure (every span from rule R's `buggy_code` carries gold = R, zero teacher opinion), questions are three deterministic mutations (`ident-rename` / `comment-strip` / `reindent`, identity-skipped).

## 2026-10-27 — Issue 185 CLOSED: the `softmax-collapse` rule family ships with a zero-unexplained-hit workspace sweep (file removed per the noise-reduction rule — this row is the durable record)

T1–T4 (`17965377`): `sigmoid-minus-one` (MECHANICAL, `FIXABLE_SEC`: `σ(z) − 1` → `−σ(−z)`, split one-hot form, name-allowlisted σ), `softmax-onehot-collapse` + `neg-ln-softmax-prob` (suggest-only, row evidence in walk order per innermost fn), the new APPEND-ONLY `SecFamily::Numerics`, before/after fixtures from six …
Commits: `ad394fc6`, `38b62684e`, `11a00d6`, `b07f40af`.

## 2026-10-27 — Issue 181 CLOSED: the gitsync `:selfheal` proved itself on the first real wedge — close condition met in the scheduled 12:15:33+07 run (file removed per the noise-reduction rule — this row is the durable record)

The wedge (sync-repos.log, the 2026-10-27 12:15:33+07 run): riir-infer's sync died with "Your local changes to the following files would be overwritten by merge: .issues/1134_norm_pair_epilogue_fold_rung.md" …

## 2026-10-24 — Issue 169 CLOSED: FLINT multi-vector T0 kill-test measured KILL — full-token MaxSim ≤ the shipped matcher at EVERY width (file removed per the noise-reduction rule — this row is the durable record)

The pre-registered kill-test ran FIRST (T0 before any pooling code): hashed `op_tokenizer` op-token embeddings (BLAKE3-XOF → D u32 → f32 [-1,1] → L2, scheme pin `3466d6ed36f96a0c`, document-side dedup EXACT under MaxSim) scored by the shipped `maxsim_score`, vs the shipped `LatentMatcher`, ONE binary at default …
Commits: `794771c3`, `9a7399c6`.

## 2026-10-19 — Issue 168 CLOSED: the "5 stale lint keys" were NOT renamed/removed — all five are Batch-230 AHEAD-OF-PIN; the coverage report partitions them by the registry (file removed per the noise-reduction rule — this row is the durable record)

The issue's premise refuted by probe at both drivers (2026-10-19, `clippy-driver -W help`, checks sections only — the `-W help` lint names are kebab-case, the underscore greps silently read zero): at the pinned 1.98.1 none of the five names exist …
Commits: `dfd4dd11`.

## 2026-10-18 — Issue 166 record CORRECTED: the T1 inventory's `evolve.rs` row was false — `score_candidate` has a production weighted-sum consumer; the capacity-law ABSENT verdict survives on corrected grounds

Found by the closure-verification pass (a read-only re-audit of `cdb53f81`/`5012782d` against the code at `origin/develop`). The T1 row "`evolve.rs` `score_candidate` has zero production consumers (test-only API)" and the verdict sentence "no serve-path weighted-sum/absolute-threshold consumer of any scored sigmoid …

## 2026-10-18 — Issue 166 CLOSED: the capacity-law lever class is ABSENT in the healer (file removed per the noise-reduction rule — this row is the durable record)

T1 inventory OVERTURNED two of the issue's own table rows: (1) `traj_store` `sigmoid_dot_8` is NOT pure ranking — its one consumer fuses it into a weighted sum (`sort_by(bm25/max + latent)` before the top-k truncate), and the serving consumer (`cf_workers_ai::growing_exemplars`) re-sorts the fused pool by (tier …)
Commits: `cdb53f81`, `78d20871`, `272995d4`.

## 2026-10-17 — Issue 166 CLOSED: the `tuna` verb names the account state, not the deployment, on the absent pair (file removed per the noise-reduction rule — this row is the durable record)

The `/history` wire omits the zipped `tuna_balance_micro` pair when the account holds no SPENDABLE trial credit — a consumed free tier (the KAT-grandfathered fleet account `c79c…5345` on mainnet) and a genuinely pre-TUNA worker read identically, and the None-arm blamed the deployment ("pre-TUNA deployment") for the …
Commits: `9582bf8`.

## 2026-10-16 — Issue 164 CLOSED: the install-probe plain-copy hazard — installers now symlink-aware (file removed per the noise-reduction rule — this row is the durable record)

Hazard: `install.sh`/`install.ps1` (gist-rs/cargo-refine) replaced a developer's `~/.cargo/bin/cargo-refine` symlink with a plain release-cut copy; later local rebuilds propagated nothing (measured both boxes 2026-10-13).
Commits: `26e935e5`, `59bbcd0f`, `d9a75b3`.

## 2026-10-12 — Issue 160 CLOSED: CRLF line-ending contamination — all 7 legs normalized, workspace doc-surface census reads 0/7 (file removed per the noise-reduction rule — this row is the durable record)

Six legs landed 2026-10-11 (refine `7fbca3a7b` 82 · reflex `9e517d2` 2 · reflexer `68cdaae` 1 · ai `ff56c5e113` 26 · katgpt-rs `f2a4fd5a7` 23 · infer `e7b0e49` 6 …)
Commits: `afc0a249`.

## 2026-10-12 — Issue 162 CLOSED: formatting-invariant dense retrieval — T2 measured, T3 decided NOT ARMED (no transferable formatting subspace) (file removed per the noise-reduction rule — this row is the durable record)

T1 `cea4d679` (cycle-22): frozen pair dataset `assets/format_pairs_v1.jsonl` — 4,213 pairs / 37 families / 1.48 MB / sha256 `85dea25b…46e79e` (mined via the existing `--dump-trajectories` export; uninlined_format_args 72% dominance) …
Commits: `e6c02dae`.

## 2026-10-12 — Issue 161 CLOSED: module-applicable pool candidates — pool birth point 3 (the proposer member) + the `rewrite` merge strategy + the behav driver repairs; T1.6 re-computed PASS (file removed per the noise-reduction rule — this row is the durable record)

Landed `1afd5d15`: pool widened with proposer members (POOL-ONLY, `heal_with_pool.result` bit-identical to `heal` — the R6 seam contract; plain `heal` pays one branch, G4 untouched) + the `rewrite` whole-module merge (a file-preserving response merges WHOLE) + the behavioural driver's float/int-slice extension …

## 2026-10-11 — the 089–158 close-out audit: one missing record BACKFILLED (Issue 112), two index gaps named (137 → bench 103; 142 a legal burned number) — file:record agreement now total over every removed 089–158 file

Issue 112 BACKFILLED (false-claim repair, the Issue-798 class): removal `fcb4a15b` (2026-09-16) claimed a HISTORY row that was never written; 112 = the probe-identity WITNESS — primary records are its removal message + the 235-line `.issues/112_probe_identity_witness.md` in git history (this row is the index) …
Commits: `8e67ee16`, `2839c361`, `d25bb830`, `941e049e`.

## 2026-10-09 — Issue 156 CLOSED: the FlyBy state-level rescue mining filter (b0=0 ∧ bd≥3) — T1–T6 all landed, yield honest-EMPTY locally, live-fire owner-gated (file removed per the noise-reduction rule — this row is the durable record)

Code half 2026-10-08 `cf34f6c8` (T1/T2/T3/T5): ungated `src/rescue_mine.rs` (`rescue_keep`, `RescueTally`, BLAKE3 `keep_set_hash`) + arm-H per-state `b0`/`bd` tallies (`FLYBY_CONTINUATIONS_PER_ARM=4` documents the paper denominator) + five serde-default `TrajRowDoc` rescue fields (wire-safe) + the `--misses` …
Commits: `86fe38a`.

## 2026-10-08 — Issue 150 RESOLVED: the Homebrew cargo-refine shadow — option 3 (build-commit stamp) landed, option 2 (brew unlink, verdict-REVISEd to reversible) applied, the standing check fired twice in one day (file removed per the noise-reduction rule — this row is the durable record)

Found 2026-10-06 (dapps plan-045 verdict round 2, M3): the tap Cellar 0.2.1 binary shadowed `~/.cargo/bin` on PATH — bare `cargo refine` silently ran the RELEASED build.
Commits: `0a4c010c`, `3a9d1e96`, `6ee548ca`, `32d0ac34`.

## 2026-10-08 — Issue 133 CLOSED-NEGATIVE: Matryoshka-k supervision for `rule_embed` — the shipped fixed objective wins at every measurable depth (file removed per the noise-reduction rule — this row is the durable record)

Reopen fired on the count bar 2026-10-08 (1095 in-vocab span↔rule pairs = 4.1× the Bench 099 bar, tier 800 = 3.0×; doc_markdown 47% of pairs); Claude arbitration `9537e7f3` took B1 with three binding conditions. T1 randomized-k matrix (five arms × k ∈ {1,3,5,10,20} × both BLAKE3 splits): NEGATIVE (bench 109) …
Commits: `007435e5`, `3ca8ac4d`.

## 2026-10-08 — Issue 148 CLOSED: the traj-mining lane named + labeled + deployed — T-a/T-b/T-c all landed, no healer-side work remains (file removed per the noise-reduction rule — this row is the durable record)

T-a the training-source designation paragraph in `src/kat_sync_payload.rs` (landed 2026-10-05; katgpt-rs joined the lane same day via the T-c lever-1 verdict: 385 rows / 353 new).
Commits: `34d32063`.

## 2026-10-08 — Issue 153 CLOSED: CLI version alert + binary self-update + the stale/new corpus surface — T1–T5 all LANDED, zero open code items (file removed per the noise-reduction rule — this row is the durable record)

Owner ask 2026-10-08, verdict GO/GO/GO/GO + one deferred. T1 the alert (`src/update_check.rs`, `RIIR_REFINE_UPDATE_CHECK=0` opts out, `CI` skips); T2 `cargo refine upgrade` (verified download → SHA256SUMS → backup-swap, refuses dev builds + unknown triples; `RIIR_REFINE_AUTO_UPGRADE=1` opt-in) …
Commits: `bdc2bad0`, `fcd3f2db`.

## 2026-10-08 — Issue 155 FIXED: the 154 fix commit never backticked the allowlist cell — prose-green residue caught by the 172nd scoped boundary run (file removed per the noise-reduction rule — this row is the durable record)

`6135b0f3`'s message claimed "backtick the cell; C3 green" but its diff touched ONLY the drift-ledger prose — the `May depend on` row kept its bare column-1 cell, so `allowlist()` (family-regex or backticked tokens only) still read `reflexer-vessel` as UNDECLARED …

## 2026-10-08 — Issue 154 FIXED: the reflexer-vessel BOUNDARY.md allowlist cell backticked — the 170th boundary run's C3 shape finding (file removed per the noise-reduction rule — this row is the durable record)

The Plan-202-R4 row spelled column 1 bare (`| reflexer-vessel |`), and `ci_boundary_contract.sh`'s `allowlist()` recognises only family-regex names or BACKTICKED cells — the committed edge read as an undeclared C3 violation, workspace gate exit 1.
Commits: `7fdd7b08`.

## 2026-10-08 — Issue 152 FIXED: sync_export_cli green again — the seeded rows carry their src_path now, and the fail-closed law is pinned at the process boundary (file removed per the noise-reduction rule — this row is the durable record)

Root cause (as filed): `21f76593` (2026-10-03, riir-dapps 119 T2 — empty-path fail-closed) landed after the test file; the suite seeded legacy rows via `TrajStore::record` (no `src_path`), so the DEFAULT policy's non-empty `allow_paths` blocked them at `gate_row` → 2/4 red since then (pre-existing …)
Commits: `1759fd41`.

## 2026-10-08 — the RIIR_HEAL_* compat shim RETIRED + the live .heal path residue closed (owner call: "heal is retire for refine branding")

The owner adjudicated plan 192 P3.1's legacy-name honoring lazy: `install_env_rename_compat()` deleted from lib.rs + all three bin mains (`5aa91f82`) — legacy `RIIR_HEAL_*` no longer honored anywhere in this repo; AGENTS.md kill-switch rows → the `RIIR_REFINE_*` spellings the code reads …
Commits: `f71bf4a`, `21f76593`.

## 2026-10-08 — Issue 102 CLOSED: corpus lifecycle management (Library Drift adoption) — T1–T5 all LANDED, zero open items (file removed per the noise-reduction rule — this row is the durable record)

Landed: Research 167 `1cb35cce` (2026-09-16) · T1 the `--frontier-report` fade section `56f0b0fd` (report-first, live REFUSAL under the population floor …)
Commits: `d0457204`, `8e0d52f6`, `d9d69cfc`, `4233f7b9`.

## 2026-10-08 — Issue 148 T-b follow-up LANDED: the rustc_errors driver-lane strategy-menu capture (the second lane on the v4 label path)

Capture (`34d32063`): the `--fix-compile` driver computes the strategy menu at each apply decision — chosen-site candidate strategy ids MINUS the chosen one, sorted + deduped, capped at `REJECTED_CAP` …

## 2026-10-07 — Issue 148 T-b: payload v4 — the rejected-candidate label (the suite-mint training source rides the traj lane)

Capture: ONE `matcher.suggest_file` per edited file at `--fix --write`; each edit joins its OWN-PASS line (chunk-neighborhood, exact at pass 0) and carries span rules minus the applied rule (cap 16) into `record_applied` + the post-verify `record_traj`/`record_traj_fail` via `EditAtLine.rejected` …

## 2026-10-07 — Issue 151 CLOSED: the secret-blind surface shipped end to end — scan/warn/blind live, marketing card deployed, the --blind red-window closed (file removed per the noise-reduction rule — this row is the durable record)

Surface (this repo): `56d73162` (`src/secret_blind.rs` — `--secret-scan` report with blinded contexts + the quiet `[sec]` in-run warn + `--secret-scan --blind` shareable text; fingerprint never on stdout) · `675b2acf` (record) · `3d2c6208` (reef fixture) · `fd414fc9` (docs).
Commits: `eed88c6`, `e8ab39f`, `47057d3`, `4b4125a`.

## 2026-10-07 — the 9cfd0c33 corpus expansion's red window closed: the ncswap fixture E0422 + the gen4 re-freeze + the all-features lane unblocked

Three compounding pre-existing reds behind the recorded riir-infer-gpu E0308 (which blocked every all-features lane): (1) the sibling E0308 (riir-infer `d09d1ec`, the metal upload arm's `attn_wo` missed the `q4_refuse` wrapper); (2) ncswap ground-truth `Tkn` unqualified from the child `mod ground_truth` …
Commits: `fac3dc36`.

## 2026-10-06 — dapps plan 045 (issue 117): the refine-side lanes recorded (E1 sweep half) — A1/A2/A3, A8, the verdict follow-ups, B7

- A1/A2/A3 first-join env choice `8c4e67b0` (ships v0.2.1) via the existing config-set writer; A8 stranger drill `8b08ed43` PASS live on devnet; verdict follow-ups `e5a24918`. B7 `cargo refine topup [--pack N]` `c80a5794` — USDC→KAT checkout, composer canonical in riir-kat `26ea7f4` (the Issue-082 one-definition law); LIVE SMOKE PASS (dapps `.benchmarks/018` B7 addendum); global binary rebuilt v0.2.1.

## 2026-10-06 — Issue 149 RESOLVED: the v0.2.1 capture QA findings — pre-scan disclosure, cross-pass resplice dedup, and the measured 0.1.98 firing-surface correction

- T1 `scan root:` disclosure line before the first read; T2 `dedup_respliced_edits` with authority-follows-replacement + one loud `accounting:` line (file text + revert machinery unchanged); T3 probe on clippy 0.1.98: both disputed lints still EXIST — the coverage report's declared-lint axis cannot see firing-surface narrowing; both rules carry context_notes.

## 2026-10-05 — Issue 146 CLOSED (T0.6 executed): the profile-guided-healing REAL-workload arm — rethink ESC loop profiled end-to-end, alloc gate flat, the G4 pin held, the heal landed at rethink `4cd8dcf`

- First REAL-repo `[hot]` feed (rethink ESC decide loop, sst5, 1205 decides, pinned SHA `d01a8e5`): measured-path allocs are ownership-driven exact clones — no corpus surface; structural surface filed as leads to riir-instinct/riir-infer. 3 verified edits landed at rethink `4cd8dcf`; alloc gate +0.0% everywhere, `esc_g4_alloc` pin 190 held. En-route: `~/.cargo/bin/cargo-refine` was a plain FILE COPY, now the documented symlink → rebuilds propagate.

## 2026-10-05 — Issue 146 T0.2+T0.3+T0.4: the profile-guided-healing oracle lane LANDED end-to-end — the T0 POC gate PASSED on a real hotpath run (alloc −51.1%)

- hotpath JSON = second oracle beside `--clippy-json` (`src/hotpath_report.rs`); `[hot]` spans hoist first by time share (ranking-only), marker precedence `[oracle] > [hot] > [heuristic]`; fix lane declines edits overlapping hotpath's own instrumentation lines. E2e gate `scripts/hotpath_e2e_poc.sh` PASSED: alloc bytes −51.1% (4.7 GB → 2.3 GB, N=3), timing 2.1×, instrumentation survived byte-identical.

## 2026-10-05 — Issue 147 CLOSED (T0′ executed): the Decision-CPI escalation tier killed on the corpus axis — headroom GO, corpus 19× off + converged

- Headroom GO: 141 spans, θ=0.05 subset top-1 0.750, max recoverable +2.8pp banked. Corpus KILL: fleet contributed 7,513 / credited 533 = 19× off the 10⁴ target — the tier CLOSES, never-per-span law stands; re-open at the 10³–10⁴ clean-context class (riir-dapps Issue 148 T-c levers).

## 2026-10-05 — Issue 138 CLOSED (owner-gate pickup): E7 ruled free-tier-only — operative DENY until a cap lands; E8 C8/C9 draft ADOPTED (master riir-ai `.issues/1016`; plan 181 / issue 138)

- E7: the standing CF sign-off loop is free-tier-only; metered use DENIED until an enforced daily cap with auto-stop lands. E8 ADOPTED (delegated verdict): C8 audits each git-rev pin individually; a multi-rev split on one owner is C9; same-branch lag-pin splits read as C9 NOTES, branch-mixed splits stay loud C9.

## 2026-10-03 — Issue 145 CLOSED: first-run output reads like hand-written Rust (`d40f7b5e`)

- `needless_range_loop` binding = collection's singular else `item`; `DomainId::applies_to_path` display filter (a span lists only domains that can touch its file kind; `--fix` unchanged). T2 deferred as optional polish.

## 2026-10-02 — Issue 143 LANDED: the retrieval GOAT's G2 bar dual-pinned per host (the Issue-filed platform gap closed at root cause)

- `tests/latent_suggest_goat.rs` carries `G2_BAR_US`: `1000.0` under `#[cfg(target_os = "macos")]` (historical bar unchanged), `3000.0` elsewhere; reading always prints beside its bar + OS. G2 1505 µs/chunk PASS on this box; 5/5.

## 2026-10-02 — Issue 141 CLOSED: the four pre-existing integration-red classes (A fixture-era floor, B the two-consumer fixture, C a REAL v2 client regression in riir-kat, D the level-gate fixture)

- Full integration repro green: 69 targets / 3086 passed. A: wetrun fixture attests at the floor (3). B: eval-span spelling `b.count_ones()` — a fixture feeding BOTH the clippy oracle AND labeled eval spans must be verified against both in one landing. C: REAL riir-kat client regression — `seen_live` flag pins fully-down→queued vs live-then-quiet→bail. D: the e2e fixture now DECLARES the lint it teaches (`[lints.clippy] match_bool = "warn"`).

## 2026-10-01 — Issue 141: the `cargo refine` cargo-convention argv leak (the rename's one real regression, found from the owner's brew question)

- cargo passes the binary's own name as argv[1]; the strip now removes BOTH `refine` and `heal` spellings; `tests/cargo_convention_cli.rs` 4 arms at the process boundary. Brew answer (owner-gated T1.2f): the tap still serves `cargo-heal` until the owner-side dist rename flips.

## 2026-10-01 — `repo_posture_cli` red CLOSED + the mid-posture clippy red + three owed `[[test]]` rows (the rename's flagged remainder)

Root cause: the 3 applying arms ran `--fix` without `--no-verify` — red only under `--all-features` where `fix_verify` compiles in; fixed with `--no-verify`. Plus: `heal.rs` unreachable-`return` at the mid posture moved inside the `kat_transport` block …

## 2026-10-01 — The refine rename, Phase 1 landed (`ac4b3d16` + docs; Proposal 018 / Plan 192): binary `cargo heal` → `cargo refine`

- `[[bin]] cargo-refine`, all display strings + test pins in lockstep; riir-kat leaf swept too (18 files / 71 replacements). Internal vocabulary unchanged (`heal.rs`, `HealDomain`, `RIIR_HEAL_*`); dist URLs stay `cargo-heal` until the owner-side flip.

## 2026-09-28 — Owner-gate pickup E3/E4/E5/C7/E8 (master riir-ai `.issues/1016`; plan 181 / issue 138)

- E3 dead `gist-rs/riir-unity` checkout gone from `ops_dashboard.yml`; E4 stale-no-op (the 4 never-defined-feature targets never existed — verified); E5 one-line disambiguator in `.research/083_omlx_external_distill_batch71.md`; C7 `structural_admission` stays INERT until a priced first consumer; E8 draft recorded (ADOPTED 2026-10-05, see above).

## 2026-09-26 — Issue 135 CLOSED (`c1c6cf21`): `cargo heal --fix` gates allow-by-default lints on the target crate's effective level

- `LINT_GROUPS` from the pinned `clippy-driver -W help` (20 allow-by-default lints, not 13); `LevelResolver` over `[lints.clippy]`/workspace lints/crate+file attrs; `--groups pedantic,nursery,restriction,cargo|all` (requires `--fix`); `doc_markdown` skips shell-command doc lines. Measured 0 live instances of the undocumented skip-direction forms workspace-wide.

## 2026-09-25 — Batch 179 LANDED (Plan 172 / Research 210): the rsconstmap distill — the std-map-probe family's layout + MLP + map-selection cells

- lemire/rsconstmap @ `bf7b3341`: `paired-probe-layout-present-vs-absent` (1.68×/1.45×/1.80×), `block-hash-before-gather-mlp` (1.68×/1.30×/1.02×), `immutable-static-map-filter-selection` (2.09×/4.27×, `[dep: constmap]`) — all ParetoDominant; fixture lesson: derive index arithmetic from the source (`h * m` multiply-high), not habit. rust_perf 153→156.

## 2026-09-24 — Issue 134 CLOSED (T3 re-arm executed): seven-domain sweep, the ρ=0.536 artifact, and the degenerate-axis guard

- The sweep refused on a degenerate gain axis (Spearman against a constant vector renders a pseudo-value); final verdict REFUSED — `demonstrability_gate` stays default-off BY VERDICT; T1 standing instrumentation survives. Latent `HeadroomReport.per_domain` `[_; 3]` OOB fixed.

## 2026-09-24 — Issue 134 T4: the fanout controls — best-single-domain + homogeneous-at-budget

- `EvalReport.homogeneous` (equalized-budget pass) + best-single-domain ceiling row. First live read: homogeneous@budget = blended EXACTLY — blended top-1 is entirely per-domain selection, ZERO fan-out contribution. Rider: `print_report`'s `names` had 6 entries vs 7 — fixed.

## 2026-09-24 — Issue 134 T3: the ρ-prediction depth sweep — instrument landed, verdict REFUSED at the power floor

- `examples/demonstrability_t3_sweep.rs` (pool ladder 28→56→112, hand-rolled Spearman): every depth curve FLAT; n=3 qualifying domains < the ≥5 power floor — honest refusal, re-run after the T4 fixture re-arm. Kernel fixtures are corpus-derived (de-bias note).

## 2026-09-24 — Issue 134 T2: the pool-depth allocation gate (`demonstrability_gate`)

- `src/demonstrability_gate.rs` (ungated policy) + `cfg(demonstrability_gate)` matcher wiring scaling pool AND truncation K; kill-switch `RIIR_HEAL_DEMONSTRABILITY=0` guards the auto-arm loader only. Standing constants round INERT at pool 28/K 3 — correct at two nearly-equal constants. Landing's own `bool::then_some` inversion caught by its tests pre-commit.

## 2026-09-24 — Issue 134 T1: the standing demonstrability column (SAT / katgpt-rs Research 585)

- Per-domain demonstrability constant (formula corrected to `resolved / (resolved + persist)`); `src/rule_domains.rs` moved UNGATED from `kat_sync_payload` (re-exported at its historical path — goldens unchanged). First readings: clippy 0.935, rust_perf 0.962.

## 2026-09-24 — Batch 174: the cubecl/bevy merged-fix distill (host-lock + flush-hoist + the B56 rider)

- `host-lock-across-reentrant-blocking-call` (NotBenchable) + `deferred-command-flush-hoist-out-of-batch-loop` (ParetoDominant 21.3×/13.3×/16.5×, alloc flat; the bench-honesty arc took 3 iterations to an honest toy). rust_perf 151→153 + kernel_opt B56 rider (cubecl #1686 double-checked-lookup).

## 2026-09-23 — Issue 132: the role-perspective e2e flows — doc + four per-tab SVGs + the front-page embed (file removed per the noise-reduction rule — this row is the durable record)

- Four role e2e SVGs (`e884f0f5` here) + the riir-dapps front-page embed (`eefd8cd`, mermaid id-suffixing for 5 inline SVGs sharing one document, `svg_contract.rs` extracted). Deploy live-verified devnet `323d4ff6` + apex `375f95f2`.

## 2026-09-23 — Issue 131: the e2e self-evolve flywheel as a doc diagram + the KAT-pages static SVG hero (file removed per the noise-reduction rule — this row is the durable record)

- `.docs/10_self_evolve/self_evolve_flow.md` + static SVG (`ed7bf3aa` here) + riir-dapps mirror `82933de`; hero LIVE on devnet verified same day.

## 2026-09-23 — Batch 173 / Plan 167: the serde zero-copy family distill, rust_perf 149 → 151 — the corpus's first dedicated serde rules

- `serde-borrow-deserialize` (ParetoDominant 4/0/0; alloc axis EXACT 300016 → 16 at n=100k; escaped-payload regime witness printed in-bench) + `rawvalue-passthrough-defer-parse` (3/0/0; alloc 950000 → 100000 at n=50k). Both suggest-only → freeze tables structurally unmoved.

## 2026-09-23 — Issues 089+102+130 batch: active-set lifecycle (T2/T3/T4), the admission-gate REPORT half (T1+T3), the owed gen-3 sweep #161, and the switch_cost cross-fire adjudication

- `src/active_set.rs` landed gate-CLOSED (`--active-set-demote/readmit/clear/cap`; nothing demotes automatically); `src/gate_calibration.rs` report-only (δ=0 prints UNCALIBRATED, both stores STALLED); gen-3 sweep row #161 in a detached worktree; switch_cost cross-fire adjudicated TRUE_POSITIVE (clippy `map_clone` on the perf fixture idiom).

## 2026-09-23 — CI sibling provisioning: riir-infer joins every checkout (the carve's T2.3 riir-clippy half) + release.yml's pre-existing kat-plane gap fixed

- cargo resolves path deps even behind `optional = true` — `riir-infer` joined rust.yml's sibling loop; release.yml was BROADER and PRE-EXISTING broken since 2026-09-10 (riir-kat spin-out): both loops now clone `riir-ai riir-neuron-db riir-kat riir-auth riir-llm riir-infer`.

## 2026-09-23 — P36: the `[C2·documented-write-only]` downgrade (config-audit; the mmorpg-remake `FeatureFlags`/`SessionMeta`/`WasmLimits` idle-pass intake)

- `classify_self_referential` takes `field_docs` (one marker vocabulary home); the EVERY-field rule is load-bearing (one unmarked field keeps the strong verdict — negative arm pinned). mmorpg-remake re-audit live-verifies all three C2s render weak.

## 2026-09-23 — Batch 172 / Plan 166: the mezura rust_perf distill, rust_perf 145 → 149 — the dual-mask GOAT lead at 43×/18×

- `.raw/mezura` @ `2dbacb7`: `dual-mask-fused-block-scan` (ParetoDominant 4/0/0: 43.11×/43.95×/23.10×/18.29×; AVX2+NEON arms; exhaustive G1 caught the `\n`-in-needle-set contract subtlety), `mmap-settled-size-gated-read`, `steal-batch-not-per-item`, `nonblocking-open-for-head-probes` + 2 riders.

## 2026-09-21 — Issue 128 EXECUTED (T1-T7): the fixseq cascade-law + derailment-index report shipped, two mint corpora measured — the law is GENERATOR-CONDITIONAL, G4 fired live, HORIZON(prev) does not raise

- `src/fixseq_stats.rs` + `--fixseq-stats` + T6 transition arm in `horizon_report`; two mint configs committed (`.benchmarks/data/128_t5/`). Cascade law GENERATOR-CONDITIONAL; G4 fired live (first-wrong is a point mass at position 0); silent failure 100% on minted corpora; HORIZON(prev)=1 honest null. Reopen: organic multi-revert rings.

## 2026-09-21 — P35: the `format_collect` import goes to the INNERMOST enclosing mod — the cfg(test) unused-import class closed (queue item 14, Protocol C)

- Probe reproduced the incident live (import at file scope + usage under `#[cfg(test)]` → unused_imports warning; `--verify` blind by construction). Repair: mod-stack tracking lands the import at each innermost mod; any top-level site keeps one file-level import. 5 fixtures, module 19/19.

## 2026-09-21 — Plan 165: `--repo-posture` — the repo-lint-posture fix mode (the intake's OPEN product suggestion, closed)

- Clippy-lane edits apply only where the target repo's own clippy feed carries a same-lint diagnostic whose primary span overlaps (215 proposed vs 16 real in the motivating intake); `map_span_through_splices` + `posture_spans`/`posture_allows`. No feed → REFUSE exit 2; `tests/repo_posture_cli.rs` hermetic.

## 2026-09-21 — Plan 164 (queue item 14, Protocol C): the three 09-21 post-mining intake classes repaired at root cause (`eb4827ea`)

- Class 1: const-generic-arg-for-runtime-size refused via a file-wide binding pre-pass. Class 2: `unreadable_literal` consumes `excessive_precision::shortest_round_trip` (one decision, two consumers); the real shape was unsuffixed literals in `[f32; N]` fixtures — refusal CORRECT. Class 2b: `--all-targets` is the auto-oracle DEFAULT (`RIIR_HEAL_AUTO_ORACLE_NO_ALL_TARGETS=1` restores). Class 3: `[wire-const]` runs on non-test sites only (`in_test` bit).

## 2026-09-21 — Issue 089/102 verdict session: the frontier snapshot store discriminator (the x-axis was non-monotone on two unnamed stores) + Issue 102 T1's fade report (report-first, live state REFUSES)

- Every snapshot row now carries `store` = blake3(store root)[..8]; the 09-20 per-store readings were WITHDRAWN as unrecoverable. Issue 102 T1: fade keyed on DISTINCT FULL-CORPUS SWEEPS (≥25 rules attributed); FADED ≠ NEVER-CONTRIBUTED split; live state is a loud REFUSAL until 3 sweeps exist; the ≥3-future-generations clock started.

## 2026-09-20 — Batch 165 LANDED (Plan 156 / Research 193 → RECORD): `unchecked-wire-arithmetic` — the overflow sink beside the alloc sink, on the SHARED wire-taint walker; sec 15 → 16, InputValidation 3 → 4; the Kani property axis closes the loop (g2c/g2d run on the WSL2 lane, the pre-validation block returns to EMPTY)

- `proposers/wire_taint.rs` extracts the Batch-131 walk as a `WireSink`-parameterized substrate; arithmetic sink `7ab7c628`; sink-DISTINCT adjudication (no composition gate). Kani g2c FAILED as desired / g2d SUCCESSFUL on the 4090 WSL2 lane; probe found `arithmetic_side_effects` SILENT on literal/const operands — strengthens the rule's premise.

## 2026-09-20 — the auto-oracle's empty-project-root spawn failure FIXED (idle-sweep find): `detect_project_root` cwd-anchored — the documented `cargo heal --suggest src/` form works on every platform again

- Relative 1-component targets walked to the EMPTY path (os error 123 on Windows / ENOENT on Unix); cwd-anchored before the parent climb (`0f053d0a`), 3 regression tests. The never-generalised-repair shape: `compile_oracle::owning_package_root` fixed this exact class and the repair was never ported. The 9-repo sweep then ran clean.

## 2026-09-20 — Issue 126 COMPLETE (both lanes): the Lemma-4.2 likelihood-ratio tier guard gates trajectory certification — wrong-goal credit and lucky-keep overcertification are now excluded with a priced bound (`src/tier_guard.rs`)

- `success && verified` certifies only when the goal-side Elo model and the row's Laplace history agree within ε=0.5 (γ=0.9 prices the 2γε/(1−γ)=9 slack); counters always record, only the promotion gates; cold start behavior-identical; non-finite ratings fail closed at the input. Store arms in `tests/tier_guard_store_gates.rs`. T0 hindsight-label corpus committed at `.benchmarks/data/126_t0/` (172 runs / 242 rows, BLAKE3 manifest).

## 2026-09-20 — Issue 127 POC EXECUTED, verdict POSITIVE: Kani machine-checks the sec rules' property claims — witnesses exhibited both directions, cost floor sub-second per harness (WSL2 lane)

- Kani 0.68.0 (pinned nightly, WSL2-only — Windows-native unsupported): G1 NaN-unsafe comparator witness exhibited (`-inf, +NaN, +inf`); G2 wire-arithmetic two-sided verified. Harnesses at `.proofs/kani_sec_poc/` — never built by the workspace's stable rustc, never in CI. Owner pulled the staged lead → Batch 165.

## 2026-09-20 — Issue 123 RESOLVED: the TUNA client surfaces are complete + live on devnet — ack v4, the soft gate's second plane, the fuel-gauge tank, the plane-split tail, the depleted-run survey; only the owner's apex/mainnet light-up remains

- ack v4 (`tuna_balance_micro`), soft gate lifts on a positive TUNA balance (`None` never an invented zero), footer `TunaLine`, `plane_split_note()`, depleted-run survey (count-only), `--info` TUNA line. Sole remainder is the owner's apex/mainnet deploy + `/tuna/genesis`.

## 2026-09-20 — P34 CLOSED: the `needless_range_loop` LENGTH-MISMATCH class guarded at all three lanes (oracle door + proposer fixture-pins + the manual-conversion divergence row) — the riir-ai Issue 981 healer lesson

- The 981 rewrite was NOT healer output (hand-applied); all three lanes guarded: oracle door requires a LOCAL SYNTACTIC length proof (receiver-identity correction: the `.len()` must name the collection it indexes); proposer fixture-pins; SKILL divergence row. Residue: all 18 conversions in the known emitter commit audited — 17 sound, 1 already fixed.

## 2026-09-20 — Issue 125 RESOLVED (REFUTED): the CUA-S1 specialist option-scorer PoC loses to the modelless baseline at our corpus scale — harness + 719k tinyx land as the re-run lane ([Bench 098](.benchmarks/098_choice_scorer_poc.md))

- G1 27.7% vs baseline 88.0% in-dist, G1-OOD 5.6% vs 100%, G2 8868 µs/span; shuffled-context control PASSED, frozen control 7.2% — genuinely learned, genuinely starves on 101 gold contexts. `RerankMode::Structural` default stands; nothing wired into any heal path. Reopen: ~10⁴–10⁵ labeled contexts.

## 2026-09-20 — Issue 125's metric-taxonomy half: the CUA-S1 decision-outcome rows land in `retrieval_eval` (wrong-rule/wrong-span, acceptable-alternative gold, the three-way decline axis)

- `ChoiceTaxonomy` on `EvalReport` + `OwnedEvalSpan.acceptable` (zero sets authored by design — an acceptable set is a corpus claim) + covered/declined/proposer-blind axis. First live: coverage 50.5%, selective-accuracy 100% — every error lives in the declined half.

## 2026-09-19 — the two cross-repo hardening fixes (katgpt-rs Issues 832 T5 + 841): scratch-root read-before-write + verify's incomplete-check refusal

- `651728c0`: a killed/truncated recheck is now a REFUSAL, never a VERIFIED keep. `83f4cd89`: scratch-crate work roots get the read-before-write mtime guard (the riir-clippy 9 re-offers = deliberate scratch roots).

## 2026-09-19 — Batch 164 / Plan 155: the coverage-report re-arm — the frontier-lead mining pack X (the EIGHTH consecutive all-FIXABLE pack; corpus 84 → 86, clippy 65/16 → 67/16; TWO freeze bad-atom joins — a first for one batch)

- `f84037c2`: `match_like_matches_macro` + `excessive_precision` (record: `.research/191_batch164_coverage_report_rearm.md`). Bad sets 6→8 (v2) / 7→9 (v3); ladder 86 labeled. Score-bench #140/#141 96.36% FLAT; global binary rebuilt (was 6 batches stale).

## 2026-09-19 — Batch 163 / Plan 154: the frontier-lead mining pack IX (the SEVENTH consecutive all-FIXABLE pack; corpus 82 → 84, clippy 63/16 → 65/16; the recorded-spare queue EMPTIES)

- `6408ea44`: `manual_string_new` + `needless_late_init`; the syn finding: statement attributes fold into the statement span and syn RESPANS inner exprs over it. Freeze regen v2 90/11 + v3 89/16; score-bench #139 96.36% FLAT.

## 2026-09-19 — Batch 162 / Plan 153: the frontier-lead mining pack VIII (the SIXTH consecutive all-FIXABLE pack; corpus 80 → 82, clippy 61/16 → 63/16; THE FRONTIER IS EMPTY — all 17 leads graduated)

- `bytes_count_to_len` + `bool_comparison`; the e2e now records the `all_graduated` state explicitly. `pool_depth_rescue_guard` re-fired third time — RERANK_POOL 24 → 28 + the 32/40 rungs. Freeze regen refusal guard: non-id rows under an EXCLUDED header refused.

## 2026-09-18 — Batch 161 / Plan 152: the frontier-lead mining pack VII (the FIFTH consecutive all-FIXABLE pack; corpus 78 → 80, clippy 59/16 → 61/16)

- `unit_arg` (hoist the side-effect block, re-spell the arg as `()`; the heldout marker must be the in-parens BROKEN-only shape) + `string_lit_as_bytes` (`b"abc"`; refuses the `\u{` escape — clippy's own suggestion there is INVALID RUST). Freeze v2 84/13 + v3 85/16, both e2es PASS.

## 2026-09-18 — Batch 160 / Plan 151: the frontier-lead mining pack VI (the FOURTH consecutive all-FIXABLE pack; corpus 76 → 78, clippy 57/16 → 59/16)

- `from_str_radix_10` (construction identity: std's `FromStr` IS radix-10; no shadow guard) + `assign_op_pattern` (exactly-once binding derivation; swapped-operand arm commutative-only). RERANK_POOL 20 → 24 (the rescue guard re-fired); Batch 158's missing freeze record paragraph + stale `.research/.highwater` repaired.

## 2026-09-18 — Issue 103: sync payload v3 — the per-row `domain` (the corpus-view Phase-2 axis)

- `PayloadRow.domain` (v2→3) from the compiled `RuleDomains` table; receiver `verify_sync_payload` accepts {2,3}, monotone refresh merge; cap hardening — `other` can never be evicted; golden dual-pinned to v3 bytes (v2 preserved as `GOLDEN_PAYLOAD_V2`). En-route: the all-features lane had been red since `8fc52d22` (import at groq.rs top level, module lives in `mod router`); the Issue-088 redact pin was keying on a coincidence (now asserts floor == `REDACT_VERSION`).

## 2026-09-18 — Batch 159 / Plan 150: the frontier-lead mining pack V (the THIRD consecutive all-FIXABLE pack; corpus 74 → 76, clippy 55/16 → 57/16)

- `single_char_add_str` (mut_string_param_heads_over twin; `escape_default` emit) + `manual_clamp` (lattice-absorption; FLOATS refuse on NaN max/min-vs-clamp divergence, inverted bounds refuse on the release-mode assert — both in-rule). Archive step is LOAD-BEARING (archiving consumed rows breaks the family-done deadlock). Freeze v2 78/15 + v3 80/17.

## 2026-09-18 — Batch 158 / Plan 149: the frontier-lead mining pack IV (the second all-FIXABLE pack; corpus 72 → 74, clippy 53/16 → 55/16)

- `to_string_in_format_args` (perf/default-on, scalar-derivation provenance; bare-`{}` placeholder guard; composes with `uninlined_format_args` by design) + `manual_range_contains` (contains IS the two leg comparisons; literal-only bounds). Freeze v2 77/17 + v3 78/18; score-bench #133 96.36% byte-identical.

## 2026-09-18 — Batch 157 / Plan 148: the frontier-lead mining pack III (the first all-FIXABLE pack; corpus 70 → 72, clippy 51/16 → 53/16)

- `redundant_closure_for_method_calls` (construction-identity whitelist: String/Vec/HashMap/HashSet × len/is_empty/capacity; `helpers::slice_param_heads_over` substrate) + `iter_skip_next` (slice containers heal to `v.get(n)` — one step better than clippy's `.nth()`). `unnecessary_sort_by` joined the bad-atom set; 12 orphaned EXCLUDED rows pruned.

## 2026-09-18 — Batch 156 / Plan 147: the frontier-lead mining pack II (the re-armed 2 leads consumed; corpus 68 → 70, clippy 50/15 → 51/16)

- `io_other_error` (FIXABLE; identical payload bound) + `wrong_self_convention` (VERIFY; `into_*(&self)` → `into_*(self)`, NO-vis inherent only). Re-arm probe: `redundant_closure_for_method_calls` + `iter_skip_next`. Score-bench #131 96.36% FLAT.

## 2026-09-18 — Batch 155 / Plan 146: the frontier-lead mining pack (the miner's first 5 leads consumed; corpus 64 → 68, clippy 47/14 → 50/15)

- `let_and_return`, `redundant_slicing`, `map_flatten` (FIXABLE) + `ptr_arg` (VERIFY); `needless_borrow` receiver whitelist extended (str-inherent). `let_and_return` measured BROAD — 3 pre-existing atoms' fixtures fire it too (bad set 2→5). The e2e runs one loop per covered family.

## 2026-09-18 — Issue 122 / Plan 145: the PowerPlay frontier miner PoC (G1–G4 PASS, opt-in)

- `src/frontier_miner.rs` + `examples/frontier_miner.rs`: modelless, deterministic, zero-LLM generator; full invariant loop (unsolved-before / solved-after / regression-green / exactly-once BLAKE3) + per-family K-minimality; 16/16 seeds clean, 6 rows committed. Promotion NOT claimed — rides the Issue-089 band-predictivity clock.

## 2026-09-18 — Batch 154 / Plan 144: the tokio upstream-surface refresh (CHANGELOG 1.47–1.52.3 + "Actors with Tokio"), rust_perf 142 → 145

- `write-vectored-capability-flag`, `oneshot-response-send-unwrap-panics`, `actor-bounded-channel-cycle-deadlock` (all NotBenchable, domain reasons) + 4 annotation folds (spawn_blocking sharded-queue REVERT, LIFO-steal REVERT, coop public API, socket-option family). Process note: build corpus entries with the Python path for multi-line fixtures.

## 2026-09-18 — Plan 141: the devnet burn-process e2e, both machines live (Bench 097)

- `scripts/burn_e2e.sh` 9/9 hard assertions green twice (refuses off-devnet configs + fleet account ids). Headline server-read: 100 KAT grant burned to exactly 0 by 90 metered scans; depleted+never-contributed refused at run start; clamp held; contributed-lift ran clean; conservation held. Findings recorded in Bench 097 §4.

## 2026-09-18 — Plan 035 wave 2 (T3/T10/T6-client/T12): the client becomes a typed µ consumer + the ×1_000_000 grep gate

- `MicroKat` adoption (kat_footer is the unit-vocabulary module; `MICRO_PER_KAT as f64`, never bare 1e6); L4 value-level display pin; `tests/micro_literal_gate.rs` bans the ANONYMOUS million (TOKENS_PER_MTOK beside MICRO_PER_KAT — same value, different dimension). Latent: dead `wallet_lines`/`receipts_line` at kat sets without `kat_transport`.

## 2026-09-17 — Bench 094 wave 4: the third default-eco extension (501 → 663 clean crates, flip 110/442 → 129/442) + the dead cross-wave base-dedup found by audit

- The cross-wave base-dedup in `cmd_sample` was DEAD CODE (bare name vs versioned keys — never matched); fixed with the constructed-key law + a merge-time hard-refusal. Fresh multi-crate head: `io_other_error` 57/8, `unit_arg` 46/2, `wrong_self_convention` 19/6.

## 2026-09-17 — Bench 094 wave 3: the second default-eco extension (342 → 501 clean crates, flip 94/442 → 110/442) + the resume prefix-collision fix

- Resume prefix-match over-matched (`gsk4-sys-0.11.4` startswith `gsk4-`); caught by the reconstruction diff before any number was used; fixed to the exact constructed key. Head: `needless_borrow` 92/30, `redundant_field_names` 58/9.

## 2026-09-17 — the fresh-pass pedantic residue closes (34 + 6 findings, the stale-cache bite confirmed on the Batch-150 close-out itself)

- A fresh-target `cargo clippy --all-targets` at HEAD reported 34 findings the stale-cache close-out had read as 0 — a fresh worktree + empty target dir is the only clippy reading that means "0". The landed doc_markdown rule healed 38 edits (dogfood closing the loop). Fixed the one fresh lib-test failure (worktree cwd artifact in `downstream_hint::relative_target_fires`).

## 2026-09-17 — Issue 121 RESOLVED: the set_rerank consumer landed, promotion REFUTED, the all_rules canonical-order fix is the GOAT (`2aa53e1d5`, Bench 096)

- Bench 096: the canonical-merge control beat both admission arms (85.2% vs 70.4/74.1% top-1); every α-ablation lost to shipped on the OOD rig. The real yield: `all_rules` discarded the T3.5.4 instantiation re-rank across domains — canonical key restored on the DEFAULT path (+55.6pp top-1), regression test landed. Re-open trigger: `pool_depth_rescue_guard` firing again.

## 2026-09-17 — Plan 134 T2.1 COMPLETE: the frame-time budget tier ships (Bench 095)

- `src/frame_time_report.rs` (ungated) + `--frame-time-report` (`--frame-budget`/`--vs`/`--frame-delta-pct`); warmup-parity + pairing-uniqueness evidence guards; refuses exit 1 on empty/unparsable/zero-pairs. Walker matched `Path::extension()` (= `json`) — every real sweep dir read EMPTY; fixed to full suffix match.

## 2026-09-17 — Bench 094 wave 2: the default-eco histogram extension (184 → 342 clean crates, flip 74/448 → 94/442) + the T7.5 fold

- Sampler is tracked instrumentation (`scripts/sample_default_fired_histogram.py`). Two incidents caught before any number was used: cargo's JSON carries diagnostics under `message` not `msg` (the known-dirty control caught it); resume skip compared bare names against versioned keys (merge dedups keep-first). T7.5 fold: corpus-touching landings require the freeze-table regeneration in the SAME batch.

## 2026-09-18 — Batch 153: the async-blocking distill lands (rust_perf 139 → 142)

- `blocking-sleep-in-async`, `rayon-bridge-oneshot`, `tcp-nodelay-request-response-accepted-socket` (NotBenchable, domain reasons) + 5 annotation folds. All source quotes re-verified live at mine time. The stale "Not benchable 36/127" ledger line repaired to 50/142.

## 2026-09-18 — Batch 152: the dial9 tokio-principles distill lands (rust_perf 136 → 139)

- `batch-blocking-pool-segment`, `adaptive-yield-consecutive-ready`, `bounded-fanout-semaphore`. Honest corrections: the mini-redis p50/p99 figures are NOT on the live page — the rule carries only the verifiable ≈10× and the K=4.

## 2026-09-17 — Batch 151: the doc-line state-machine port lands (corpus 62 → 64, FIXABLE 45 → 47)

- `doc_lazy_continuation` + `doc_overindented_list_items` in ONE proposer module; measured: clippy's zero-width insert span sits at the CONTENT start (after the conventional space); +4-over still fires (pulldown reads it as paragraph text); `helpers::doc_lines` substrate extracted.

## 2026-09-17 — Batch 150: the staged default-level + pedantic probe pack lands (corpus 56 → 62)

- FIXABLE +4 (`print_with_newline`/`write_with_newline` one module two names; `unreadable_literal` digit-count ≥6; `legacy_numeric_constants` with a shadow guard); VERIFY +2 (`partialeq_to_none`, `cast_lossless` safe-let gate). DECLINED with evidence: `redundant_closure_for_method_calls` (typeck-resolved path). Rider: the Bench 094 dead test (missing `#[test]` attr — an uninvoked assertion is unknown, not passing).

## 2026-09-17 — the default-level fired histogram lands (Bench 094, Issue 119's T4 successor)

- Sibling-git-history REFUTED as the population (CI `-D warnings` since before the healer); Li et al. transcription REFUTED (Figure 2 carries no printed value labels); measured first-party: 184 clean crates / 761 warnings / 105 distinct default-firing lints. The join flips the cross-tab 0 → 74 of 448; the CONCENTRATION LAW: the nominal top-1 came from ONE crate — read the spread column.

## 2026-09-17 — the manual_range_patterns corpus rule lands (the intake MISS folded, P31)

- VERBATIM port of clippy's own coverage-walk algorithm (`53269d3a`) after probes refuted two naive models; order-free, duplicates absorb, range alternatives join the walk, boundary texts splice verbatim. `manual_is_multiple_of` adjudicated by-design-silence-plus-oracle-lane (E0689 class is check-INVISIBLE).

## 2026-09-17 — the doc_markdown bare-URL arm lands (the staged follow-up lead)

- Real clippy's URL branch is `Url::parse` + `!cannot_be_a_base` — any RFC scheme angle-wraps; `is_absolute_url` re-derived bounded (no new dep); autolink guard on the RAW token. Follow-up: the link-target guard moved to the raw token (`](` stripping made the trimmed word miss it) — `broken_intra_doc_links` is a rustdoc not rustc diagnostic.

## 2026-09-16 — Issue 120, the parallel session's side: the yield + the rust_perf debt closes (the allow lifted, 157 edits healed by the landed rule)

- The rust_perf module-level `#![allow(clippy::doc_markdown)]` LIFTED — 157 edits healed by the landed rule itself; 3 feature-gated residues fixed by hand. Score-bench rows #123/#124 independent derivations agreed.

## 2026-09-16 — Issue 120: `doc_markdown` lands — the every-landing manual backtick pass is the healer's now

- Clippy's word predicates ported VERBATIM; located as REAL `#[doc]` attributes (string literals unreachable by construction — the load-bearing FIXABLE property). Freeze tables regenerated + re-verified; router floor re-pinned 78→72 (−6 from the rule's PRESENCE, proven by a reword control); the rust_perf wholesale allow deliberately NOT lifted that day (paid 09-17).

## 2026-09-16 — Issue 114 resolved: the refusal-code client half (landed in riir-kat `a117163`)

- `kat_refusal.rs` (13-code table + `RetryVerdict`) + the code-aware burn stack; absent/unknown code = the prose-era default, never a guessed retry; monotone watermark makes replay-retention always safe.

## 2026-09-16 — Issue 116: the corpus-truth delta surface — `[no corpus rule]` carries TWO opposite messages

- `src/corpus_delta.rs` + `--corpus-delta`: "not leased YET" (the fix lane writes it today) vs "unsupported" (mining intake); the partition is asserted; FIXABLE/VERIFY tiers stay split (a VERIFY row only applies under `--fix --verify`). Freshness bucket is 0 BY CONSTRUCTION on a lease-less build — the exercise arm drives the REAL producer.

## 2026-09-16 — Issue 119: the corpus coverage-debt sweep — and the blind spot its first run found

- `cargo heal --coverage-report` (`300411ed`): population DERIVED from the installed driver; first measurement 822 derived / 54 covered / 768 UNCOVERED / 449 default-firing. The finding: 0 of the 449 carried ANY frequency evidence (the local histogram was captured pedantic-enabled — structurally blind to default-level debt). Fix-set-only = 0 (corpus-lockstep holds from the converse side); 0 cross-domain collisions.

## 2026-09-16 — Issue 119, the parallel session's side: the yield + the process-boundary delta (e2e arms + the never-bare row)

- Parallel implementation measured the identical first numbers (822/54/768/449 — a two-way cross-check); yielded; deltas re-landed: `tests/coverage_report_cli.rs` (exit contracts at the process boundary) + the `standalone_modes_are_never_bare` row.

## 2026-09-16 — Issue 118: the bench-target guard extended to the compile-repair surfaces (`--fix-compile` writes + the oracle lane)

- A compile repair can hoist a loop or delete the timed "dead" result — P30's "compile-shaped is safe" superseded. `bench_guard` promoted to crate top level (ungated); driver writes filtered before the pick; `user_path_forces` explicit override; P21 oracle lane rides the same door; `tests/fix_compile_bench_guard.rs` (real cargo).

## 2026-09-16 — Issue 117 completed (the delta half): the six remaining stubs + the three silent tails — and the dual-implementation yield behind it

- The staleness guard landed TWICE in one window; this session's duplicate YIELDED, additive delta re-landed: six stubs (`stake`/`unstake`/`vote`/`pay`/`faucet`/`wetrun`) route through `build_stamp::refuse`; the three auto-push tails print loud SKIPPED lines naming the rebuild.

## 2026-09-16 — Issue 115 resolved: the auto-oracle feature knob (`RIIR_HEAL_AUTO_ORACLE_FEATURES`) — gated diagnostics leave the `[heuristic]` blind spot

- `features_from` → `--features <csv>` injection, loud knob-active line, both failure arms name the knob; `RIIR_HEAL_AUTO_ORACLE=0` still wins; manual `--clippy-json` wins over both. E2E proven on a gated scratch crate (with the knob: `[oracle] needless_return` anchored).

## 2026-09-16 — Issue 113: the auto-oracle — `cargo heal` now runs the clippy oracle for you (the "agave 6951 rows → +1 credit" session)

- With no manual feed and a rust lane, a scan over a cargo project spawns `cargo clippy --workspace --no-deps --message-format=json --quiet` at DEFAULT features in the detected root; loud heuristic-only fallback; kill-switch `RIIR_HEAL_AUTO_ORACLE=0`. A gain path behind a discoverability wall is not a gain path.

## 2026-09-16 — Issues 110 + 111: two silent-wrong-verdict defects, both found by running this crate somewhere it had never been run

110: all three scratch-crate oracles BLAKE3-key the directory but wrote a FIXED package name — under a shared `CARGO_TARGET_DIR` two crates are one cargo unit and the second gets the first's cached answer (the more carefully somebody isolates, the more reliably the oracles lied) …

## 2026-09-16 — P30: the bench-target guard (rust_perf edits declined-and-flagged on measurement targets)

- `is_bench_target(path, src)` (path axis + harness-signature axis; `black_box` NOT a marker); `--fix` declines perf edits on bench targets with loud lines; `--suggest` stamps `⚠ bench-guard`. Residue counted: 0 measurement-altering heal edits landed in consumer bench files. Collision note: the wiring rode a sibling's commit; the module + docs commit completed the landing.

## 2026-09-16 — P33: use-row lexical scoping (platform-audit; the riir-chain `BrowserNodeState` intake)

- A module-PRIVATE use row reads only same-file mentions at its scope or descendants; pub re-exports keep name-global evidence. Measured: riir-chain CLEAN; the two `use anyhow::Context` rows mechanized away; full workspace re-sweep zero new rows.

## 2026-09-16 — P32: the `[C2·test-rig]` downgrade (config-audit; the riir-ai `Outcome`/`ProbeConfig` intake)

- A [C2] row renders `[C2·test-rig]` when the decl is tests-tree AND every read is under tests-path files (path axis kept separate from cfg(test) confinement; name-in-both-trees not eligible). riir-ai converts exactly the two predicted rows.

## 2026-09-16 — P29: the `[A·documented-write-only]` class-A extension (closes the P28 handoff)

- Class-A rows take the same marker arm class B uses (`is_deliberate_write_only_marker`); gpu-uniform keeps precedence. riir-ai `HlaKarcConfig.delay_k` renders weak; riir-engine field docs carry the marker wording (their repo).

## 2026-09-16 — P28: the `[gpu-uniform]` downgrade (config-audit × shader uniform blocks)

- `collect_gpu_uniform_structs` closes `#[uniform(…)]` blocks transitively; rows render `[gpu-uniform]` (downgrade-not-suppress — WGSL consumes the bytes, the detector cannot see it). mmorpg-editor 2 [A] → 0 [A] + 2 gpu-uniform; canaries hold.

## 2026-09-16 — Issue 102 T5: the corpus authoring meta-rule guide (Library Drift's meta-skill, formalized)

- `.docs/02_corpus/authoring_discipline.md`: route-before-propose, vocabulary-translation dedup, probe-first, decision-content, bounded fix-space, honest tiering, fixpoint safety, GOAT + count-pin walks, provenance/`.raw` discipline, distinct-from rows, meta-recursion. Nothing new is policy — every rule cites the practice it formalizes.

## Issue 107 CLOSED 2026-09-15 — NEGATIVE on evidence; T3–T6 closed UNBUILT (record; file removed per the noise-reduction rule)

- T1: horizon 1 < 2 on every corpus; where a readout AUC is 1.000 the history floor MATCHES it (sufficient-statistic verdict). T2: the span-embed column did NOT revive the lane on synthetic corpora either. No corpus on which outcomes are NOT strategy-determined → T3–T6 closed UNBUILT. Reopen: organic fixseq rings with ≥2-revert runs + the embed column; store densification; any corpus where the resolved rate moves between orderings.

## 2026-09-15 — Intake class P23: the `useless_format` escape guard on the oracle lane (clippy's own suggestion, refused where it is wrong)

- The oracle lane drops any `useless_format` diagnostic whose covered call text contains ANY brace (a brace in a compiling no-args `format!` literal is an escape; clippy's `.to_string()` suggestion reuses the ESCAPED literal and would freeze the doubled form).

## Issue 107 T2 — the span-shape embedding column lands (write-time capture) + the embed arm (`src/span_embed.rs`)

- Write-time capture at the one `push_attempt` chokepoint (span bytes DRIFT as fixes land); hashed unigram+bigram bag, signed feature-hashing, L2-normalized, ×127 i8. Measured: auc(embed) = 1.000 WITH floor 1.000 at k=1 — BELOW-FLOOR, the same sufficient-statistic verdict.

## Issue 107 T1 — the fixseq horizon report + the lane-viability verdict (`src/horizon_report.rs`)

- Strict-lead features at i-k, LORO-held-out ridge readout, base + history-aggregate floors, three refusal classes. Measured: horizon = 1 on every corpus; the unblock was riir-kat `4bc8672` (ungated transport-tier imports E0432 at default features).

## Plan 127 — P015 Phase 2: the `cargo heal replay` client landed (`4e1983ee`, byte movers riir-kat `a80ec7a`)

- Lease → local clippy-oracle replay → signed verdict; `blake3(rustc -vV)` fingerprint, step-0 canary hash check, the pinned single-item rate rule (determinism law making K=2 agreement possible); the measured rule change: REMOVED-set evidence (ambient lints cancel in the diff BY CONSTRUCTION). Kill-switch `RIIR_HEAL_REPLAY=0`; lane inert until Phase 3.

## Issue 106 — the infron free leg (groq → infron → CF ladder) landed (`859dc6de`)

- `GroqClient` → generic `OaiClient` over static `EndpointConf`; 3-leg `LlmRouter` with windowed disable; live probes: the free pool is account-gated (429 "requires Team balance > $4.99") — activation = top up; degradation is exactly right (first 429 disables infron for the window).

## Issue 105 — the journey-credit third axis (PC-ALM dual accumulator) landed (`e58ff9b9`)

- The strand-keep poison (a KEEP ending at a typeck-masked E0614 scored as full success): `JourneyCredit` over the fixseq ring + `journey_factor` discounts success evidence in tainted journeys; EXACTLY 1.0 with no journey data (pre-105 stores bit-identical). Gate `tests/journey_credit_gate` 3/3.

## The 09-14 evening queue-4 hygiene sweep — eleven more mmorpg-editor issues closed on code evidence, the numbering-collision defect measured and filed as issue 151 (2026-09-14)

- 11 issue files removed on landed-at-HEAD evidence (mmorpg-editor `2415427b`); issue 125 deliberately left OPEN (verified not fixed); issue 151 filed (TWELVE dual-allocated plan numbers measured).

## The 09-14 evening queue-1 unit — mmorpg-editor issues 088/099/100 closed on verified HEAD evidence, the 088 sqlite_store half fixed (2026-09-14)

- 099/100 verified fixed at HEAD (carrier FilterDropdown + relation-driven options); 088's remaining half (two orphaned doc blocks) deleted. mmorpg-editor `bbbeac56`.

## P21 post-mining intake — the oracle-suggestion-children consumption: the `--clippy-json` fix lane applies clippy's own MachineApplicable suggestions verbatim (the P15 Unknown-receiver residue closed) (2026-09-14)

- `FeedSuggestion` capture (MachineApplicable-only, single-child, primary file) + `oracle_edits` merge (gap text preserved; whole-file parse gate, all-or-nothing) + pass-0 wiring (proposer edits win on overlap). E2E: three Unknown receivers healed verbatim; stale-feed re-run drops loud, file byte-identical.

## P15 post-mining intake — `unnecessary_map_or` lands: the born-lint closure, the `receiver_kind` substrate extraction + the SAFE-LET extension, and the gen2/gen3 re-freeze (2026-09-14)

- Probe-first: the full firing envelope (Option+false→`is_some_and`, Option+true→`is_none_or`, Result+false→`is_ok_and`; Result+true SILENT — no `is_err_or` in std). `receiver_kind` substrate + SAFE-LET extension (exactly-once binding, never assigned, not a param) + the proposer (Unknown REFUSES). P-numbering note: the P-series is per-session and has dual-allocated before.

## The 09-14 production re-heal of mmorpg-editor — the P13 "owning lane's move" discharged same-day (2026-09-14)

- Oracle-fed `--fix --write --verify` at `d310c030`: 25 verified edits / 9 files, findings 49 → 19 (the remainder is exactly the documented divergence classes). The fresh feed caught 3 `unused_must_use` in the same session's own new tests (cfg(test) code needs `--all-targets`).

## The 09-14 morning re-arm pass — sweep blockers narrowed to ONE (riir-ai's stale checkout), healer HEAD binary staged clean-of-sibling-WIP, mmorpg-editor #147 closed as the queue-1 unit (2026-09-14)

- riir-viewbridge CLONED (16/20); every sweep re-arm gated on riir-ai advancing. Issue 104 RETRACTED (false alarm; lesson: `git ls-remote` lists ref TIPS not ancestry; `git merge-base --is-ancestor <sha> origin/<branch>` settles any "history loss" allegation). Junction farm at `C:\git2` (E: is exFAT — no junctions). mmorpg-editor #147 closed at `d310c030`.

## The 2026-09-14 Protocol B sweep — 10 repos screened, mmorpg-editor healed oracle-fed (the queue-3 unit; first large multi-crate `--clippy-json --fix --write --verify` run) (2026-09-14)

Dev-sweep network discipline: `RIIR_HEAL_KAT_METER=0 RIIR_HEAL_KAT_GATE=0 RIIR_HEAL_KAT_SERVICE_URL=http://127.0.0.1:9` neutralizes the lease context. Screen: 4 CLEAN, mmorpg-editor healed (`e2112bce`, 61→49), 4 blocked with named re-arm conditions, riir-shader recorded-not-touched.

## P13 post-mining intake — the `chunks_exact_to_as_chunks` CHAIN-ROOT extension lands (the sweep's own product consumed same-day) (2026-09-14)

- Real clippy fires on iterator-CHAIN roots; the ROOT is rewritten, downstream adapters compose unchanged; the `_mut` twin inserts `.0.iter_mut()` — a MEASURED safer-than-clippy divergence. LIVE-FIRE: 37 proposed / 24 kept, all oracle-Certified; new divergence class: MACRO-ARGUMENT chains (syn's visitor does not descend into macro token streams).

## P12 post-mining intake — `needless_pass_by_ref_mut` lands: the 2026-09-09 nursery-gap row closes, probe-corrected twice (2026-09-14)

- Probe corrections: `pub` methods SILENT, `pub(crate)` FIRES, trait-impls SILENT; the "must emit both halves" premise wrong (the gate is errors-only; clippy's own suggestion is definition-site-ONLY — the cascade emits as a narrow provable shape). VERIFY tier; the corpus LEASE gap signal was honest for that config (the rule reaches leased users at the next sync).

## P14 post-mining intake — the cross-repo consumer-surface hint landed: the FP-class #3 open candidate closes (2026-09-14)

- `src/downstream_hint.rs`: after `--config-audit`/`--orphan-report`, names every sibling repo ON DISK whose manifests path-dep into the scanned repo (measured-graph discovery from manifests, NOT BOUNDARY.md tables — prose drifts, manifests don't); root + member manifests only, ~50 ms.

## P13 post-mining intake — the FP-class #3 refinement (a) landed: trait-impl reads are external, and the probe surfaced the payload-Result class (2026-09-14)

- katgpt-rs 772 trio reproduced exactly; fix 1 trait-impl externality (3→0); the probe then corrected the intake's own attribution — `SchurSolver` is INHERENT payload-`Result` (fix 2: `Result<Payload, E>` = flow-out, `Result<(), E>` = confining). riir-train 1→0.

## P12 post-mining intake — `useless_conversion` shape 2 (the `.into_iter()` call-arg drop): the probe re-keyed the lint, the extension rode the existing type-blind tier (2026-09-14, `115a9185`)

- The probe inverted the intake's key: the fn-arg shape fires as `useless_conversion` (`useless_into_iter` is the for-loop shape, pedantic); direct call argument `<expr>.into_iter()` replaced by its receiver. Windows red fixed portable in `bbea191e`.

## The physician-heal-thyself self-audit — config-audit + orphan-report over riir-clippy itself at FULL scope (2026-09-14)

- config-audit clean both scopes; orphan-report 14 stillborn, ALL adjudicated benign (0 actionable TPs). The scope lesson: the src-only invocation's 15th row was a SCAN-SCOPE FP — shipped as `src/scope_hint.rs` (`d4e87f54`).

## `cargo heal --version` exit-2 regression — found by the global-binary rebuild, closed by merging the two hand-mirrored flag lists (2026-09-13, `ad31a04a`)

- The 09-12 fix completed `is_bare_posture` but the SECOND hand-mirrored paths-guard list kept its missing row; both now consume ONE shared `standalone_mode()` predicate — the mirror-drift class structurally closed.

## The `--corpus-json` lane retired (2026-09-13, riir-dapps Plan 026)

- `gen_dashboard.py`'s `--corpus-json` + `write_corpus_growth_json` deleted (the front-page corpus card went chain-native); only the consumer-facing export lane is gone. Phase-2 follow-up = Issue 103.

## P11 post-mining intake — `format_collect` (the first two-span clippy rule) + the `needless_borrow` receiver-shape extension (2026-09-13)

- `format_collect` two-span capability resolved BY MEASUREMENT (anonymous `as _` cannot collide; io::Write ambiguity impossible). `needless_borrow` receiver extension `(&x).m()` → `x.m()` for the whitelist. RERANK_POOL 16→20 (the rescue guard's first designed fire).

## P10 post-mining intake — the 089-T3 corpus-gap pair landed, and the probe inverted the intake's own description (2026-09-13)

- `filter_map_bool_then` fires on `bool::then` INSIDE `filter_map` (the split is the FIX), `vec_init_then_push` help-only in real clippy; both VERIFY-tier, corpus 49→51; attributed pushes refuse (a `vec![]` literal cannot carry cfg'd elements).

## Issue 101 resolved — the E0502 read-relocate: F3 cleared, interacting corpus 100%, the first ordering IMPROVEMENT (2026-09-13, `32b19a1b`+ / Bench 091; hashes post-rebase on `5042af31`)

- Design 1 (relocate-after-last-use) MEASURED DEAD before landing; the shipped hoist-to-first-use template cleared F3: interacting corpus 100%, driver 66.7% (unfixed 12→0), G1 172/172. T4 A/B: every arm 46/46, learned arms at 10 reverts vs static's 24 — the gain is WASTED ATTEMPTS, not resolved rate; Issue 093's negative verdict STANDS.

## Issue 089 T4 hardening — the bench-tail frontier snapshot: generation boundaries record themselves (2026-09-13, `11c1799d`; the 7 lane runs + snapshot row #2 recorded the pre-rebase build sha `b17c2dd8` — identical diff, the rebase only moved the base)

- `finish_score_bench` (the ONE tail every generation lane runs) appends the snapshot — a boundary nobody reports at is one the correlation never samples. T8 accumulation rode along (8 rows carry `rule_outcomes`).

## Issue 093 resolved — per-run strategy posterior: PoC win real, wired policy NO GAIN anywhere, ordering closed NEGATIVE on evidence (2026-09-13, `0fec5257`+`8993ec51`+`27e8ffcf`+`b08ef85d` / Benches 084+085+088+089+090)

- PoC WON on the toy (41.7% vs 35.2/36.7); wired green with honest gain-NULL (no real surface with revert dynamics); on the interacting corpus every learned ordering REGRESSED (10/34) — the keep signal was the defect. Final: static min-delta stays shipped; opt-in, out of the release set; never ship a long-lived `NonergodicOrdering` handle. Reopen triggers: store densification, organic rings, any corpus where the resolved rate moves.

## Issue 100 resolved — the unmasking trade: E0614 playbook + lexicographic keep rule, the T4 regression REPAIRED (2026-09-13, `65b9ff11`+ / Bench 090; hashes post-rebase on `ae9da3d6`)

- The playbook alone was inert; the load-bearing half is the lexicographic keep `(masking, count)` with `MASKING_STAGE_CODES = ["E0614"]`; F4 = the first legal equal-count keep; regression repaired to 34/46 parity for every arm. Floor: N 246→258, G1 160/160.

## Issue 099 resolved — the interacting-error corpus: gate 34/34, first non-zero reverts, learned orderings REGRESS clean 22→10 (2026-09-13, `a384acc1`+ / Bench 089)

- 34 shared-binding E0502×E0499 pairs in 3 families; first non-zero revert rate on the stock driver; the per-attempt keep signal is NOT a run-outcome signal on interacting corpora (clone-out strand-keeps score well in counters but strand the run at a masked E0614).

## Issue 91 resolved — fix-loop trap detector: T2 measured NEGATIVE (structural), T3 recorded, detector NOT built (2026-09-12, `e44e885f` / Bench 087)

- 0 flips on all three keys over 230 attempts — the shipped `--fix-compile` loop carries a well-founded measure making a within-run state revisit IMPOSSIBLE; a detector with no phenomenon is not built. Reopen triggers in Bench 087 §6.

## Issue 097 — linking↔confusion PoC: NO-GO, the fusion idea retired as measured-refuted; RESOLVED (2026-09-12)

- Both config classes refute (k=8 degenerates to 99.9% linked; k=3 shows ANTI-enrichment); the Spearman trap named (ρ moved with tie structure, not the confused-pair set). Mechanism: rename ORBITS, 1 exemplar/rule — the manifold assumption fails on this corpus. Reopen: a real-repo mined span set.

## Orphan-report serde boundary — the riir-ai Issue 934 follow-on repair (2026-09-12, `d2e39d1f`)

- The boundary is the ATTR, not the derive pair: `skip_serializing_if` fields excluded (conditionally-emitted OUTPUT schema), plain `#[serde(default)]` fields stay candidates (the canonical `BehaviorConfig` Ser+De case); `#[serde(skip)]` stays a candidate.

## Plan 126 — orphan-report: intake class C1, the config knob orphaned by optimization (2026-09-12)

- `--orphan-report`: two-leg report (zero-external-read + git-history pickaxe evidence of vanished readers); serde-literal candidate extension forced by the canonical case (no `impl Default`); the intake's "reader that vanished" narrative was syntactically FALSE — the knob was BORN unwired, fired honestly as `[stillborn]`. En-route: canonicalize scan paths before `strip_prefix` on macOS.

## Plan 125 — config-audit class C2: the self-referential config struct detector (2026-09-12)

- Whole struct whose every Default-impl field has zero EXTERNAL reads; the landing's own bug: syn 2 impl methods are `ImplItem::Fn` — `visit_item_fn` never fires inside impls (need `visit_impl_item_fn`). First-contact yield: 1 verified TP / 0 FP (riir-games `PetAiConfig`).

## Issue 91 T1.5 — the per-attempt ring: `--fix-compile` attempt sequences to `.heal/fixseq/` (2026-09-12)

- `AttemptRecord { seq, code, span_hash, strategy_id, outcome, errors }` at ALL five loop outcome sites; `span_hash` = blake3(`file:line`) 16-hex; one `run-<ts>.jsonl` per write-mode run. The instrumentation prerequisite for T2 (oscillation) + Issue 093 (per-run posterior).

## Issue 089 T4+T8 — the evidence-emission halves: band-mass snapshots + per-rule bench rows (2026-09-12)

- T4: `--frontier-report` appends band-mass snapshots to the committed `.benchmarks/frontier_snapshots.jsonl` (state-change dedup; `generation` = the FRONTIER, lanes interleave). T8: every bench row carries per-rule `rule_outcomes` (single-target attribution only). Both stay open on ACCUMULATION, emission now live.

## Issue 089 T7 — the shaped 0.5 verdict: generation 8 + the Elo-tie / Beta-half-count feeds (2026-09-12)

- "Target cleared ∧ new diags" = first-class: priced 0.5 in the bench, TIE in Elo, HALF-COUNT (+0.5/+0.5) in Beta; gen-8 admission is SHAPE non-vacuity (n_shaped ≥ 1), deliberately not the M5 heal_rate comparison. Freeze fences: INNOCENCE + SHAPE gates.

## Issue 089 T6 — the stratified score-bench read + the D-formula decline (2026-09-12)

- Every clippy-lane bench run splits heal rate by fixture provenance (repo/authored/construction/other) via the `ood` mining join; v1's 96.2% aggregate is authored-dominated (authored 98.0% vs repo 50.0%). D declined on the record. En-route: the score_bench BIN lane had been E0631-broken (a lane nobody compiles).

## Issue 089 T5 — provenance weighting: the priced pair namespace + the enforced rating fence (2026-09-12)

- `PROVENANCE_ORGANIC` / `SYNTHETIC_PAIR_WEIGHT = 0.05` / unknown fail-closed 0.0; `rate_pairs` ENFORCES the non-circularity fence (only construction rows feed the BT fit — observed wins are never rating evidence); the outcome-feed split measures band-mass PER FEED.

## Issue 088 resolved — the kat service-plane spin-out: every task + fleet follow-up landed, file removed at close (2026-09-10 → 2026-09-12)

- The KAT service plane (25 modules) → the private sibling `gist-rs/riir-kat`; riir-clippy is a consumer via non-optional path dep, root re-exports at historical paths; three healer-coupled keepers stayed root. Full guard GREEN after 8 latent rot classes fixed; fleet follow-ups closed 09-11 (katgpt-rs repo count 17→18; dapps/dao protocol-tier adoption).

## Issue 090 resolved — latent-only test lane: 17 domain-panic tests gated on the calibration state (2026-09-11, 23e051bc)

- The three draft test modules gate on `all(test, latent_retrieval, clippy_lints, rust_perf)` — the state the fixture set + floors are calibrated on; the issue's sketched `any(single-domain)` gate would have been WRONG (the tests assert Clippy rows).

## Issue 085 — the `dist` domain: the promotion-evidence narrative (2026-09-09 → 2026-09-10)

- Phase 1 `79dcf9b` (6th retrieval domain, no-syn Cargo.toml scanner, suggest-only); Bench 082: score-bench FLAT by construction, consumer scans true-positive on game-sdk/deployer; B1 (autodiscovered bin) + B2 (root profile knobs) closed `759e209d`; PROMOTED DEFAULT-ON 2026-09-13 (owner pull; all four GOAT conditions PASS; `--no-default-features` is the tested flag-OFF path).

## The domain swap — the client half + the config surface, post-flip state (2026-09-10, riir-dapps Plans 023+024)

- The apex IS mainnet now; `devnet.ai.gist.rs` hosts the MOVED fleet ledger; the fallback pair (default→devnet ONLY) is load-bearing in the other direction; `cargo heal config set --url <alias|url>` / `config get` (`cf236f1a`).

## Issue 081 resolved — burn wire unit mismatch: end-to-end closed, rescale STOOD DOWN (2026-09-10)

- Client sent micro book value in the whole-KAT wire field (clamp-wiped the grant, poisoned the watermark); fix `e9eca71d` + the cross-repo unit golden; the rescale STOOD DOWN — the watermark row was already WHOLE-SCALE (the CAS guard refused without touching it). Lesson: a money unit has ONE name per side.

## Issue 087 resolved — kat_burn_stack e2e: stale harness units, not the account plane (2026-09-10)

- The harness bills 11 µKAT/run; `wire_kat_total(11) = 0 ≤ ack 0` is a legitimate Skipped — the harness was the stale side; fixture now bills exactly 1 whole KAT with a self-assert. Lesson generalizes Issue 081's: a contract change must re-pin its e2e the same day.

## Issue 080 resolved — the sticky-grace marker retired, server truth only (2026-09-10)

- `kat_contribution.rs` deleted (the forgeable `contributed_once.json` is gone entirely); gate predicate `ack.contributed == Some(true)` (server truth ONLY); tests re-pinned both directions; dated removal landed once the fleet was v3 (`143c5a8`).

## Issues 077 + 082 resolved — margin-weighted mining + the OOD axis (2026-09-09)

- Issue 077: the e^{−2M} margin law, OOD axis always-on; T3 verdict DEMOTE (retrieval-similarity margins do not select lint-bearing spans). Issue 082: R1 CONVERGENT VALIDITY DEMONSTRATED (gap −0.7608 on BOTH fresh families — the composition attribution held); `regime_probe` stays opt-in.

## Issues 083 + 084 resolved — the green-zero class and the telemetry-key consumer (2026-09-09)

- Issue 083: all 16 `#![cfg]`-gated test targets got their `[[test]]` rows, verified in BOTH directions (13 exact feature-set builds; SILENT-NOW 16 → 0). Issue 084: filed as 082, RENUMBERED 084 before removal (the OOD issue had consumed 082 — the standing fix is renumber + citation rewrite); `parse_supply` reads `*_micro` first, falls back to `*_kat`.

## Plan 117 — `cargo heal --refill`, the dev/test faucet refill (2026-09-09)

- Composes shipped wire surfaces (`HttpPayreqTransport` + `HttpWetrunTransport`); the client adds no host gate deliberately (prod never distributes a crank token); server truth wins on the gate input; exit 0 iff the final synced balance is positive; crank leg fail-soft.

## Both shell gates could have reported a PASS on an abort (fixed 2026-09-07)

- macOS `/bin/bash` 3.2.57 enters the EXIT trap with `$?` already 0 on an unbound-expansion/eval abort — a trap whose last command succeeds makes the abort exit 0; only a completion sentinel catches it. Both `scripts/ci_feature_guard.sh` + `scripts/ops_nightly.sh` repaired and verified against their real preambles. shellcheck does NOT find this.

## Batch-mining batch records + Role/domain/pipeline full record (was AGENTS.md lines 23–3043)

- Compacted out of AGENTS.md 2026-09-06; the Role/domain records + corpus-build batch narratives live below and in git history. NOTHING was deleted.

## Role

Multi-domain modelless code healer behind the `HealDomain` trait (Plan 001) — developer tooling, NOT game/training/chain. L0 rule distillation → L1 ternary SIMD drafter → L2 syn validator (+ opt-in domain oracles) → L3 Pareto search (opt-in) → L4 LoRA seam (inert unless installed; NOT promoted …)
Commits: `e7b1f89`.

## CF ops surface + the `.env` contract — full record (was AGENTS.md lines 3044–3177; Issues 044/045/051/062/065 resolutions + dashboard-auth state + deploy hazard)

## CF ops surface + the `.env` contract (Issues 044/045 — read before touching ops)

LLM ops plane: `riir-kat-housekeeping` worker, `riir-ops-dashboard` worker, nightly generator (`scripts/ops_nightly.sh`); credentials in `.env` (gitignored; pipe into `wrangler secret put` via stdin, never echo). Issue 051 T8 defer preserved: `fixer_regate` arms stay CF-pinned BY DESIGN (model comparisons).

## The `riir-clippy` auto-continue skill — full description (was AGENTS.md lines 3178–3212)

## The `riir-clippy` skill (auto-continue idle loop)

`.agents/skills/riir-clippy/SKILL.md` (canonical home THIS repo, global is a symlink) encodes the idle-time workflow — 13 queue items (fix issues → finish plans → clippy sweeps → resolved-issue hygiene → batch mining + dry-run → boundary check → substrate-first → benchmark sweep → online unblock → defer-marking → …)

## Production adoption — full record (was AGENTS.md lines 3213–3525; verdict evidence + resolved issues 037/038/050/059/060/061/066/067/068/069/070/071)

## Production adoption — `cargo heal` as the dev-time default (2026-08-24)

Verdict GO (live trial): 12/12 planted fixes landed, 2/2 divergence classes correctly refused, compile gate 2 checks / 0 reverts, idempotent. Global binary + post-mining intake (mining improvement candidates from the healer's OWN usage artifacts; seed inventory 8 ranked classes …)

## Guard-landing protocol — full record incl. the measured story (was AGENTS.md lines 3526–3583)

## Guard-landing protocol — a guard is not landed until the residue is counted

Measured, not hypothetical: the `227637e` guards were correct yet 32 pre-guard residue sites landed the next day. The screen is the claim: `cargo clippy --workspace --all-features --all-targets --keep-going` (not `check` — the guarded classes are accepted by check's typeck and rejected by clippy's; not default features …)

## Plan 001 multi-domain architecture — full record (was AGENTS.md lines 3639–3665)

Plan 001 generalized the clippy-only healer into the multi-domain `HealDomain` framework; Proposal 012's GPU kernel optimizer absorbed as `kernel_opt` (user correction overrode the "new repo" recommendation); cross-domain `--domain auto` fans out with the router verdict as a per-span ANNOTATION, never a gate (the 8-D centroids mis-routed fixtures).

## `kernel_opt`-specific layers — full record (was AGENTS.md lines 3666–3685)

1. `KernelExpertRouter` wraps katgpt-core `pick_domain<15, 8>` (8-dim activity vector, 15 per-category centroids, 15/15 reachable; `build_activity()` the consumer constructor; modelless argmax, zero alloc).
2. `KernelThermalRouter` — Plasma→Hot→Warm→Cold→Freeze (`ThermalTier` `#[repr(u8)]`); the scaffold returns Plasma (modelless-first); Warm/Cold/Freeze require 4090 CUDA + LoRA (deferred to riir-train).

## Feature Flag Discipline — full record (was AGENTS.md lines 3760–3809; per-feature batch narratives + corpus-growth history)

## Feature Flag Discipline

`default` = `["clippy_lints"]`. Per-feature records: rust_perf promotion (Bench 013/015/016/017/020 GOAT; 37/40 benchable rules Pareto-dominant incl. `regex-hoist-lazylock` 5443–5675× …)
Commits: `4bfe3b30`.

## Full text of remaining sections compacted in AGENTS.md (operative boilerplate — archived so nothing removed is unpreserved)

## Boundary contract — read `BOUNDARY.md` first

Full text preserved in AGENTS.md (canonical). Domain test: developer tool, zero game-domain coupling in the default build; enforcement via `../riir-ai/scripts/ci_boundary_contract.sh`; violations file the issue FIRST, add the drift row, then fix.

## Why this is a separate repo (not in riir-ai)

Full text in AGENTS.md. Borrows the drafter+pruner+corpus pattern from `riir-games-quest/quest_grammar` with zero game-domain coupling; default build's only public dep is katgpt-core; opt-in arms consume `../riir-infer` (ternary) + riir-rag (latent_retrieval).

## Documentation Shape

Full text in AGENTS.md: 11-folder numbered `.docs/` book; files inside numbered folders have no number prefix; `README.md` is the build surface.

## Numbering Discipline

Full text in AGENTS.md: monotonic never-reused counters per directory, one counter per directory ENFORCED (Issue 069 T3); katgpt-rs `scripts/numbering_drift_sweep.py` covers this repo. Research-note shape: born-complete records with a `**Status:**` line (RECORD / DISTILLED / NEGATIVE).

## 2026-09-11 — Plan 124: `--config-audit` (post-mining intake classes A+B consumed)

- Class A (default-is-a-named-const-nobody-field-reads) + Class B (assert-only-against-own-Default); probe-verified clippy fires ZERO on the inert shape; riir-chain 1 verified TP / 0 FP. Class C stays an intake row (needs git history).

## 2026-09-12 — Issue 089 T3: `--misses` generalized to every domain + the 09-08 bare-default regression fixed

- Per-domain frontier-ordered authoring queues; en-route: `--misses` had been exit-2 broken since 09-08 (bare default under every standalone mode); the first loader was an undercounting `collect()`; two "clean" clippy `--bins` lanes were INERT (required-features silently skip the target).

## 2026-09-12 — Issue 092 T1: the GW corpus-alignment PoC, measured and closed (defend-wrong NEGATIVE)

- GW precision@60 = base rate 0.017; name/keyword 0.083 = 5× base. Mechanism: surface-trigram distance is not fix-shape structure. Reopen: a semantic fix-shape embedding or a disjoint-vocabulary corpus pair.

## 2026-09-12 — Issue 093 T1: the per-run strategy-posterior PoC, measured WIN (defend-wrong)

- `NonergodicFilter` 41.7% vs 35.2/36.7 (McNemar p<1e-4), misspec-robust, store-independent. Harness lesson: revive-on-posterior-flip fired 356 times, 0 helped (frozen-context retry is the same bytes); revive requires the suppression CONTEXT to have moved.

## 2026-09-12 — Issue 094: trajectory covariability-class mining PoC, measured and closed (defend-wrong NEGATIVE)

- AUC 0.497 = chance; the failure is the STORE SCHEMA's (cumulative counters, last-verdict timestamp — no session axis). Reopen: per-event trajectory rows or balanced per-rule labels.

## 2026-09-12 — Issue 093 T2: the nonergodic driver wiring LANDED (gain-null on no-surface) + the orphan-report Windows blind-leg fix

- Driver `with_observer`/`with_revive` seams + the policy; both arms first-try-perfect on every real scaffold; the family-error test moves to the reopen trigger. Windows fix: canonicalize the git root before pathspec comparison (`\\?\` verbatim form).

## 2026-09-12 — Issue 098: the rule-corpus cross-OOO axis, measured PASS + wired (absorption candidates found)

- TF-IDF cosine (plain TF-cosine REJECTED — generic scaffold swamped rare op signatures); 3 absorption candidates found incl. clippy's own split of one lint detected unprompted (the calibration anchor); `score_history.jsonl` rows gain `cross_ooo`.

## 2026-09-14 — Plan 195 executed (mmorpg-editor issue 150): the UNIQUE carrier index, its reconcile twin, and the clash report that opens the file

- Landed on mmorpg-editor develop `e25f98a4`: UNIQUE index + `working_schema::reconcile_indexes` + the clash row; five plan amendments recorded (EDITOR_SCHEMA mirror + version bump; `drift_split`; duplicates counted before drop). editor-data 876/876 + 10/10.

## 2026-09-15 — Issue 108 T1+T2: the component-necessity flip-rate harness (CVRR at the dispatch seam)

`ComponentOverride` + `heal_fixpoint_cfg` (empty = byte-identical, PINNED) + `--necessity-bench`; smoke e2e's first real finding: `needless_return` solo_resolved=1 but Δdisabled=−17 — solo rate massively understates composed importance.

## 2026-09-15 — Intake class P22: `--platform-audit`, the platform-dead_code decl-vs-use cfg lattice

Items declared ungated whose every use sits inside a platform-gated context — invisible to any single-platform CI matrix. Validated against katgpt-pruners @ `ea4c2873^` (exactly NEON_U8; 1 TP / 0 FP over 5950 decls). First workspace sweep 14 rows → 3 TP / 11 FP …

## 2026-09-15 — Issue 109: the orphan-report FP specimens repaired (foreign-literal attribution + generic serde bridges)

- (a) per-file foreign-literal attribution with the workspace-sibling rescue (`scan_local_crate_roots`); (b) generic serde bridges harvested at turbofish call sites (stillborn → `bridge-cleared`, orphaned → `wire-dto` weak). Lesson: raw-string terminators `}"#` swallow following tests silently — when tests vanish from `--list`, suspect the terminators first.

## 2026-09-16 — the Issue-109 re-sight closed: scan-global struct field sets (the foreign-glob + local-glob shape)

- The bevy migration re-entered 4 rows through the documented undecidable shape; closed by the compile argument (`literal_is_field_mismatch` — a literal naming a field no local same-named decl has provably cannot be any of them); canaries byte-identical.

## 2026-09-16 — P31: the fn-A/fn-B inter-procedural wire-clearance (orphan-report; the riir-kat queue-writer intake)

- `serialized_concrete_param_types` (a fn serde-serializing its own concrete param contributes that type) + macro token-stream scanning (serde calls inside `writeln!`); riir-kat 16 stillborn → 4; remaining conservative gaps on record (turbofish `to_string::<T>`, method-shaped serializers, Deserialize-side classes).

## 2026-09-18 — Issue 124: the ops-plane ladder re-pointed at the riir-llm leaf

- The leaf owns WIRE MECHANICS (URLs, body builders, parsers, `OaiError` = alias of `riir_llm::LlmFailure`, timeouts, bearer hygiene); riir-clippy keeps POLICY (windowed-disable router, stats, pricing, cap). Behavior changes: free-leg 401/403 is STOP-class (was silently shifting the window onto the PAID leg); empty-content falls through; `groq_first` no longer names `dep:ureq`.

## 2026-09-22 — Issue 129: the cargo-heal scoop-bucket 0.1.4 manifest 404 (URL pointed at the v0.1.3 tag)

- One-line URL tag fix, verified end-to-end (sha256 byte-identical). Prevention: prefer the release.yml bucket-PR lane; when hand-editing, copy BOTH `url` and `hash` from the fresh release and curl once before pushing.

## 2026-09-26 — Issue 130: RRSI admission-generalization gate — closed report-only, both unblock paths measured shut

- T1: repo stratum δ = 0.000 (the oracle axis is deterministic per pinned toolchain — a zero-δ floor admits everything). T2 repeats: refuted BY CONSTRUCTION (no timeout/parallelism in the bench path). T2-OOD: the δ=0.247 window spread is corpus-state drift, NOT repeat noise (within-state repeats bit-identical). Live verdict wired into `--gate-calibration`.

## 2026-09-27 — Issue 136: the structural self-mutation lane landed (reef P1+P3+P5, Plan 175)

- `src/structural_admission.rs` (ungated pure: per-kind shape gates, kind-keyed review classes — 4 of 5 `AlwaysReviewed`, the reef P2 secret-shape scan, the `ChainState` CAS machine) + the gated content-addressed store (`.heal/structural/`; every touch re-verifies the hash; `CasRace` on moved state). NOTHING auto-mutates — activation is a separate owner call.

## 2026-10-06 — Issue 144: the dist README + CLI-help audit — T1–T5 landed; T6 dispositioned on the owner's re-arm posture

- T1 dist README rewrite + CHANGELOG (incl. three corrections beyond the audit's evidence table); T2 repo rename; T3 `--help`/`--help-all` split with internal plan/issue ids banned from the user page; T4 `--domain` choices derived from the compiled feature set; T5 EULA/LICENSE + the private-crate leak fixed at the `about.toml` level. T6 dispositioned NOT done: the testnet alias stays pinned (the recorded re-arm posture wins over a cosmetic help-text win).

## 2026-10-10 — Issue 159 CLOSED: the net-pin conflict posture refuses every run at startup — fixed `2e54d205`, verified

Found during the kat_ua (riir-kat 003 T15) landing's guard run; pre-existing and reproducible since `492381b2`. Root cause: under `--all-features` both net pins are on, so the `command_service_url()` conflict refusal fired at STARTUP (via the Issue-153 update check's URL resolution) …

## 2026-10-11 — Issue 089 CLOSED: the frontier-band curriculum delivered report-first; the admission gate stays declined on the record

Landed 2026-09-11→09-12 (`11c1799d` the self-winding tail): T1 `--frontier-report` (per-rule `r/f/n/p̂/LCB₅` + band-mass; snapshots append to `.benchmarks/frontier_snapshots.jsonl` with the `store` discriminator), T2 saturation candidates (report-only), T3 `--misses` generalized to all domains, T5 provenance weighting …

## 2026-10-11 — Issue 139 CLOSED: noise-weighted evidence consumed report-only (T3); T1/T2/T4 terminal-deferred behind the qualified tripwire

T3 LANDED 2026-10-01 behind `noise_weighted_evidence` (report-only `--frontier-report` censoring decomposition; live store 28 rules / 0 unseen — armed but vacuous on this data). T1/T2/T4 DEFERRED 2026-10-01 as measured VACUOUS (10 of 657 n≥2 groups mixed = 1.5%; prior-epoch σ̂ is 0 for 99.75% of groups) …
Commits: `9537e7f3`, `9ad5e21ce`.

## 2026-10-11 — Issue 140 CLOSED: insight-conditioned retry landed with its measured verdict; T4/T5 have an empty input population

T1 (distiller `src/insight.rs`), T2 (admission predicate), T3 (`InsightConditioning` at the `with_ordering`+`with_observer` seams; eval lane `--only insight`) LANDED 2026-10-01 …
Commits: `977ff1e4651c`, `cd756252`, `9cfd0c33`, `b72bb62f`.

## 2026-10-11 — Issue 157 CLOSED: span-conditional contrastive negatives DECLINED-for-now on volume; the tripwire lives in bench 111

Owner triage RESOLVED 2026-10-10 (verdict session `2b8a1316`, rounds 1–3 AGREE): the retrieval-negative consumer is NOT wanted today — ~12 negative pairs over ONE span (the v4 `rejected` label landed 2026-10-08), kill criterion 1 (volume-vacuous); NOT a mechanism negative …
Commits: `b41e1403`.

## 2026-10-11 — Issue 158 CLOSED: the Matryoshka-k re-test tripwire absorbed into its record (bench 109 + AGENTS.md)

The file was a tripwire by its own text; none of T-A/T-B/T-C has fired (corpus still at the Bench-109 generation; no k-subvector consumer shipped). The 133 negative's boundary stands: the shipped FIXED objective wins shallow-k everywhere (rig 134 vs ≤ 130); deep-k corpus-limited at 1.16 labels/span …
Commits: `007435e5`.

## 2026-10-14 — Issue 163 CLOSED: the conflict posture keeps its loopback lane (the --all-features hermetic tier green again)

Verdict AGREE (reviewer session `6bb9b19a`, 2026-10-14): option 1 — reorder the seam in riir-kat — landed `riir-kat 9a36759`: `ensure_net_allowed` checks the loopback/`allow-local` branch BEFORE the empty-overlap refusal (EMPTY check stays ahead of the allowed-set match …)
Commits: `2682d7a0`, `492381b2`.

## 2026-10-24 — Issue 170 CLOSED: the retrieval gate was RED at every latent_retrieval posture (router 60.3% < 72.3%) and no standing lane could see it

Found by Issue 169 T0's paired-baseline cross-check (Bench 120), verified pre-existing at plain `latent_retrieval`. **T1 attributed, NOT a defect:** growth competition at the SHARED 128-slot GlobalFreq vocab …
Commits: `4c02b8f8`, `80fb8920`, `013d5c04`, `746421f5`.

## 2026-10-26 — Issue 171 CLOSED: T0b package-scoped re-checks promoted (the RA pre-filter deferred on measurement, verdict AGREE)

Landed `1f77c585`: `fix_verify` implies `scoped_recheck` (GOAT PASS) — every verify round re-checks only packages the round's writes/reverts (own or dependency) actually touched; clean untouched packages skip the subprocess spawn + JSON parse. Kill-switch `RIIR_REFINE_SCOPED_RECHECK=0` …

## 2026-10-26 — Issue 172 CLOSED: all 16 pre-existing all-features failures accounted (14 fixed, one filed as 173, one closed via riir-dapps 138)

T0 verdict: `ci_feature_guard.sh` Layer 5c runs every test target at `--all-features`, so the 16 reds were a live red CI lane, not a dormant configuration — all 16 re-verified pre-existing at `8d731fd5^` (comm of FAILED sets empty both ways).
Commits: `fd4be603`, `e067e1b`, `6f52f25f`, `4085aa24`.

## 2026-10-26 — Issue 173 CLOSED: `latent_suggest_goat` G2 latency regression fixed at the source (1587 → ~680 µs/chunk), bar made posture-aware

T1 profile (macOS `sample`, line-tables release): the per-query hot path was riir-neuron-db's `Bm25Index::search` score accumulator, not riir-refine — std SipHash on a `HashMap<&[u8], f32>` outweighed the search body.
Commits: `ef8599a`, `12b1af4`.

## 2026-10-26 — Issue 174 CLOSED: CLI tests no longer adopt the box's real `~/.ssh/id_ed25519`; Issue 172's out-of-lane rows green

riir-auth `account_key` adopts `$HOME/.ssh/id_ed25519` IN PLACE as the account key when one exists, so every CLI test that ran `login` with only the account dirs isolated signed with the developer's real SSH identity on a box that had one and a minted key elsewhere — two code paths chosen by the box.
Commits: `7f076057`, `b543c256`, `3b89cba1`.

## 2026-10-27 — Issue 179 CLOSED: kat_account adopts the provider-identity substrate — all six items landed the same day

Landed `95bc8c18` (amo-auth-followup): `kat account` + `--info` render the
Commits: `eae0f05`, `1258eef`, `c130df9c`, `f22a5ec5`.

## 2026-10-27 — INCIDENT: a bare `git commit` in the shared worktree swept a sibling's staged work under the wrong message (`7f965bc3`)

Folded from `.issues/180_incident_commit_sweep.md` (removed per the noise

## 2026-10-27 — INCIDENT: a Protocol-H worktree sweep removed a staging worktree holding an unlanded commit; the misfired follow-up command then wiped a sibling's WIP in the shared tree

Three-fault chain, all measured in the reflogs (session: zed-amo fmt-census
Commits: `a2389e6`, `3a5acfc`, `d58afb51`, `c9923d2f`.

## 2026-10-28 — Issue 187 CLOSED: the migration proposal issue is FILER-authored; no GitHub write credential exists anywhere in the worker

Folded from `.issues/187_migration_proposal_filer_authored_no_worker_write_token.md`
Commits: `c12d9cb`, `0b143d5`, `7dec777c`, `9d35593`.

## 2026-10-28 — Issues 183 + 184 CLOSED: the migrate release law landed (owner-👍 authorization + rule-C weighted voting + the autonomous cron closer), rehearsed live on devnet; the live half superseded by the filer-authored flow

Folded from `.issues/183_migration_release_requires_owner_endorsement.md` +
Commits: `a7a1c13`, `86a1622`, `e968b3e`, `921d2739`.

## 2026-11-03 — Issue 195 LANDED + REMOVED: the escalation-chain placebo arm (the JevAct Table-3 falsification shape) — plus the FROZEN E0432 under-gate fix found while landing it

The three-arm measurement shape for the escalation chain: baseline (no
escalation) / real (seat rerank) / placebo (SAME trigger rate, BLAKE3-seeded
random pick over the pool the seat saw, no judgment). "Seat gain over
placebo" (paired LB95 > 0) is the only gain figure attributable to the seat's
judgment; "gain over baseline" is the harness's. Landing: `--arm PLACEBO`
(seatless, no verifier, frozen-gold scoring, manifest-alone posture — the
arm that LEGITIMATELY occupies the posture where FROZEN previously failed to
compile) + `--arm FROZEN --placebo` (the three arms in ONE pass, trigger-
matched by construction, the ATTRIBUTION verdict with the issue's
refutation language; the pre-registered T4.2 A1-vs-A0 read byte-unchanged
when `--placebo` is absent). The pick formula is auditable:
`blake3(case_id)` first 8 bytes LE, modulo the PRESENTATION_CAP-truncated
pool length. Policy home: `src/escalation_placebo.rs` (+ PRESENTATION_CAP
moved to `escalation_manifest` with a dispatch re-export). The standing
shape + claim-language law: `.docs/08_benchmarks/placebo_arm.md`.

**The defect found en route** (`70d5e072`, the cfg_row_implication class):
`--arm FROZEN` was gated `escalation_manifest` ALONE but imports
`escalation_dispatch` (manifest + a transport) — E0432/E0433 at
`--features escalation_manifest,cf_workers_ai --bin fixer_regate` (verified
before the fix). Now gated `all(manifest, any(seat_rerank, hosted_expert))`
with a loud runtime refusal naming the missing features (exit 2, verified).
Also en route: the INVALID-ledger flush before `exit(1)` in both frozen
arms — `std::process::exit` skips destructors and the BufWriter ledger was
silently lost on an invalidated read (the Bench-119 INVALID_WIRING ledger
precedent says an adjudicated invalid read keeps evidence; verified by
fixture: the wall fires at 20% drops and the ledger now survives).

Fixture e2e evidence (synthetic frozen set, /tmp, instrument proof not a
measurement): determinism bit-identical across runs; every pick verified
against blake3 by hand (c1=1 c2=1 c3=3 c4=1 c5=0); SKIP exit 3 with no row;
lib tests 5/5 at escalation_manifest; clippy 0-warnings at all touched
postures + default --all-targets.

**Owner-gated residue:** adopting the three-arm shape as the STANDING
convention for every future gate-shaped feature (the doc's Generalization
section records the template; the mandate is the owner's call).

Folded from `.issues/195_escalation_chain_placebo_arm.md` (removed per the
noise-reduction rule; claim lease zed-riir-refine-195 honored — claimed and
pushed `5c2851d4` before authoring, closed by this removal).
Commits: `5c2851d4` (claim), `70d5e072` (the arm + the fix), `41613d2c`
(this record).

## 2026-11-04 — Issue 206 corpus half: live-telemetry diagnose + the arm-A writer + the first templated note + the referee's UNDECIDED (support 4 < 30)

The re-open trigger fired (Batch 329 landed `f53555e04`; the sibling's
Batch-330 WIP `entries_57.rs` untouched — disjoint write sets). Harvested
the REAL telemetry both sources: blueprint strata (11 repos, 37 campaigns,
23 rules — 0 candidates) + the four trajectory stores (riir-refine 376 /
katgpt-rs 397 / riir-infer 8 / mmorpg-editor 315 rows; riir-chain's
store decodes EMPTY — 0 rows), aggregated per rule with the W/C component
split. The pinned predicate (attempts ≥ 8 ∧ share ≥ 0.5) flags exactly
ONE rule all-time: `hashmap-with-capacity` — 9/18, ALL W-class, last seen
15 d ago (~5 batches back; vintage disclosed in the note). Recent-14 d:
ZERO candidates. Watch (below the bar, not flagged): `redundant_closure`
0.48, consec 3, 6 d fresh. **Arm B population: zero C-class candidates —
there is nothing to demote** (deferred with that concrete reason, not
contention).

Arm A landed: `FailureClass` (W/C tags shared with
`component::ComponentClass`), `degenerate_context_note` (probe-derivable
values only — class, stage word, counts, share, epoch label; NO fix
content per the scope restriction), `CorpusBinding::compose_context_note`
(the composition gate: stale-epoch refusal + rule-present + diagnosis-
identity → the rendered note; the note never carries the binding digest —
the digest binds the pre-edit epoch, a landed note would falsify it by
construction). 16/16 module tests, clippy-clean, default lib 2835/0. The
corpus edit: `entries_03.rs` hashmap-with-capacity `context_notes: None →
Some(note)` (epoch `ac280021`), counts unchanged; the three annotation
count pins re-pinned 243→244 / 53→52 ×2 with the issue-206 lead clause.

The referee leg MEASURED, verdict **UNDECIDED by the pinned support
floor** (gen-5 admits exactly 4 fixtures containing the rule — 4 < 30,
structural for single-rule arms; no generation can exceed it). The A/B
itself (baseline ac280021 vs note-spliced corpus, one-off dev probe):
atom tables BYTE-IDENTICAL (14 atoms, 0 diffs — atoms are a pure function
of `buggy_code`), healed output of `gen5-k1-hashmap-with-capacity`
BYTE-IDENTICAL — gen-5 heal dispatch is compile-time, corpus entry text
is not an input: the bench axis is structurally identity. The note's real
effect surface (consumer-facing advisory + the latent index's corpus
text) is not bench-measurable. Kill criteria NOT fired (UNDECIDED ≠
miss); the NOTE rides as an annotated rule (normal corpus practice), the
WRITER LANE stays inert until a recent-window candidate exists — no
zombie machinery: 3 small functions over the landed module. Follow-up
recorded in the issue: the n≥30 bar may need re-pricing for single-rule
edits (a per-rule stratum cannot reach 30 on a finite fixture set) — a
referee-design decision, never a silent bend.

Commits: this one (writer + corpus edit + pins + issue + record).
Full diagnose table + honest-scope notes: `.issues/206` (kept open — the
harvest→bind→note CLI verb + arm B re-open on their recorded triggers).

## 2026-11-04 — Issue 203 CLOSED LANDED: the corpus lease migrates to the points read (the shipped `update`/`corpus` dead-end ends)

Filed from the first live-mainnet e2e of the shipped v0.4.0: `corpus`
printed an unsatisfiable rebuild hint and `update` refused naming
`kat_transport` — the plane the pivot deliberately compiles out. Root
cause: the corpus-lease refresh wire stayed on the KAT transport while
the release set moved to the points plane.

**riir-kat `2bc6020`** (the substrate half): the lease READ half moved to
the client tier — `LeaseReadTransport` (get_lease/get_segment) +
`HttpResponse` + `LeaseReadStatus`/`LeaseReadOutcome` +
`run_lease_read_phase` (the contract chain verbatim: decode+verify →
compat → diff fetch → stage → atomic install; no charge, no stamps); the
new `lease_http` feature carries the GET-only `HttpLeaseTransport` half +
the failover machinery (NO `/sync`, NO `/claim`, NO signing, NO QR — the
money surface stays kat_transport-only by construction); `LeaseTransport`
keeps the write half + money stamps as the kat_transport supertrait;
`run_update_phase` delegates the read chain and keeps the out-of-KAT
pause + the charge judge + the charge book; `kat_ua::apply` rides
`any(kat_transport, lease_http)` with the `X-Kat-Totp` factor arm
extracted kat_transport-keyed (the header literal must never ride the
charitable binary — measured bar-3 hard-zero hit, fixed by extraction).
4 new read-phase tests; 538-544 passed at the kat_transport postures,
444 at default+lease_http; clippy -D clean at five postures. COMPLETES
`fad9e1d`'s net-mainnet lib-test compile fix: the devnet const's test
sites now ride the const's own posture gate (the devnet rows are COMPILED
OUT of the pair table + the refill classifier under the pin — gating the
arms, not re-literalizing).

**riir-refine (this commit)** (the consumer half): `points` gains
`riir-kat/lease_http`; `kat_lease_client` re-exported under
`all(points, not(kat_service))`; `points_lease.rs` (`run_points_update_at`
— the offline law, the points dial law, the net pin, the gain renderer;
`resolved_lease_url` shared with the run-context partition);
`run_points_corpus`'s dead-end fork → the working offer; the Update
dispatch points arm (kat_transport keeps the kat lane + its charge book);
the run-context gates `any(kat_service, points)` with generation wording
(scan-surface clean of the bar-1 classes) and the points partition
resolved through the SAME points dial law (an install and the runs that
read it name one partition); `maybe_auto_corpus`'s points arm (the
hands-free refresh works in shipped builds, NotModified silent).
charitable_gate: bar-2 names `lease_http` (GET-only read transport,
explicitly not the money plane); R2 records the standing rule that
`RIIR_REFINE_KAT_SERVICE_URL` can NEVER ride (its name contains the
KAT_SERVICE hard-zero substring — measured: pulling the KAT dial seam in
tripped bar 3, so the points posture resolves through the points plane's
own env).

**Gates + e2e**: CHARITABLE_GATE PASS (hard-zero zero · mainnet 2/12 ·
R2 4/4 · bar-1 zero · --mine typed refusal · leak-scan PASS); refine lib
2852 (points) / 2836 (default) / 2876 (kat_transport) · g10 battery 13/13;
clippy -D clean at default / points / kat_transport / the release set.
LIVE (release-set binary, net mainnet): `update` fetched + installed
epoch 2971 (74 rules) — `never billed`; the second call 304'd; offline
typed refusal; the next scan printed `corpus: running the refreshed rule
set (generation 2971, domains: clippy)` — the installed epoch feeds the
run overlay end to end. Residue (owner acts, recorded in the issue's
sister findings): the tuna.riir.ai custom-domain DNS row; the join
Device-Flow dashboard act.

## 2026-11-04 — Issue 204 CLOSED LANDED: the contribution feed — join arms the auto-send (the owner's UX law), the points plane grows /points/contribute

The fix run-end's "unfixed" evidence now flows to the network when the
user is joined: consent `Answer::Joined` (join writes it, leave
unwrites — the state machine already carried the law) auto-sends
per-rule written/declined counts over the new `POST /points/contribute`
(the joined-identity lane; anonymous stays the `--stats` plane).
Three halves: riir-ledger `a1ee0fb` (the wire DTOs — counts only, the
privacy floor by shape, goldens + the privacy census; the machine label
deliberately dropped — T16.1), riir-dapps `21b461e` (the plane + route:
the run tombstone FIRST-WRITE-WINS, per-rule counters on the points:
family inside the settle anchor's chunked_root fold, the join signature
family + the canonical-order law, the ACTIVE-binding gate with the
typed not_joined refusal; 3 contract tests, 16/16), riir-refine (the
client fold+sign method, the run-end tail — one 📡 line, ~5 s, never an
exit-code change; the join CTA suppressed while the feed is armed;
`tests/points_contribute_feed_law.rs` both directions + the shape
floor). CHARITABLE_GATE PASS. Live-probed: Joined → the tail dials and
surfaces the deployed worker's typed not_found until the route deploys
(the deploy + the bench-018 ledger row are the owner lane); Never/Unset
→ zero data sent. Found + fixed while landing: the points_client env
race (the service-url env test vs parallel client-construction tests —
a static lock serializes; the contribute tests exposed it). The v1
payload carries the outcome strata the run already computes; the
shape-hash miss axis is the v2 wire field when a client-side aggregator
exists — deliberately not invented sloppy.

## 2026-11-05 — Issue 206 CLOSED per delegated-owner verdict: the c′ referee filed as issue 209 (probe-authored corpus repair, full arc)

The corpus half LANDED in three steps: the module (`src/corpus_binding.rs`,
2026-11-04 — diagnose → BLAKE3 epoch-keyed binding record → stale-refusing
compose gate), arm A (the templated `context_notes` writer + the first live
edit on `hashmap-with-capacity` @ epoch ac280021, pins-manifest same-commit),
and the harvest→bind→note CLI verb (`src/bin/corpus_diagnose.rs`,
`289cab470` — 15 stores / 1,539 rows folded, the one candidate mechanically
reproduced, `--bind` proof through the live-epoch compose gate, REPORT-ONLY,
blind-walk exit 2). Arm B deferred with a concrete reason (zero C-class
candidates at the pinned predicate — reopen trigger moved to issue 209 T4).
The referee leg measured UNDECIDED-BY-STRUCTURE: gen-5 admits exactly 4
fixtures carrying the rule's atom (4 < the pre-registered n ≥ 30 support
floor — a per-rule stratum cannot reach 30 on a finite fixture set), and the
bench axis is compile-time dispatch (atom tables + healed output
byte-identical baseline vs note-spliced), so the fixture A/B cannot decide
single-rule note edits in either direction. Delegated-owner verdict (Claude,
round 1, REVISE → **c′**): (a) keep-n≥30 leaves the referee permanently
unable to judge its own input; (b) the zero-flip floor cannot fail when the
edit provably misses the bench axis; (c′) replaces the EVIDENCE SOURCE —
structural-identity certificate (BLAKE3 atom+healed digests in the binding
record) where the axis is provably untouched + a telemetry before/after
referee on the rule's own live failure rate (one-sided Beta-LCB95 on the
failure-rate drop, split at the edit epoch, n ≥ 30 post-edit attempts,
co-epoch difference-in-differences control vs un-noted W-class rules,
8-batch starvation kill window, PENDING never folded into a pass). The
11-04 note re-enrolls as case #1 (post-edit window starts at ac280021).
Batch/multi-rule arms unchanged (fixture A/B + paired LCB95 > 0 + n ≥ 30).
The pre-registration is `.issues/209_cprime_referee_telemetry_before_after.md`
(highwater bumped 208 → 209) — pinned BEFORE any data was read, so no silent
bar-bend. The stale-epoch observation (the 11-04 note's epoch label vs the
live corpus epoch) is EXPECTED: the compose gate's stale-epoch refusal is
the policing working as designed. The note itself stays landed as normal
advisory corpus annotation (annotations carry no GOAT gate). Issue file
removed per the noise-reduction rule — full arc in git history
(`git log --follow -- .issues/206_probe_authored_corpus_repair.md`).

## 2026-11-06 — the scan perf lane LANDED: parallel precompute (3.4×) + byte-weighted ranges + the ⏳/⏱ run-cost lines (owner UX ask, no issue file)

The serial per-file scan was the run's floor. `374394d0f`: read + secret + suggest
hoisted into a scoped-thread PARALLEL phase, default-on
(`RIIR_REFINE_SCAN_PARALLEL=0` demotes byte-identically) — `suggest_file(&mut)`
stays single-threaded by the G4-scratch discipline, so each thread rebuilds its
OWN matcher at the identical posture (lease overlay + active-set + standing
depth policy); the armed escalation seat keeps serial (the hosted
deadline/rate-latch contract); matcher-build failure exits loud pre-thread;
thread panics propagate via `resume_unwind`. Measured A/B same binary on
mmorpg-editor (770 files, 63 MB, ~7 ms/span): 53.3 s → 15.7 s wall (3.4×,
8 threads), stdout byte-identical vs the serial arm, the roll-up (770 files ·
7048 spans · 159 findings) matches. `2986c4a92`: file-count chunks let the
1.5 MB monster file pin one thread — greedy BYTE-PREFIX ranges keep slices
contiguous (order preserved, results byte-identical) while balancing
bytes/thread; re-measured 17.8 s parallel vs 55.5 s serial (3.1× same build).
The same commit adds the two UX lines the owner asked for: the
`⏳ this is CARGO CLIPPY compiling the workspace — cargo refine is waiting, not
working` notice at oracle spawn (an oracle-on 4-file run is 97% cargo clippy:
31.8 s of 32.8 s), and the end-of-run `⏱ clippy | scan | refine` phase-blame
split (only the legs that ran; the oracle-off run's scan leg is the line that
moves). `86324551` (follow-up): dropped a dead `scan_started` shadow in the
parallel arm — an unused-variable red that broke clippy -D warnings (Layer 5a)
for every lane on develop; the outer binding already covers both arms. Both
lines are in the AGENTS.md CLI UX contract (same commit). Direct owner-ask perf
work — no issue file; the full measurements live in the two commit messages.

## 2026-11-06 — Issue 209 T1–T5 LANDED: the c′ referee — telemetry before/after + the structural-identity certificate (verdicts PENDING, case #1 enrolled)

`a6eb6be0` + `a7307895` (zed-ceeedd52@m3, the issue 206 delegated-owner
follow-up): new ungated module `src/corpus_referee.rs` — a store-free state
machine over the dependency-inverted `AttemptRow` view (the state machine + LCB
math + verdict table test at DEFAULT features; the `TrajRowDoc` mapping is the
one `latent_retrieval`-gated seam). T1: `BenchIdentity` — domain-separated
BLAKE3 over the gen-N atom tables + healed output —+
`CorpusBinding::with/verify_bench_identity`; the binding digest domain bumps
v1 → v2 (safe: nothing persisted in the wild; the certificate folds the record
identity; an ABSENT cert field is not an axis move — the pre-209 binding shape
passes through). T2: `split_windows` partitions per-row `last_seen_at` vs the
edit epoch (untouched rows = pure pre-edit evidence); controls = rules with
evidence on BOTH sides; the control drift is a deterministic sorted median
(`f64::midpoint` at even n). T3: the pre-registered bar =
`best_belief_score(f_pre, s_pre, 0.025) − best_belief_score(f_post, s_post,
0.975)` — the Bonferroni split of LCB95 across the two windows (joint ≥95% by
the union bound; the katgpt-core `best_belief` LUT/closed form, zero new
deps); PASS = lcb_drop > 0 ∧ drop > control drift (the DiD gate — the
false-attribution pin); verdict states PASS / FAIL / PENDING /
UNDECIDED-by-starvation (8-batch kill window), PENDING never folded into a
pass; 16 tests incl. the four-state table, the DiD bind, vintage, starvation,
and the enrollment-file round-trip + unknown-version refusal. T4:
`corpus_diagnose --referee [<rule>]` (REPORT-ONLY; the read BUMPS the batch
counter and persists it — a report that forgets its own observations would
re-count the same epoch forever) + `--enroll` (atomic machine-local ledger
`.refine/corpus_referee_enrollments.json`, unknown-version refusal). T5: case
#1 `hashmap-with-capacity` @ ac280021 enrolled (pre snapshot 9 fails / 18
attempts, compile bucket, edit_ts 1793793600); the live read (15 stores /
1,557 rows): PENDING (BelowSupport) — 2/30 post-edit attempts, 6 controls; the
snapshot-over-3-stores population bias disclosed in the enrollment record
(conservative against PASS). Gates: 16/16 referee tests, default lib 2873/0,
clippy −D clean at both postures (default + latent_retrieval --all-targets),
rulewright-first mechanical fixes (6 edits via `cargo refine --verify`) +
manual semantic fixes (`manual_midpoint`, `assert_is_empty`). The referee is
now the STANDING read — verdicts accrue passively as the stores grow; the next
meaningful event is a read at n ≥ 30. The issue stays OPEN until then.

## 2026-11-10 — Issue 220 CLOSED: the adoption-gate REAL-store G3 cell executed (Bench 148)

The G3 cell (katgpt-rs plan 633 T3) ran under lease `zed-m3-i220-g3cell`
(epoch 1794335612, claim `ad0711680`, bars pre-registered BEFORE the run;
instrument `4038536c6`; record `.benchmarks/148_issue220_g3_real_store_cell.md`).
Verdict: honest split — G3-b (5 α-flips, all the zero-rejection tie class at
the α=1 endpoint) and G3-c (3/5 dominant refusals below the 0.90 noise bar;
1-row-evidence refusals flip at ≈p) FAIL as pre-registered; G3-d PASS; G3-a
PASS as NOT-VACUOUS (16/17 destructive consults refused; the one divergence
from the keep-incumbent default is the exact-tie PROCEED at the DEFAULT α —
routed to katgpt-rs issue 994 with the tie-rule widening). `adoption_gate`
stays opt-in; consult quotability is per-consult measured stability ≥ 0.90
(today 2/34: instinct-vwc, auth-unngc); T4 deferred by the delegated owner
(Claude REVISE verdict, session `3e68878e-6d79-42e1-88ad-71167e81eccf`, all
four revisions applied); seat leg unmeasured (0 seat rows). The issue file is
removed per the noise-reduction rule; its full life is `git log --follow --
.issues/220_adoption_gate_consumer_intake.md`. Re-run triggers: the noise leg
when dao/deployer/grams windows grow, the seat leg on armed seat traffic, the
full cell after the issue-994 tie-rule decision lands.

## 2026-11-10 — Issue 219 REMOVED (done): the gist-rs → riir-ai org migration closes

The issue file is removed per the noise-reduction rule; every residue it
tracked is landed or owner-confirmed. A2 (prod redeploys: kat-service gen-2
net-leg at `49a59d0`, reflex-site `84730a68`, rethink `2108dbd0`) CLOSED
2026-11-08 with all five live surfaces probing 0 gist-rs org refs; A3 (the
4090 disk-full incident) RESOLVED 2026-11-08 with the gitsync lane verified
end-to-end over the flipped remotes; and A1 (the Actions PAT/secret rescoping)
is recorded DONE by the later 221 session (issue 221 P4's deprecation
sequencing: "issue 219's A1 PAT rescope already done"). The drift-ledger
observations (amo's 2026-11-10 remote flip, the ENOSPC misdiagnosis lesson,
the 308 redirect confirmation, the game `.git` lock sweep) live on in git
history (`git log -- .issues/219_gist_rs_org_migration_owner_residue.md`);
the cross-repo landing records stay in dapps bench 018 (`c0fa14f`). Removed
at HEAD `22666bfa8` lineage; the `.highwater` (223) is untouched — numbers
are never reused.

## 2026-11-14 — Issue 236 LANDED/REMOVED: the shrink-to-fit exact-fill guard (G5c)

The live wrong-heal from riir-infer's int_ref lane (six dead
`shrink_to_fit()` heals on exact-fill builders, hand-reverted at riir-infer
`7340300`) is closed at the root: the proposer's new G5c refuses the fire
when the hint is a pure product (`m * n`) AND the push structure PROVES the
exact fill — a single unconditional chain (`for 0..m { for 0..n { push } }`
shape: every non-leaf level pushes only through its unique top-level child,
leaf = exactly one unconditional top-level push, no `break`/`continue`/
`return`/`?`, no shadow re-let, no other len-mutator in or beside the chain,
every bound derivable) whose bounds multiset equals the factors multiset.
Anything unprovable keeps the incumbent fire (`n * 2` + one loop is the
shipped over-provisioned arm; a guessed hint still fires) — the miss costs
nothing, the wrong heal costs a revert. Two bound-extraction fixes came with
it (same admission logic): inclusive ranges (`0..=n` iterates n+1) and
non-zero-literal starts (`2..n`) are now UNRESOLVABLE bounds instead of
matching the end text. 13 new tests (the I236 class silent; sibling loops,
conditional leaf/child, outer direct push, straight-line push after the
chain, break, inclusive inner, shadow, mismatched factors all still fire);
3890 lib tests green; clippy `-D warnings` ×3 postures; real-lane screens
post-guard: riir-infer int_ref ops+tensor 0 emitted, riir-games (230 files,
2102 spans) 0 emitted. Score-bench run 254 appended (no floor movement).
Binary rebuilt + installed at the release set before push (bin-age law).
Residue: the full workspace compile screen was NOT run (cycle budget — the
tier-1 grep counts ~30 hand-authored `shrink_to_fit` sites in riir-games,
none healer-emitted; the rule's suggest screen over that lane is 0, so the
emitted-class residue is 0 in both dense lanes). Issue file removed per the
noise-reduction rule; full life: `git log --follow --
.issues/236_shrink_to_fit_wrong_heal_exact_fill_builders.md`.

## 2026-11-14 — Issue 232 T1 LANDED: the consumed-window ledger (the T³
holdout-epistemology extraction's strongest item, report-only first)

Feature `consumed_window_ledger` (opt-in, default-OFF, no implies) ships
`src/consumed_window.rs`: the ledger of WHICH outcome windows each selection
consumed (BLAKE3 digest over the canonical traj-row encoding, store key
order) + the per-window REUSE counter + the per-selection index + the
per-event log; versioned JSON persistence (atomic tmp+rename, cold-start on
missing, loud refusal on unknown format_version). The verdict law is
report-only end to end: `WindowRead::Consumed{reuse}` names the re-judgment
UNDECIDABLE, the report line pins the word, and NOTHING refuses — the
replay runs byte-identical to the ungated call. The traj-store hook
(`consumed_window_digest` + `recompute_elo_with_ledger`) composes with
`latent_retrieval`; the CLI lane (`--recompute-elo`) consults the persisted
`.refine/window_ledger.json` and prints the line (smoke-verified: FRESH →
reuse=1 UNDECIDABLE → ledger persisted, replay idempotent both runs).
G1 fixture `tests/consumed_window_g1.rs` ([[test]] required-features row:
consumed_window_ledger + latent_retrieval — the green-zero trap fenced):
own-window flags, disjoint-window proceeds, the k-th-reuse probe pinned at
k=2, and the synthetic-truth degradation over an 8-round self-confirming
append loop (truth = the PL conversion of the seeded win probabilities;
deterministic integer-arithmetic sampling — no RNG, the global-rng-gate
discipline). Class honesty: reusable-holdout / adaptive data analysis
(Dwork et al., Science 2015) + Bai et al. arXiv:2010.05843 are the known
classes; the delta is the surface ledger, never a novel mechanism; NO T³
constant imported (the knee, if a cell ever arms one, is measured here
first). Posture gates: clippy ×4 postures (lib + bin), lib tests 3890
default / 4035 feature+latent / 3895 lone-feature, fmt, feature-off
byte-identical by construction. Landing commit: the T1 row in `.issues/232`
names it; the issue stays OPEN with T2–T5 unchecked (the correlation cell
is the next gate per the proof-path ledger; no promotion talk before it).

## 2026-11-14 — Issue 232 T2 LANDED: the half-split agreement readout (the
T³ ⟨∇L_A,∇L_Q⟩ gradient-free analog, report-only first)

Feature `half_split_agreement` (opt-in, default-OFF, no implies — std +
blake3 only) ships `src/half_split.rs`. The reading was adjudicated at
design time: an entry-level random rule split was REFUSED (two scorers
over disjoint rule sets cannot agree on a rule id by construction — a
dead readout), so the corpus's A/Q split is realized as the corpus's two
text surfaces — the A half = each rule's trigger exemplar (`buggy_code`),
the Q half = the resolution exemplar (`fixed_code`); pick-agreement =
both views name the same rule over a shared neutral probe set. T³'s L2
lesson is encoded: a probe confirmed only by the surface that produced it
is self-confirming — agreement requires BOTH views. Class honesty:
query-by-committee / ensemble disagreement is the cousin; the delta is
ONE predictor class over two corpus views (disagreement localizes the
PROBE — view-ambiguity — never predictor diversity). The scorer is
exact-integer cosine over the `span_embed` i8 vectors (Issue-940 family:
canonical rule-id walk, sequential folds, one strict tie rule = equal
score → lexicographically smaller id; BLAKE3 digest over the canonical
encoding with f32 scores as exact bit patterns). Calibration by
construction (both views share the embedder + scale — no transform, no
softmax); no T³ constant imported; no decision threshold exists (rates +
mean gap only) — T3's multiplicity predicate owns any arming. The CLI
lane `--half-split-report [PATHS…]` probes fixed 12-line windows (window
= stride), refuses BLIND reads exit 1 (no compiled domain / zero probe
spans — never a green zero) and refuses feature-less builds exit 2 (the
corpus-gap shape; the positive dispatch is feature-gated WITH the flag
refusal so the bin compiles at every posture). Real-tree smoke: 1574
rules, 34807 windows over src/, pick-agreement 9.7%, mean |top1 gap|
0.0293 — the lane runs; what the signal predicts is the correlation
cell's question. G1 `tests/half_split_g1.rs`: the digest pin (df6ea53e…,
re-pin only with a recorded reason), view-mapping self-match pins
(integer-exact 1.0 on the owning view — engagement proof), the agree
axis (both-surfaces concat → both views name the rule), the flip axis
(crossed concat → A=iterator_push, Q=read_exact — the close call being
priced is read_exact's one-token-different buggy/fixed cousin), the
honest tie row (zero vector → 0.0 everywhere, reported never declined),
input-order independence, refusal-vocabulary absence, and the CLI lane
end to end (window partition, content sensitivity, same tree → same
digest, blindness refusals). Posture gates: clippy `-D warnings` lib ×4
+ bin ×3 postures, lib tests 3890 default / 4037 feature+latent / 3897
lone feature, fixture 5/5, fmt clean, pins_manifest PASS, numbering gate
PASSED, bin mode-flag pins pass. Pre-existing disclosure: at HEAD
e9934610, `corpus_stats_needle_tests` FAILS (kernel_opt needle 1097 vs
runtime 1081 — Batch-357/360 kernel corpus growth vs the needle; the
zed-m3-b357-moeshift lane's accounting, plan 367 lease live — yielded,
not fixed here) and `cf_workers_ai.rs` cannot parse under edition-2024
rustfmt (`gen` as an identifier — the gate's skip_children invocation
still reads lib.rs clean; noted, not fixed). The issue stays OPEN with
T3–T5 unchecked (the correlation cell is the next gate; no promotion
talk before it).

## 2026-11-14 — Issue 232 T3 LANDED: the multiplicity-gated arming
predicate (L1's ordering law)

Feature `multiplicity_gate` (opt-in, default-OFF, no implies — std
only) + `src/multiplicity_gate.rs` + `--multiplicity-report`. The
fence: a surface failing reuse-dominance (`total < 2·units`, exact
integer) refuses `OnePassSurface` — 1-pass surfaces (the chain/quorum
shape) never arm at any multiplicity, and the refusal is structural
(no bypass constructor). The knee = the encounter-mass median (largest
m with `2·mass_above(m) ≥ total`; exact-half ties arm LATE) — measured
per surface from the histogram, nothing imported (T³'s 4-pass knee is
training-surface). The gate = `σ(1.0·(m − knee))` over the unit's OWN
counter — sigmoid never softmax (the fixture's same-knee
different-shape bit-identity row is the discriminator);
`armed ⟺ gate ≥ 0.5 ⟺ m ≥ knee`, `gate(knee)` bit-exactly 0.5, no
second threshold anywhere. Issue-940 reclassification recorded at the
site: the knee integer-exact, the gate VALUE an f64 exp render — local
report-only, never a sync crossing. The real surface (the fixer's
per-rule outcome encounters in `.refine/trajectories.kv`, folded per
`lint_key`) measures on this box: 18 units / 229 encounters / repeat
share 92.1% → REUSE_DOMINANT, **knee 51**. The real-surface finding:
the store legitimately carries zero-outcome rows (seed/pending tier-1
rows — 21 of 144 here); the feeder excludes them with a named count
(`excluded_zero_outcome_rows` + one stderr disclosure line) and
measures encounters (verdicts, not row existence), while the module
`MalformedZero` law stays for true histogram input. Blind/corrupt
refuse exit 1; ONE_PASS is a measured verdict (exit 0). G1
`tests/multiplicity_gate_g1.rs` 7/7 (truth table with byte-identical
unarmed vocabulary, per-surface knee measurement + order independence,
the [2,2,4]→4 tie row, the fence incl. the exact `total == 2·units`
boundary pass, never-softmax bits, blind/malformed discrimination, the
store e2e seeded [6,2,1,1] → knee 6). Posture gates: clippy `-D
warnings` lib ×4 + bin ×3, lib tests 3890 default (byte-identical to
the T2-era baseline) / 4038 feature+latent / 3897 lone feature, mode
pins pass, pins_manifest PASS, numbering gate PASSED, lease lint
clean. Pre-existing disclosures (not mine, routed): the fmt gate reds
on unpinned `.plans/b360_g1_preflight.rs` (committed unformatted by
the Batch-360 lane at `2276a6c2`) and `cf_workers_ai.rs` still
unparseable under edition-2024 rustfmt (the `gen` issue). The issue
stays OPEN with T4–T5 unchecked; the correlation cell stays the
standing gate.

## 2026-11-14 — Issue 232 T4 LANDED + CLOSED MEASURED-NEGATIVE: the
source-case-first gate (L3's law)

Feature `source_case_gate` (opt-in, default-OFF, std only) +
`src/source_case.rs` + `--source-case-report`. Two mechanical decline
classes only: NoOp (fix byte-equals the trigger or is empty) and
Uphill (cos(fix,buggy) > cos(fix,fixed), SIGNED + EXACT integer —
sign quadrant first, then the squared cross-multiplication, i64 with
~67× headroom; strict > so ties pass and the near-identical-exemplar
cousin resolves epsilon-free). No distance floor — the random axis is
a continuous reported metric (mean max-cosine), never a decline class.
The confusion readout weighs verdicts by the rows' outcome counts;
no-rule and zero-outcome rows disclosed; the T1 hygiene line consults
the ledger READ-ONLY (never saves). The G2 bar was PREREGISTERED in
the claim commit `709a521d` before any measurement: recall ≥ 50% AND
false-decline ≤ 10%, else the gate closes with the numbers.
**The lived-store readout on amo (126 rows, win 182 / fail 15):
recall 20.0% (3/15), false-decline 23.6% (43/182) — MISS on BOTH
legs; the wiring cell does NOT open; the gate closes
measured-negative.** The structural confound (the finding): a winning
fix is typically a minimal edit of its trigger text, so it embeds
closer to the rule's buggy exemplar than to the fixed exemplar — the
Uphill class mis-declines ~93% of the time on lived data. The
comparator itself is fixture-proven correct (role inversion flips the
verdict); what failed is the signal's lived alignment, not the
arithmetic. Re-open condition: a store that durably splits verified
from compile-only wins could re-read the false-decline axis against
pure lint-resolution truth — a NEW pre-registration, never a silent
retry. G1 `tests/source_case_g1.rs` 7/7 + module tests 7/7 (the bar's
MISS and PASS shapes both demonstrated on fixtures). The feat+latent
counts now RECONCILE: each session's number is feature-set-relative
(shared baseline 4030; T2's 7 + T3's 8 + T4's 7 gated module tests
each measured with their own feature + latent) — the T3-era "−7
discrepancy" was the T2-vs-T3 test-count difference, no stale-target
artifact. The issue stays OPEN with T5 unchecked; T5's premise (a lone
held-out signal never reverses an armed lane alone) is unchanged — its
composition reads T3's arming + T1's window verdict, not T4's declined
signal.

## 2026-11-14 — Issue 232 T5 LANDED: the two-signal composition (L5's law)

Feature `two_signal_composition` (opt-in, default-OFF, no implies — std
only) + `src/two_signal.rs` + `--composition-report` (+
`--propose-reversal`). The law: a lone held-out window must never
single-handedly reverse an armed lane (L5: the holdout signal ALONE was
+0.021 WORSE than nothing). A reversal COMMITS only when BOTH landed
signals agree — the window half is FRESH (T1's ledger; a consumed
window's signal is UNDECIDABLE and corroborates nothing, independent of
the arming side) AND the arming half corroborates (T3's OWN consult says
the premise failed below the knee, or the surface refused on the
`OnePass` fence — no new threshold, no new constant: the composition
only ANDs two landed predicates). Blind and malformed surfaces yield NO
composition at all (exit 1 — a blind readout composes nothing, never a
verdict). The truth table is 2×2×2 (consult × freshness × proposal) and
exactly ONE row commits — the fixture pins the whole table. The
committed decision is ONE artifact carrying every fact that produced it
(versioned render, v1); candidate probes evaluate on side state
(`SideState::fork` — T³'s φ is throwaway) and the serving artifact
mutates ONLY through `commit`, which applies its closure ONLY for a
Commit verdict — no bypass constructor, the discipline is structural.
Report vocabulary only: UPHOLD/COMMIT/UNDECIDABLE are verdicts, never
phrased refusals (the banned word family greps clean). T4's closure is
respected: the composition reads T3's arming + T1's window verdict, not
T4's declined signal. **Real-store smoke on amo:** the live traj store
(24 zero-outcome rows excluded, disclosed) measures reuse-dominant →
consult at the knee HOLDS; the canonical digest `3691a6472d82` reads
FRESH in the ledger (reuse=0, READ-ONLY — the report never records);
no proposal → UPHOLD/no-proposal (the standing state); the hypothetical
proposal → UPHOLD/lone-window — the L5 law demonstrated on lived data.
Refusals: the charitable posture (latent only) refuses `--composition-
report` exit 2 naming the rebuild; `--propose-reversal` alone refuses
exit 2 (a modifier guard in BOTH parse_args and the pinned
validate_mode_flags matrix, BEFORE the no-mode error — the ordering
law; the mode is standalone, the modifier alone is not, and the mode's
dispatch arm returns before validate — the valid pair's remaining
validate verdict is the scan-mode no-mode error, pinned as the
discharge proof). **G1** `tests/two_signal_g1.rs` 6/6 (required-
features the full composition set): the lone-window refusal row (write
path shut, serving byte-identical), the corroborated commit row (the
one write path fires), the side-state probe seam (fork mutations never
touch the serving artifact), the consumed-window UNDECIDABLE on the
real ledger (poison independent of the arming side), the store-surface
e2e (measured knee 6; the ledger read stays read-only — the file never
appears), and the pure-function + one-committing-row truth-table pin.
Module tests 8 pure + 1 producer-gated. Gates: clippy `-D warnings` lib
×6 postures (default / no-default / lone / +latent / +ledger / the
full composition set) + bin ×3 (default trio / full / no-default), lib
tests 3890 default (byte-identical) / 3898 lone (+8 pure) / 4038
(+latent) / 4052 full posture, fixture 6/6, bin tests 37 passed + the
PRE-EXISTING `corpus_stats_needle_tests` failure (kernel_opt needle
1097 vs runtime 1081 — the disclosed zed-m3-b357-moeshift lane's
accounting, plan 367 lease live, yielded), mode-flag pins pass (the
standalone table row + the modifier guard row), fmt clean on touched
files (the pre-existing b360 + cf_workers_ai disclosures unchanged),
pins_manifest PASS, numbering gate PASSED, lease lint clean. En-route
repair (disclosed): `tests/consumed_window_g1.rs:157` — a PRE-EXISTING
unused `digest` warning from T1's landing (the test target was outside
that cycle's lib+bin clippy gate) silenced; `src/two_signal.rs` took
the rulewright's 5 mechanical edits (doc backticks, the writeln
newline law) + 1 manual residual (a backtick site the fixer missed).
The issue stays OPEN with nothing checked remaining — T1–T5 all
landed; the correlation/utility cell (each signal vs later measured
holdout deltas) is the standing gate before any promotion talk.

## 2026-11-15 — Issue 237 CLOSED-NEGATIVE + removed (the noise-reduction rule); issue 238's blind-class claim line made canonical

**237 — selection → composition descent** (bench 151 `4a35b11b`, zed-07a26ed5@amo, lease folded with the verdict): **NO-GO** — arm-a compose-all 0.9643 = arm-b order-only 0.9643 byte-identical (the ordering axis is a measured NO-OP); arm-c fitted-level subset 0.3929 (Δ−32 resolutions to save one created lint); falsification HOLDS; the damage concentrates in the 24 multi-target fixtures — composition breadth is the fixpoint's fuel, not over-composition; `K_ij` = 0 disclosed. Re-open ONLY on a pair-effect-pricing consumer. Instrumentation stays report-only (`--composition-ab`, bench-only behind `score_bench`; default heal path byte-identical). Full text: git history of `.issues/237_rating_energy_composition_descent.md`.

**238 — claim-line format repair** (the 1176 blind class, found by this sweep): the live lease (zed-m3-ane-domain, the Plan 377 session) sat embedded in the Status line, invisible to `claim_lease_check --item 238` ("no claim line on any file numbered 238"); the lint passes such lines as clean because it only validates CANONICAL lines. Reformatted to canonical — holder/epoch/expiry verbatim (1794670478 → 2026-11-16T15:34:38Z).

## 2026-11-17 — Issue 238 CLOSED + removed (the noise-reduction rule): the wide-posture lib suite wall 990 s → 217 s (T4 pool-size derivation)

**238 — wide-posture lib suite 23 min** (T1/T4/T5 by zed-amo lanes, T2/T3 refuted; leases folded in-file; removed `876fbdd7` + `44ca8bdf`): **T1** — per-test timing at the wide posture (nightly `--report-time`): the wall was ONE test, `span_source_defaults_delegate` at 1140 s (6 fixture evals; ~94% of all test-time in the top-12); H3 (matcher rebuilds) REFUTED (58.6 s total), H2 not binding; nextest REFUTED (no scheduler beats a single-test floor), T2 refuted-prerequisite. **T4 — the pool-size derivation (`src/draft/headroom_probe.rs`):** the lever was INSIDE the eval, not across tests — `suggest_all_domains` retrieves `max(top_k, RERANK_POOL)`, so all 8 depths ≤ RERANK_POOL share one identical retrieval+mark+rerank pool and the depth only truncates; the probe now issues ONE query per pool size (10 queries/span → 3) and derives each shallow depth by `canonical_rank` over the truncated prefix — byte-exact by construction (canonicalization stays AFTER truncation, never over one deep ranked list; the module law survives where it bites: recall@37 is not automatically ≥ recall@33). Cross-test eval sharing REJECTED on guard grounds (the T0.0a delegation + determinism tests compare independent computations; a cache vacates them). `demonstrability_gate` keeps the per-depth loop (its per-domain depth scaling makes the truncation count a scaled quantity). **Measured (amo, AC, load ~6–8 with sibling i1186 quantize cores busy — both arms same box same window):** wall test 1011.6 s → 210.6 s; full wide suite 982–990 s → 217.05 s (4570/0, +1 passed = the new guard, +1 ignored = the one-off — counts consistent); per-eval 169 s → 38.5 s (linear 231/6, 115/3, 77/2). G1: one-off full fixture-set derived-vs-per-depth equality PASS; standing ~2 s guard `span_source_depth_derivation_matches_per_depth_queries` pins the law at every posture; clippy −D ×4 postures. **T5** — the wide posture rides `agent-mail rig run --shared --est` off m3 (AGENTS.md Build Commands). Standing residue: the suite floor is now the parallel `span_source_defaults` (6 evals, 210 s) / `retrieval_sweep_report` (210 s, retrieval_eval) pair — retrieval_eval's sweep is the NEXT fixture-economics lever (same class, unexamined; does NOT move the wall alone, the co-floor is guard-protected). Full record: git history of `.issues/238_wide_posture_lib_suite_23min_parallel.md`.

## 2026-11-16 — Issue 240 CLOSED + removed (the noise-reduction rule): the 8b06a45 sweep's three non-compiling classes repaired + guarded

**240 — wrong heal: contains_key on `LocalKvStore` + closure-move filter + guard-collapse** (filed + closed same day by the plan-378 figure-render lane's repair arc, `02c665665`; lease closed in-file): dapps' 2026-11-11 `8b06a45` mechanical sweep (76 edits) landed THREE non-compiling classes — (1) E0599 `contains_key` on `LocalKvStore` (~30 sites) repaired UPSTREAM riir-neuron-db `ef2e249` (the zero-alloc `contains_key(&[u8]) -> bool` probe; call sites keep clippy's spelling); (2) E0382 closure-move (`.filter(f)` where `f: impl Fn(&T) -> bool` re-moved per iteration, `pay.rs`/`deposit.rs`) repaired dapps `2dde9e9` (`.filter(&f)`); (3) E0004 guard-collapse (the sweep folded a `Dispose::Zero` return into a match guard, uncovering the all-zero fall-through, `migrate_sweep.rs`) repaired dapps `2dde9e9` (pre-image nested-if). Root cause of the false green: the sweep's verify ran DEFAULT features while dapps' whole kat plane is opt-in (`#[cfg(feature = "kat_ledger")]` et al.) — the edited modules compiled OUT (the P20/P43 class one layer out: lib modules gated on non-default features, which no fix-lane audit reaches); standing lesson recorded: a sweep touching feature-gated files owes an `--all-features`-or-documented-posture check. Rulewright guards: `unnecessary_get_then_check` already declines foreign receivers post-235 (fixture-pinned), NEW `redundant_closure` fnval loop-depth/multi-use guard (`02c665665`, 4 fixtures), `collapsible_match` already guarded `fa6f64f8b` (fixture extended) — divergence table updated. Wave residue screened repo-by-repo (the 6 repos the katgpt-rs-33@amo wave touched): repaired (dapps, rethink 11-13) or verified sound (neuron-db, reflexer, viewbridge) — no unmeasured residue. **Owed at the next rig window (amo/bmo offline at close): the full `consumer_residue_sweep.sh unnecessary_get_then_check` general-population walk.** dapps green at the kat-service posture (670/0, the plan-378 role_flows lane unblocked). Full record: git history of `.issues/240_wrong_heal_contains_key_on_localkvstore.md`.

## 2026-11-16 — Issue 233 T3 COMPLETE: the calibrated-dispatch G2 + value cell (Bench 156) — NOT-PROMOTED

**Bench 156** (zed-m3-i233-g2@m3, m3 quiet window, preflight PASS both ends, powermode=2(high) disclosed): the G2 cost + real-scan value cell for `calibrated_dispatch` — instrument `examples/calibrated_dispatch_g2.rs` (one process = one arm; 6 interleaved invocations A,B,A,B,A,B over 1,371 files of riir-refine/src + katgpt-core/src; top_k 8; warmup + 3 timed passes). **Verdict NOT-PROMOTED — the feature stays opt-in, out of the release set**: recall half PASS (census re-run at the current corpus: 46/46, 0 losses; perf FnDecl 49/49 LCB 0.927 + HotLoop 24/24 LCB 0.862 hold); G2 added p50 PASS (pooled +0.055 ms, clean pairs −0.6..+0.4 ms); G2 p95 UNDECIDABLE at the noise floor (a 5 ms bar = 6.6% of the ~76 ms per-file base; round b3 inflated 24% by a cross-run event — disclosed in the record) and mechanism-bounded (the feature's entire added work is a 3-row consult per chunk); **value leg FAIL — armed drops 24 of 251,697 real-pool rules (0.0095%) vs the full fan-out and retains +451 rules vs the incumbent dispatch (refuses 6,343 of 7,077 non-ALL Perf chunks)**. The incumbent hand-registered dispatch itself cuts only 475 slots (0.19%) on the real lane — the landing caveat now measured there. The gate's worth is the REGISTRATION BAR (a widening consults `verdict_of` before its row ships); re-open triggers recorded. Instrument note: the first cell's emitted `drops_shared` field carried the retained count (mislabel fixed in the same landing; the verdict arithmetic read the correct pool/retain sums). Record: `.benchmarks/156_issue233_t3_g2_cost_value_cell.md`; the lease folded in-issue. Expired-lease folds same session: `.issues/224` (zed-amo-b352-lone, holder offline, T5 stays release-gated) + `.issues/233` (zed-amo-i233-t3, re-claimed then folded).

## 2026-11-24 — Issue 255 CLOSED (fixer decline-guards classes 4–5, all tasks + the post-clear corpus half same-day); issue file kept as the record

**255** (zed-896d73d6@amo, lease folded into the issue's `**Lease closed:**` row): T0 reproducer recovered via the new `corpus_diagnose --dump-shapes` raw-row probe (`926d1608`) — the class-4 defect was NEVER a rust_perf deletion rule: `let_unit_value`'s `is_provably_unit` claimed `Expr::Loop` is `()` while `loop { break now; }` carries the break VALUE (the riir-ai shop_seek binding, success=1/fix-EMPTY store row); the guard `loop_breaks_with_value` refuses wholesale (nested value-breaks refuse conservatively; while/for stay unconditional — break-value illegal there) + T1's class-5 guards in `vec_with_capacity` (`file_const_int_types` in-file const census + `cast_as_usize_if_known_non_usize` verify-cast + the `usize_text` separator strip closing the `6_` emit) landed `a666ddfd`; T4 residue measured ZERO (the two never-compiling shapes cannot land by construction; the compilable `6_` greps zero fleet-wide). The Batch-407 sibling landed `f484ef82` mid-session and cleared the shared worktree hours before the scheduled wake — the post-clear T3 half executed SAME-DAY: context notes on the `vec-with-capacity` (entries_01) + `let_unit_value` (clippy corpus) rows, the `issue255_class5_with_capacity_census_gates` corpus gate, count pins annotated 341→342 ×3 + unannotated 52→51 ×2 + the verdict-class alternation's new `class-5 guard record` token (the issue-206 new-class precedent), score-bench at the landed tip (`aded959a`, gen-1 FLAT — heal 0.9643/created 0.0179/edits 70/vocab 97 identical — the no-regression record; the v1 set carries no let_unit_value fixtures, the exercising surface is the gen2 k-ladder, first-append admission-gated, not run), pins_manifest NOT owed (note-only), `--dump-shapes` CLI row in corpus_referee.md (`e8290753`). 3976/3976 lib GREEN; clippy `-D` GREEN. EN-ROUTE: the first score run of the session appended a MISLABELED row (binary = bdbab798 code, run-time cwd sha = f484ef82 — the row's sha reads the CWD's HEAD at run time, the binary's stamp the build-time worktree HEAD; they diverged because the sibling landed mid-build) — truncated pre-commit (JSONL 255→254 + the frontier snapshot's twin row) and re-run at the aligned tip; the lesson: run score-bench from the tree whose sha you intend to stamp, or verify binary stamp == cwd HEAD before reading the row. Also en-route: the boundary-guard sweep caught riir-ai C6 RED — `ega_lora.rs` grew 523→525 in the rulewright sweep `67ccc867b` (chunks_exact→as_chunks, +2 mechanical lines, diff-verified zero training semantics) without its re-pin; repaired UP with the reason in riir-ai `b7cb65ca6` (the honest-up-pin class), contract clean (34 repos, 521 dep edges).

## 2026-11-16 — Batch 365 LANDED: the hydradb SECOND storage tranche (Plan 379 T3 / Research 411)

**Batch 365** (zed-m3-i379-tranche2@m3, claim `58cfa55a6`, m3 quiet): rust_perf 347 → 353 (`entries_81`, +6) — `existential-witness-early-exit-scan` (io, the BENCHABLE GOAT lead: MEASURED ParetoDominant 3/0/0 two-run stable 5.98x/5.70x/3.78x then 6.17x/5.85x/3.76x at [1K,16K,256K] candidates, allocs 0→0; predicate ARITY dispatches the scan shape — an ∃ check (isolation: does one edge survive?) runs the prefixes sequentially and stops at the first witness while a ∀ enumeration (detach: needs every survivor) keeps the full reads, never an arity-blind scan, never an early exit on a predicate that needs the last prefix; write.rs:3157-3166) + `wal-watermark-pinned-before-snapshot` (io, NotBenchable-by-domain — capture the durable WAL id BEFORE pinning the snapshot; a base with last_wal_id=0 forces every tail walk over the whole WAL history which GC may have partially collected; index_store.rs:114-125) + `tail-walk-cost-cap-declines-to-rebuild` (io, NotBenchable-by-domain — a hard input cap on a walk whose cost grows with write ACTIVITY not with output, refusal = the typed Unavailable decline to the full rebuild; the regime TWO-SIDED in-source: the xlog delta path deliberately has no gate, "There is no cost-based decline: the xlog scan is O(delta) by construction"; config.rs:113-121 + index_store.rs:219-226) + `frozen-artifact-plus-delta-tail-overlay` (caching, NotBenchable-by-domain — base epoch + bounded tail overlay + the every-call pointer re-read; an older base serves when the newest is past the read epoch; query.rs:7571-7657) + `pending-claim-registry-take-consumes-drop-clears` (concurrency, NotBenchable-by-model — the CITE-CORRECTION of the staged catalog-memo row: the verified site is the pending write-back sweep registry's take/Drop pair, consume-on-read + Drop clears untaken, no TTL/sweep/GC; the bloom clause NOT verifiable at the cite and dropped, the correction recorded in Research 411; write.rs:74-103) + `one-shared-disk-cache-not-even-split` (caching, #6, NotBenchable-by-domain — the even 48 GiB/64-scope split starves the skewed tenant; ONE pool, ONE eviction order, tenancy prefix-keyed; the QUALITY ordering fixture-pinned). T0 re-verified at the pin `9166374`; T1 dedup re-verified at authoring HEAD (filter-count-to-any owns the iterator-shape fix — the arity dispatch is kin-compose; the rest unowned). Fixtures b365 12/12 standalone pre-entry (FOUR fixture defects caught: an ∃-arity OOB index, two F4 model errors — the serve logic never compiled a newer published generation when an older one was cached — and an Rc/RefCell borrow-shape mismatch, restructured to the shared-registry shape). Gates: clippy -D ×3 postures 0, lib 3916/0 + 3947/0 bench, retrieval floors HELD, pins_manifest (353/15/138) + prose agree incl. the kernel-side witness 347→353 + 5 count pins + 3 annotated pins + health_views. GOAT record: `.benchmarks/155_batch365_goat_cells.md` (highwater 155, dual-allocation clean). The plan's numbered-file scope DISCHARGED (T3 the last open task; the deferred remainders are `- [-]` watch rows). ELv2 transcription-only; `.raw/hydradb` removed at close. Plan 375 (InferenceForge) stays its holder's — lands as the next batch after its lease resumes; 380/381 staged behind.

## 2026-11-16 — Batch 364 LANDED: the hydradb object-store-graph-db distill first tranche (Plan 379 / Research 411)

**Batch 364** (zed-m3-i379-hydradb@m3, claim `a2b0e83c8`, m3 quiet, amo offline): rust_perf 342 → 347 (`entries_80`, +5) — `degree-gated-probe-with-doubling-retry` (io, the BENCHABLE GOAT lead: MEASURED ParetoDominant 3/0/0 two-run stable 1.05–1.09× at [1K,16K,256K], allocs 0→0; the probe admission's degree-64 gate + the doubling watermark retry, query.rs:8628-8646) + `bfs-depth-epoch-marker-dedup` (complexity, FAILED the pre-registered bar — TIE at every size, the per-level fill is ~1% of a saturated walk — DEMOTED to NotBenchable-by-measurement same-commit per the ungoat law; the memset-BYTES axis stays fixture-censused, the wall-clock claim WITHDRAWN) + `spawn-blocking-queue-wait-split-from-compute` + `latency-histogram-split-on-structural-populations` (the measurement-honesty pair; the latter carries the histogram family's folded faces) + `derived-index-write-touches-only-changed-keys` (io, NotBenchable-by-model). T0 re-verified every quote at the pin `9166374` (5 path/line corrections in Research 411 — the 'graph-slate/*' cites resolve to src/shard/write.rs + crates/graph-slate/*, content byte-exact); candidate 14 adjudicated as the `consume_budget` rider on `adaptive-yield-consecutive-ready`; #6 adjudicated distinct both directions and deferred; `count-before-fault-injection` an honest T0 DROP (fault_store.rs does not exist at the pin); the align-64 SECOND INSTANCE rode `align-64-false-sharing` count-neutral. Fixtures b364 16/16 standalone pre-entry (FOUR model defects caught pre-landing). Gates: clippy -D ×3 postures 0, lib 3915/0 + 3946/0 bench, retrieval floors HELD 29/0 no re-pin, pins_manifest --write (347/137/210) + prose agree incl. the kernel-side witness 342→347. GOAT record: `.benchmarks/154_batch364_goat_cells.md`. Deferred: the SECOND storage tranche (candidates 9/10/11/3/5 + #6) — the 4-6-rule size discipline. ELv2 transcription-only throughout. The batch NUMBER derives from landing order (Plan 379 staged as 'nominal 365'; Plan 375's InferenceForge slot honored, lands next).

## 2026-11-15 — Issue 234 CLOSED-NEGATIVE (T3 arm S live cell, Bench 153); removed under the noise-reduction rule

**234 — SteerDistill escalation steering loop** (Bench 153, zed-53534b91@m3, lease folded with the verdict): **NO-GO per the pre-registered decline law, both legs** — EM 0/32 on all three arms, 0 parses on unguided+steered (128 calls, all ServedParsing), steered cost-dominated (16,502.7 s gen vs 14.2 s oracle; 4 gens/case for the modelless arm's output), no arm-H ledger for the takeover join. The mechanism confound is pinned IN the record: the daemon's 1024-position cache truncated every long-prompt generation (64/128 calls) — the cell separates neither "truncated" from "cannot do the task", so a widened-cache daemon run is a NEW pre-registered cell, never a re-tune. steer_retry stays opt-in, no manifest knob. Setup trail (the three rig lessons — cmd.exe runner, runner-temp worktrees break sibling path deps → self-managed mirror worktree, rustc AV at 24-way parallel cold build → CARGO_BUILD_JOBS=8) lives in the issue's git history. Evidence: `.benchmarks/153_issue234_t3_arm_s_live_cell_negative.md` + `.benchmarks/234_arm_s_4090_ledger.jsonl`.

## 2026-11-18 — Issue 245 CLOSED NEGATIVE-sparse (PoC-0 kill, Bench 161); removed under the noise-reduction rule

**245 — Rule co-fire community audit PoC (Research 420)** (shikuwa-4090-i245-poc0, lease folded with the verdict): the PoC-0 census fired its own pre-registered kill — under the pinned ok-only + per-crate pair-union convention the population reads **78 crates ≥ 40 PASS but 57 weight-≥3 edges < 60 FAIL**; the PoC chain stopped at its census gate, PoC-1–4 never run. The census fully attributed the filing's two disagreeing parses (1579 = per-wave edge instances with multiplicity; 1318/124 = all-rows distinct pairs; the per-wave viability reading was the 122-repeated-row double-counting artifact) — the instrument reproduces both prior parses exactly. Sensitivity disclosed, not bar-shopped: all-rows reads 68 ≥ 60, but the ok-only pin predates the census (compile_error = truncated scans). Re-open = a wave-1 per-crate re-run (new data), never a re-parse. Record: Research 420 §7 + `.benchmarks/161_i245_poc0_cofire_census.md` + `scripts/i245_poc0_cofire_census.py` + `data/094_cofire_census/`.

## 2026-11-19 — Issue 248 CLOSED DONE-NEGATIVE (novelty-gated `ema_step` rate, katgpt-rs Plan 639 T3.4); removed under the noise-reduction rule

**248 — `evolve_novelty`** (p639-t34@amo, lease folded with the verdict; pre-registration `b2e88a09`, code + full tables `7daea191`): opt-in `ema_step_gated` / `LatentSkillEvolution::arm_novelty` over katgpt-core's `NoveltyChannel` (katgpt-rs `f907edece`) — observation = outcome-signed agreement `(±1)·cos(dir, fix_dir)`, explicit `rate = 1 − step(cfg, x, 1 − base_rate)`, k = 1. **G1 PASS** (unarmed bit-identical, armed reproducible + non-vacuous; learn rows untouched) · **G4 PASS** (0 allocs / 1 000 armed calls) · **G2 FAIL 0/32** (no cell inside the 0.7×/1.1× matched-point margins of one fixed point; the gate slides along the curve to the fast end — best cell 0.153 below the line, i.e. ≈ 13 % less noise at matched lag, between points) · **G3 FAIL** (bmo ×3, preflight PASS launch+end: Δ 28.854 / 28.923 / 28.888 ns, median 28.888 > 10.0; incumbent ~8.2 ns, ratio ≈ 4.5×). Durable-format decision kept: `LearnRowDoc` unchanged, the durable path is NOT armed (session-local channel state re-seeds per heal-run; persisting it needs a katgpt-rs `NoveltyChannel` accessor — moot after the FAIL). Feature stays OPT-IN as the re-runnable instrument (`tests/evolve_novelty_gates.rs`).

## 2026-11-19 — Issue 249 CLOSED (ci_feature_guard Layer 5c green at HEAD); removed under the noise-reduction rule

**249 — Layer 5c red** (filed at `73379e6d`, 28 failing tests in 14 binaries). **A1** (katgpt-rs-96@amo): Layer 5c runs every feature minus `net-mainnet`/`net-devnet`, derived from `cargo metadata`. **B1–B6** (katgpt-rs-ec@amo, `64cbf670`, lease `1795100000` folded here). B1: one reasoned allowlist row covering `/corpus/fixtures/`. B2: the corpus needle walk counts `entries*.rs` only (+16 was goat plumbing). B3: the doc-lint-clean `question_mark`/`needless_match` spans. B4: `KAPPA` 8.5→12 (D_worst −1.61). B5: the generator-derived ops-verb exemption. B6: `sec_boundary_gate` had been a **vacuous green** (14 non-standalone fixtures broke the whole probe); it now drops those by name, pins them by membership and measures 63/77. Also in B6: the tier replay fixture strengthened under `elo_k_eff`, HOME split from the account dir, the one-line secrets disclosure re-pin, the posture-honest `l4_savings`, the t32 set re-measured at v6, and the redact floor pin moved via riir-kat `0d37b61`. Verified: `cargo test --features <all minus net pins> --tests --no-fail-fast`, rc=0 over 132 binaries; clippy clean. Sibling residue fixed too: riir-kat's two `kat_refill` reds were NOT the net-pin conflict (they persist with both pins excluded) but tests left on pre-`52d7571` prose — re-pinned in riir-kat `a8bb741`.

## Lessons

A fresh worktree + empty target dir is the only clippy reading that means "0" — a stale-cache close-out claimed 0 and 34 findings were live.

## 2026-10-24 — AGENTS.md compaction: per-batch corpus histories moved verbatim

The batch-by-batch narratives below (rust_perf + kernel_opt Role bullets, their Feature-Flag
Commits: `fa63d97`, `88d0e57`, `81ae003`, `4d17995`.
## 2026-11-20 — Batch 375 LANDED (plan 391): the laya round-2 — rust_perf 373→378 + sec 79→80, all suggestion-only

The staged unread-sweep pool from Batch 374's T0 (Research 425 round 2, NandhaKishorM/laya @ `416dd9ed` — re-verified STILL the remote tip, no re-pin; T0 two fresh reader subagents re-derived every staged quote at the pin, the prior session's transcripts dead — the snapshot's re-derivation note honored; corrections: candidate-1's binning code is calibrate.py:548-551, candidate-2's mechanism spans round4 + decimal_quotient_to_f64 with its true birth at fix commit 28adc552, candidate-3's range extends to serve.py:1071). Batch commit `d8b57ef98` (pushed via the detached-worktree path after the sibling 28aa5a9a9 docs landing raced develop mid-batch): R1 `gate-cut-fitted-on-serving-representation` (entries_88, measurement-honesty, the staged A−) + R2 `reference-round-replicated-in-integer-arithmetic` (arithmetic, the reference-runtime-parity family seed; the staged benchability question resolved NOT-BENCHABLE-BY-MODEL — the deciding metric is bit-identity with CPython, the honest wall expectation TIE-to-slower; landed correctness-first with the GENERATED 151-row CPython oracle in the fixture (gen_oracle.py seed 375) + the reporting-round face folded in-notes, the pinned-width-consumer complement of the Issue-940 law) + R3 `deepcopy-snapshot-before-untrusted-mutation` (allocation; adjudicated vs clone-before-mutating-loop-borrow-appeasement — opposite polarity, same genus) + R4 `artifact-load-replaces-whole-state` (caching) + R5 `lower-bound-precheck-understates-never-fabricates` (measurement-honesty; COMPOSES with B374 R8 request-amplification-guard) + S1 `per-item-bound-not-batch-max` (sec InputValidation; the ONNX collate twin verified to carry NO target column — the honest negative second-instance read in-rule). All suggestion-only `bench_spec: None`, benchable 142 unchanged; the GOAT cell NOT owed (zero benchable landings, asserted); score-bench + freeze NOT owed (zero clippy_lints surface, asserted). Fixtures b375 F1–F5 (8 tests) + F7 (1 test) standalone-compiled AND executed pre-entry (the gate caught four fixture defects: the same-bin cohort, the aliasing read modeled as a pre-hook size, the merge-face flag on the wrong arm, the F5 true-length arithmetic). Gates: 4432/3936/4432/1080 across postures, clippy -D clean, fmt PASS, pins_manifest --write in-landing + AGREE, count web one-landing (health_views 1718→1724, the kernel-side witness 373→378, the annotated pins 321→326, the new batch375 presence test), numbering + dual-allocation clean. Drops/stagings: stride-pair-leniency DROPPED; A1 calibration-apply-covers-its-fit + A2 bool-impostor + per-char-regex-classification STAGED to the queue. Lease folded with plan 391: zed-m3-b375@m3, 1795176927, closed in-session. EN-ROUTE DISCLOSURE: this lane's `git reset --hard` at the post-push sync discarded the zed-m3-i190close lane's UNCOMMITTED HISTORY.md reorder from the working tree (their half-finished repositioning of the 188/190/374 rows — captured as +4/-7 in this session's diff reads; the entries' full text is intact in the committed file, only the uncommitted repositioning is gone — that lane can re-apply its reorder against the current file, which now also carries this 375 row at the end).

## 2026-11-30 - housekeeping: rust_perf corpus tests split into range chunks

`src/domains/rust_perf/corpus/tests.rs` (14.4k lines, 231 test fns) split into a tool-owned thin root + `corpus/tests/tests_NN.rs` range chunks (40 fns each, max 2707 lines post-rustfmt; the 3200 abs-max is the script hard cap --size 100 would have produced ~6k-line chunks) via `scripts/split_corpus_tests.py --write`. The script reuses the quote-aware scanner from split_rust_perf_corpus.py (the col-0 raw-string bench fixtures inside test bodies are the trap it exists for), is re-runnable/append-safe (new tests append to the LAST chunk; root strays rescued on re-run; earlier chunks byte-stable under appends), and asserts on every run: item tiling, count+name parity, verbatim bodies, post-rustfmt line caps, and that every include_str! path resolves from its chunk dir. Three seams needed compensation, each owned by the script not a hand edit: (1) non-glob root imports re-exported `pub(super) use` (E0364: the division bench_spec is pub(super); plain `pub use` fails the bench posture), (2) chunk files glob `use super::*;` + `use crate::domains::rust_perf::corpus::*;`, (3) include_str! paths re-anchored +1 `../`, existence-anchored not shape-based (a shape rule cannot tell a generator-added ../ from a legitimate one). --self-test covers classification, the raw-string trap, pool transform, embed round trip, determinism. One doc-path fix rode along (proposers/mod.rs: the not_benchable_fixable_pin reference names its chunk). Gates: name parity 231/231 vs HEAD (script-asserted + independent git-show parse), filtered corpus lane 210/0 default + 213/0/17i bench, clippy -D clean both postures, pins_manifest AGREE, fmt. Not owed: score-bench/freeze (zero corpus delta, tests moved only), release-set rebuild (cfg(test)-only change). kernel_opt/corpus/tests.rs (27.6k lines, the same shape) is the candidate for the same lane later.

## 2026-12-01 — Issue 264 CLOSED (the parallel guard port): v1 groups KEPT by the balance read; 5c cost → issue 267

The port landed 2026-11-29 (`scripts/guard_parallel.sh` + guard `--layers` + the AGENTS.md routing row). The balance row took four amo attempts: 1 = `rig run --worktree` broke sibling path deps; 2 = poisoned + the dirname false-red (issue 265 → riir-deployer `560ae4f`); 3 = reds 5t (`3ba520d0`), 6 (plan 429's fake prod token names → `ff17ca65`), 5a (clippy, `b30a45d4`), 5c (the unregistered entries_gpu_175 scaffold → `4faa2387`); 4 (`294ed56e`) = two new develop reds fixed `557dec7e` (layer 9 unused_mut on heal.rs's oq_* counters; 5c micro_literal on b424_sec_fixtures.rs) and the first usable ⏱ table: lane1 5c+5d ≥ 2985 s vs lane2 346 · lane3 329 · lane4 104 · lane5 64 s. Verdict: 5c alone is the critical path — no layer move shortens the wall, so `DEFAULT_GROUPS` stays; the lever is 5c's own cost (issue 267, with the per-test timings and the debug-overhead sample).

## 2026-12-01 — Issue 267 CLOSED: layer 5c's cost cut, guard_parallel wall ≥ 2985 s → 389 s, lanes balanced

5c (one `cargo test --features <all minus net pins> --tests`) was the whole wall. Three cuts, each measured: (1) `8ece648b` — the headroom T1 tests read ONE concurrently-computed probe set per test binary (14 full probes for 5 distinct inputs → 5, `decompose_from` extracted; module 1264 s worst test → 244 s) and `differential_anchor_ab`'s λ sweep is `#[ignore]`d as a measurement (1393 s → 49 s); (2) `90feb94e` — the unmasked develop red: `sec_boundary_gate`'s EXPECTED_DROPPED lacked ten rules the 2026-11-23..28 corpus batches landed; (3) this commit — 5c runs at opt-level 1 via cargo's env profile override, THIS layer only (`LAYER_5C_OPT_LEVEL`, default 1; debug-assertions + overflow-checks untouched): lib 291 s → 24 s, t049_t023_stop_verdict 314 s → 23 s, modelability_sweep 134 s → 10 s, cold compile 125 s vs ~80 s — the cost had been debug-build overhead in the retrieval probes (`sample`: ub_checks, unfused iterator chains, retriever cosine), not the work. Verify run amo `630977e9`: ALL LAYERS GREEN, wall 389 s (5c 389 · lane2 330 · lane3 317 · lane4 89 · lane5 100 s). Serial-guard note: 5c's opt-1 artifacts coexist with the dev ones in a shared target dir (one extra ~125 s compile there).

## 2026-12-02 — Issue 261 CLOSED: the deref→unsize divergence adjudication + both consumer repairs verified landed; the standing watch lives in-source

All actionable halves landed by 2026-11-28; this fold removes the record file (git history keeps the full text). The load-bearing residue stays in-source: `explicit_auto_deref.rs`'s divergence table carries the trait-object-callee SILENT class (i261, lines 46-57), the posture-hole disclosure, and both measured-shape fixtures (`smart_pointer_field_projection_at_trait_object_param_refuses_i261` + `trait_object_param_value_break_loop_let_refuses_i261`); P20's module-decl audit is the next-posture disclosure layer (its own tests pin the one-hop-`#[cfg]` reach). Landed halves: consumer repairs riir-chain `45cce96a`; the refusing guards `6401ef1a` (i258 owned-binding) + `926d1608` (255's value-break) — both POSTDATE the 11-24 batch, which is why the casualties shipped; the riir-train damage repaired `b87b4f17` (4 aad54860 sites + the pre-existing rot rows attributed honestly). Standing watch (unchanged): a cfg-gated edit verified at a compile-to-nothing posture needs the consumer repo's own `--all-features` layer — no refine-side change owed; the silent class re-opens only on a SECOND measured instance whose operand is an owned let. Routing note: routed to this lane 2026-12-02 by zed-def312e7@amo (filing-is-not-routing mail), folded same session after re-verification. Session: zed-batch430@amo, epoch 1796142200.

## 2026-12-10 — Issue 273 CLOSED: the generations freeze-table re-freeze (the solo-lane atom + two months of unre-freezed growth) — both loudness gates green

The 2026-12-05 solo lane added `needless_option_as_deref` to the clippy corpus without the generations re-freeze half — two unlabeled specs kept `freeze_status_holes_are_loud{,_v3}` red at develop (all-features lib) for five days. Issue 273 claimed + fixed same session (this lane, found while gating plan 453 Phase 3). The regeneration also caught the BIGGER finding: two months of corpus growth since the P51a/346-era tables re-frozen in one pass — the bad-atom set moved 2→10 (the batch-155 broad-rule mechanism at scale: vocabulary growth makes pre-existing fixtures fire two vocabulary lints — approx_constant + unreadable_literal, deref_addrof/legacy_numeric_constants via let_and_return, the standing needless_match/uninlined_format_args double-fires, new_without_default/redundant_pattern_matching/unnecessary_sort_by/excessive_precision), 13 pinned labels re-classified to exclusions. Tables pasted verbatim from the freeze e2es under the pinned toolchain's oracle: **126 v2 labels / 46 v2 exclusions, 127 v3 labels / 47 v3 exclusions**; the new atom fires exactly its own lint (labeled, not excluded). Verified: both freeze e2es re-run GREEN (zero drift vs the pasted tables), both loudness gates GREEN, 135 score_bench lib green, 4125 default lib green, clippy clean (fix commit `d67ee8e29`). **Gate blind spot disclosed (not fixed):** the freeze e2e's drift check runs AFTER the union-identity continue — a pinned label whose spec now union-fails silently re-classifies as a fresh exclusion instead of panicking as drift; the record row in `generations.rs` names the remedy shape (hoist the drift check above the continue) for a future lane. The all-features lib suite's one remaining failure (`batch470_simd_div255_goat_cells`) is PRE-EXISTING at HEAD (verified stash-clean) — the batch-470 lane's load-sensitive timing cell, untouched. Issue file removed (resolved-issue law); this row + the `generations.rs` record are the receipt. Session: zed-453-compose@m3, epoch 1797051840.

## 2026-12-11 — Issue 274 CLOSED: the subagent rebuild arm ran end to end, adjudicated INCONCLUSIVE — report-only stands, the 242 descriptions freeze holds

T1 (the prompt manifest, `ae28d6b26`) was landed 2026-12-10 by zed-39e31568@m3. T2 executed 2026-12-11 by zed-847d9f5a@m3 (claim epoch 1796946759) with its overflow-succession continuation: 60/60 fresh zero-tool-instructed `spawn_agent` cells over the committed manifest pairing, RAW replies persisted verbatim to `/tmp/i274-redraft/{description,control}/<idx:02>.reply`, per-cell session ids + wall times + blake3 reply digests in the run ledger (60/60 after the succession rows were restored with truncated ids — disclosed). T3 executed on m3 (`rule_rebuild_audit,latent_retrieval` release build 2m28s; the files-writer read): scoreable 30/30, desc 0/30 MATCH, ctrl 10/30 MATCH, Δ −33.3, UNDECIDED-shape 20/12, UNDECIDED-signature 5/3, fence-refusals 1/0. T4 adjudication per the pre-registered bars: **INCONCLUSIVE** (UNDECIDED >20% both arms — desc 86.7% / ctrl 50.0% — the gate that types the run per the issue's own precedence text), with the pooled KILL line (Δ −33.3 < 10; discordant 0/10, sign-test p=0.0010 the wrong way) recorded beneath it and the diagnosis: the alpha/strict seam measures structural convergence to the authored fixture's shape — a description-only writer cannot produce that by design (d01 wrote three helpers vs one `fn f`; d11 an enum `Health` vs a counters struct; d13 a hash-lattice vs the clamp-multiply loop), and the behavioral witness was vacuous for 29/30 rules. No corpus mutation; the 242 descriptions freeze law holds; the amo pre-queue (job bb49f278) was refused at worktree setup and superseded by the m3 run. Records: `.benchmarks/183` (the succession's T2 record) + `.benchmarks/184` (run provenance, `_reply_digests.json`, `_t3_report.txt`, §T4 adjudication). Commits: `16a89e61` (claim) · `5112d55c` (T2 checkpoint) · `f6b557b2` (bench 184) · `f08995ff` (succession attribution) · `45ee6e25` (T3+T4 close). Re-open bar: a NEW pre-registration naming the metric change (compile+behavioral-only or shape-free scoring), never a retune.

## 2026-12-10 — Plan 453 Phase 3 LANDED: assembled fixture evidence + compose-mass + mining feed — G4 FAILED (30/40, falsifier fired, prediction legs demoted to observational); release-posture compile break found + closed

Phase 3 of the compose screen (plan 453; guide 488). Landed `compose_screen::evidence` + the `compose-evidence` verb (opt-in under the same feature; same demote switch): T3.1 the composition arm per fixture pair (the cheap legs measured first — standing `syn` parse gate, face marker window, joint-posture FM leg, region ride — then ONE compile of the owner's assembled fixed material, ~70 ms median, 2.7 s over 40 arms, from-scratch delta ≈ 2.5×; the face is a prose record riding the owner's material, named per pair), T3.2 the per-pair evidence record (`.refine/compose_evidence.json`, schema compose_evidence_v1; coverage typed Covered/Uncovered{why} — 4 uncovered named: 1 parse-fail kernel snippet with a module-level `let`, 3 inner-attribute heads), T3.3 the compose-mass line (`compose-mass: evidence-backed 44 pairs (40 assembly-covered, 4 gate-only) over 40 rules — ratio 1.10`; the score-bench tail re-prints it from the record and carries it + the G4 verdict on the HistoryRecord as the additive `ComposeMassRow` — the SVG/saturation readers and the Warm-tier mirror ignore/drop it), T3.4 the mining feed (rule-rule UNDECIDABLE candidates with ≥ 2 shared territory tokens via the inverted-token prefilter over the 1937-signature registry, Issue-940 tie order, capped 12 — 12 content-addressed rows queued under `.refine/misses/compose-screen/`, the `--misses` section live, idempotent per content digest; report-only, no actuation). **G4 (the pre-registered zero-disagreement bar) FAILED: 30/40 — 10 named disagreements** (every one the same mechanism: the parse-gate proxy over-promises for fragment-class snippet material — external-crate refs `rayon`/`rustc_hash`/`memchr`, unresolved symbols, missing type-parameter/lifetime contexts; full table in bench 180) → per the ungoat discipline the prediction legs DEMOTE to observational in the same landing (they report, never predict; the arm verdicts stay the measured truth — the evidence remains an adjudication AID; the compile-gate `fix_verify` lane stays ground truth at apply time); re-open needs a NEW pre-registered bar over compile-eligible material selection, never a re-pin. **Release-posture compile break found + CLOSED in the same landing:** Phase 2's ungated `--compose-report` dispatch broke the bin build at any `latent_retrieval`-on-`compose_screen`-off posture (the bin's required-features admit it; the default gates never saw it — the bin target is silently skipped there, the P43 class; measured 2 E0433 at the release feature set at HEAD); both dispatches now cfg-gated, the release set compiles clean, the bin-without-feature posture refuses exit 2 by name. Tests: 37 lib + 18 gates green at the gate posture; 4125 default lib green; clippy clean for every touched file at gate/default/all-features. Pre-existing residues disclosed not fixed (they pre-date this lane): the batch-480 clippy warning (`kernel_opt/corpus/tests.rs` 133/100, fires at default) + the generations freeze-table failures (`freeze_status_holes_are_loud{,_v3}`, all-features lib only — the solo lane's corpus addition without the freeze-table update). Grade line of record: katgpt-rs 705 carries the sibling grade-line commit citing this landing (the Issue-798 law). Session: zed-453-compose@m3, epoch 1797051840.

## 2026-12-10 — Plan 453 Phase 2 LANDED: the compose screen (typed signatures + joint feasibility + the fixture gates) — G1 PASS, G2 PASS 3.61 ≤ 7.34, G3 projection NOT MET (lane stays report-only)

Phase 2 of the compose screen (the FormalGen distill; method katgpt-rs 705, guide 488, plan 453). Landed `compose_screen` (opt-in, report-only): `signature.rs` (typed interface per rule from EXISTING metadata; fixed 38-row alias + stop tables; the additive `SpanShapeSet::bits()` accessor), `screen.rs` (five-way verdict; shape machine-derived, posture/region from the six declared rows with basis, Undecidable-omitted for unrecorded pairs — 1226 of the fixture space named in the report), `feasibility.rs` (exact integer Fourier-Motzkin; implicit 0/1 box rows make the projection indicator-domain-exact — `x ≥ 2` refuses; typed four-way verdict; MAX_VARS 64/MAX_ROWS 256 budget refusals; witness recovery; projection-only class for the ranking path), `constraints.rs` (the declared pair table — in-source, never fixture-read), `report.rs` + `--compose-report` (flag + bare verb; exit-2 feature refusal; demote `RIIR_REFINE_COMPOSE_SCREEN=0`; gates DEFER loud at minimal postures; window misses NAMED). Gates at the fixture space (bench 179, m3, release, AC/powermode 2/load 3.95): **G1 PASS** (44/44 positives + 9/9 negatives, 3/3/3 per class), **G2 PASS — mean recovery rank 3.61 ≤ 7.34** (p50 2 support 23/44, max 29; baseline same-read 14.45 vs the pinned 22.0 derivation — the absolute bar governed), **G3 projection NOT MET** (registry-only 55.6 ms median vs the ≤1.0 bar — the registry build dominates; the FM leg is µs-class) → the lane stays report-only (no actuation attempted, nothing shipped changes); Phase-3 run-path wiring BLOCKED until a cost pass (lazy signatures / matcher amortization / census-off-run-path). **Fixture v1.1 correction (same landing):** the T1.1 v1 extractor's file-order owner heuristic mis-attributed the `let notes = "…";` local-variable pattern (4 rows named the preceding literal); the surface-based v2 extractor re-derived all 44 rows — 4 owners corrected (441→reactive-memory-gate-needs-hard-backstop, 478→body-limit-before-decompression, 452→group-flush-barrier-latch, 452→checkpoint-coalesce-rewrite-units), count/subjects/compose_true unchanged, the G2 bar NOT re-pinned (T1.3 stands; the eval set became surface-true; dev-run 5.00-with-4-misses under v1 → 3.61-clean under v1.1, both under bar). Tests: 23 lib + 11 gates green at the gate posture (`compose_screen,rust_perf,kernel_opt,span_shape_dispatch`); clippy `-D` clean for the new code (one PRE-EXISTING red at develop HEAD stands in `kernel_opt/corpus/tests.rs` `batch480_rules_landed_and_parse` 133/100 lines — the batch-480 lane's residue, fires at the DEFAULT posture too, not this landing's). Grade line of record: katgpt-rs `.research/705` carries the sibling grade-line commit citing this landing (the Issue-798 law). Session: zed-453-compose@m3, epoch 1797051840.

## 2026-12-10 — Issue 272 CLOSED: Windows `open_browser` via rundll32 — OAuth URLs no longer truncate at the first `&`

The defect: `open_browser`'s Windows arm ran `cmd /C start "" <url>` — cmd splits `&`, so every OAuth authorize URL truncated at its first ampersand (both callers: the Google login `heal.rs:2073` and `render_normal_filing_outcome`'s draft URL; the device/passkey flows only print). Fix `f3b70fa0e4c7`: the Windows arm goes through `rundll32 url.dll,FileProtocolHandler` (no shell metacharacter interpretation at all); argv construction extracted into one pure per-platform `open_browser_argv`, pinned by `open_browser_argv_pins` (URL always ONE argv element; Windows arm asserts rundll32 + `url.dll,FileProtocolHandler` + no `/C`/`start`; each arm executes on its own platform — count 1 everywhere, never a green zero; the module is `kat_transport`-gated so the default posture compiles the test to nothing). Verify at `37a80843e3f2`: clippy `--all-targets --features kat_transport -D warnings` + pin test GREEN on amo (cell ece3be9e) and the Windows-arm pin GREEN on the 4090 (cell 6f197348, real Windows build through the full junction mirror). EN-ROUTE heal: the batch-480 develop-tip red the 453 rows disclosed (`kernel_opt/corpus/tests.rs` `batch480_rules_landed_and_parse` 133/100) got the `#[allow(clippy::too_many_lines)]` its 7+ sibling batch tests carry — `--all-targets` clippy is clean at develop's tip again. Lesson of record: plain `cargo clippy` never compiles `#[cfg(test)]` corpus fixtures — a batch landing's local clippy gate must run `--all-targets` (or `--tests`); this red shipped through a lib-only local run and was caught only by the workspace all-targets sweep (the same blind spot is why the batch-landing discipline pins the gate form, never "clippy passed locally"). The address-bar eyeball (`login --provider google` shows full `client_id`/`redirect_uri`/`code_challenge`) stays owner-adjacent — the machine half (the argv shape) is pinned on-platform. 4090 lane note: a FOREIGN katgpt-rs virtual-workspace skeleton sat at `C:\Users\katop\AppData\Local\Temp\Cargo.toml` (Temp root; hijacked cargo's resolution from any Temp cwd with 345 missing-target parse errors) — MOVED ASIDE to `Cargo.toml.stale-i272` (+ `Cargo.lock.stale-i272`), not deleted; the leaving lane can reclaim or delete. Global-binary rebuild not owed (the macOS arm is behavior-identical; the next release build carries the Windows fix). Lease folded: zed-3087aff6@m3, 1796846603, was expires 2026-12-11T20:03Z. Session: zed-3087aff6@m3.

## 2026-12-11 — Issue 275 CLOSED: the isolated AMX-generation GEMM cell — bar PASSED 4/4 both postures, entries_148's both-generations bar fully discharged

The last open leg of Plan 465 T1 (the pixel-port measured-GOAT distill): the SME leg had passed on bmo (`01a262f5` + the worst-guard re-run `bb57c68d`), leaving the AMX (M1–M3) leg owner-box-gated on m3. Verdict session `5ace8e48` (round 1 REVISE → round 2 AGREE, conditions discharged by the launcher landings `442b96795`/`46d5775cd`) authorized the cell as a ONE-off measurement ONLY through a real detector: `scripts/i275_amx_cell_launcher.sh` (condition 1 the launch gate: macOS arm64, AC, load ceiling 6.0, owner-heavy-process, live lease presence; condition 2 the `perl alarm` 2400 s/posture deadline; condition 3 the 30 s owner-return watcher — AC/load-spike/owner-process trips kill the cell POISONED exit 3, never a verdict; condition 4 bounded std-only harness; conditions 5/6 the lane's — claim before run, record + teardown after). Claim `ee54cc376` (zed-c55ef8d7@m3, 1797027840, exp 2026-12-14T22:40Z) filed+pushed first; executed 2026-12-12 06:00Z after the batch-492 sibling's landing (`81f8bd4df`) cleared the box. **RESULT — BAR PASSED, 4/4 pixel shapes on BOTH knob postures:** VECLIB=1 nt 2.757×/2.125×/2.177× + nn 9.222×; default threads 2.267×/2.283×/2.154× + nn 8.773×; probes 256³ 4.94–4.95×, 1024³ 8.66× pinned vs 12.23× default (the knob load-bearing at scale: cblas 2.236 → 1.577 ms), GEMV n=1 8.2–9.3× cblas (the anti-regime throughput premise dead here too), SHARD2 0.066/0.073 ms; G1 1.0e-7..2.02e-7 both arms, worst-element guard 0.072–0.103 both postures. PROVENANCE `cpu=Apple M3 Max loadavg={2.70 4.50 4.81}`/`{2.64 4.46 4.80}`, AC Power 100%, launcher gate `ac=ok load=2.70 ceiling=6.0`, default knobs only per the recording rule. Cross-generation corroboration of the rule's thesis: the same Accelerate entry point serves AMX (M3 Max) and SME (M5 Ultra) at the same ratio class. Records landed in `.plans/465` T1 (both-generations discharge, T1-fold NOT fired) + `entries_148` context_notes (the NOT-MET-PENDING-on-AMX bar flipped to both-generations-discharged). EN-ROUTE launcher hardening (this commit): the owner-proc detector's bare path-substring match refused every launch on the PERMANENT fleet daemons (`fleet-web`/`agent-mail` live under `~/.cargo/bin/`, 0.0% CPU) — the "heavy" qualifier the header already names is now enforced (a match counts only at ≥ 0.5% CPU); the self-test's forced owner arm stays demonstrable, the idle-daemon false-positive class is named in-source. Self-test 6/6 green on the amended launcher (5 in-place + the binary-missing arm proven exit 2 unpiped after the release build existed — the piped-`$?`-reads-tail lesson re-proven en route). Out-dir `~/riir-bench/i275_amx` torn down per condition 6 (logs quoted above survive in this record). The 2.07× Bench-1313 m3 datapoint stays the end-to-end corroboration beside the now-isolated AMX numbers. Lease folded with the removal (git history carries the file). Session: zed-c55ef8d7@m3, epoch 1797030091.

## 2026-12-12 — Issue 279 CLOSED: the B499 Metal-cell tracked unblock measured — R2 MIXED, R3 tie + small-k wins, R1 hardware-absent; grades unchanged (NotBenchable-by-platform stands)

The verdict (session `8865c67d`, round 1, AGREE) required the two NotBenchable-by-platform grades in `entries_gpu_192` (`wide-load-weight-only-projection`, `topk-merge-bitonic-replaces-quadratic-ranking`) to carry a tracked unblock — the die (amo/bmo M5-class Metal) could in principle run the deciding metric even though the corpus validator prices only CPU ns/iter. The pre-registered ladder bound at the results; either outcome was a valid close. Close commit `76a433ab` (zed-873ae37f@amo, lease epoch 1797066125; artifacts `/tmp/i279-metal/` torn down at close, every quoted number reproduced in the closed record git carries).

- **R2 `wide-load-weight-only-projection`** — tensorfold's own `tf-qwen4-projection-bench` on amo M5 Ultra (zig 0.17.0 pin, main @ `04a581c9`, rule pins ancestor-verified): **MIXED** — wide-load wins 1.2–2.6× at small-n decode shapes, loses 20–84% at large-n (worst 4.06× slower at n=248320 rows=4); `outputs_equal=true` everywhere; the upstream default flip (`ab441877`) measured shape-blind (second regime axis = n). PROVENANCE load=2.04 PASSED quiet window + three stability sweeps at load 5.5.
- **R3 `topk-merge-bitonic-replaces-quadratic-ranking`** — landed harness `examples/i279_topk_merge_metal.rs` (feature `metal_cell_i279`: opt-in `wgpu 30` dep, zero new lock packages, P43 required-features row; BOUNDARY.md precedent — third-party crates are not boundary-gated; dev-facing instrument only): both merge arms in WGSL, wgpu pass-timestamp deltas (period 1.000 ns/tick on Apple Silicon), interleaved A/B with alternating pass order, per-instance CPU twins bit-identical at every config incl. tie-heavy. **TIE at the rule's fixture posture** (TG=128 k=64 batch 8: ratio 1.00–1.01); bitonic wins small-k (1.2× @ k=32, 1.3–1.5× @ k=16); TG sizing a wash. The upstream 3× number attributed to uzu's hybrid exchange + pipeline context this isolated cell does not replicate. Corpus-construction lesson pinned by the harness: the law's key-distinctness holds WITHIN one merge instance, not across a flattened batch (the first draft's flattened twins broke winners-ahead + sorted-rank identity — the exactness gate caught it).
- **R1 `cooperative-topk-cluster-occupancy-admission`** — hardware-absent, no cell possible in this fleet: the deciding metric needs SM90+ thread-block clusters; the fleet CUDA die is Ada sm_89 (4090) and Metal has no cluster launch. Re-opens only if a Hopper-class rig joins the fleet.

Grades unchanged (NotBenchable-by-platform stands); both rule notes gain their cells via the issue file (git history carries the closed record at `76a433ab`). Issue file removed per the noise-reduction rule — this row is the record. Teardown session: zed-777a1a3f@amo, epoch 1797083506.

## 2026-12-13 — i282 CLOSED: the 13 G1-failing fixture arm strings repaired (F-route); the G1 gate back to full green (342/0)

The kernel_opt G1 gate had been red since the B481-era store emits on 13 rules (entries_gpu_183/184/185/186/188/189). Corrected class (the issue's toolchain-drift hypothesis REFUTED): the entries-file arm strings were born uncompilable — the landing gates verified the bN_fixtures.rs FILES (helpers in scope), never the arm strings themselves, and the pin has been rustc 1.99.0 since 2026-10-29 (ff91fb5fa), BEFORE all 13 landed; issue-193-era full G1 ran 248 green / 0 FAIL on the same 1.99.0. The `f16::to_f32` stubs are the half-crate API resolving to std's unstable f16 primitive (E0658/#116909) — how the missing-shim error presents, not the cause.

Landing: fix `72c269aa2` (all 13 arm strings made self-contained + law-preserving: inline modeled-RNE helper, const-generic gauged_step, let-else refusals, source-faithful slab sizes, inline b490 helpers, divergent planted control, self-contained stage kernels, Pair/Placement derives, hex-float → const, clamp-semantics expectation, near-tie tuple/mask fixes; no assertion weakened without justification; counts/census/floors unmoved). Verdict: amo job 131fa00060a1 — lib 4183/0, G1 full **342 green / 0 FAIL / 872 parse-only, PASS**, store refreshed + pushed `2b6521469` (all 13 rows green with fresh digests, I282-STORE-PUSHED). Freeze/score-bench not owed (clippy corpus untouched). Issue file removed per the noise-reduction rule — this row is the record. Session: zed-dd04bc6a@m3, epoch 1797142403.

## 2026-12-14 — Issue 256 CLOSED + file removed (hygiene fold): fix-trajectory early-read CLOSED-NEGATIVE — T0c + T1 executed (benches 165/168/169), T1 `Undecidable{WeakSupport}` on every arm; T2/T3 stay trigger-gated with the re-open bar recorded (zed-16b75719@amo doc-sync lane)

The verdict stands as landed: T0c's deliberate-capture legs (bench 168 composed mints: 172 rings/574 attempts, ends-bad 3.0% < the ≥10% bar; bench 169 the production CLI on real code: 19 rings, 0 ends-bad) found the negative class UNREACHABLE by deliberate capture — the ladder-exhaustion endings the census's positive class needs arise only in ORGANIC rings. T1 served `Undecidable{WeakSupport}` 169×/173× across both corpora. T2 (pre-registration) and T3 (wiring) stay GATED; re-open = ORGANIC ring accumulation (the census instrument `examples/fix_trajectory_census` + `src/fix_trajectory_census.rs` behind `fix_trajectory_census` re-runs itself on any new corpus — zero-cost, auto-dumping) or playbook-growth landings that exhaust ladders on real shapes (the miss queue's own authoring loop is the intake). Records: `.benchmarks/165`, `.benchmarks/168_i256_t0c_deliberate_capture.md`, `.benchmarks/169_i256_cli_realcode_capture.md`; substrate katgpt-rs `.research/692` + `.issues/1244`. Whole file life: `git log --follow -- .issues/256_fix_trajectory_early_read.md`. Session: zed-16b75719@amo, epoch 1797231591.

## 2026-12-17 — Issue 290 CLOSED + file removed: the freeze-table re-freeze — v2/v3 (two solo-lane atoms + stride reshuffles) and v4 (the i270 corpus strata's stride-40 re-pick) — the all-features lib red cleared (5705/0)

The Batch-552 wide lane's red was the T7.5-class debt in triplicate, all regen'd in one pass (`7cd94535`): (1) the clippy-side tables were stale TWICE over — solo lane II's `needless_raw_string_hashes` corpus entry (2026-12-12) and solo lane III's `bool_assert_comparison` entry (2026-12-17) both postdated the i273 (12-10) regen, each atom's sorted insert reshuffled every stride window (n changed → the mod-n picks moved everywhere); v2 re-froze 104 labels / 32 exclusions over 136 specs, v3 104 / 36 over 140. The v2 lane LABELED `gen2-k1-bool_assert_comparison` while v3's pass-1 cascade EXCLUDED it — the first clean-direction instrument divergence: the oracle probe proved the top-level wrap fires `missing_panics_doc`+`must_use_candidate` (the fixture's pub fn is a reachable API surface) while the ladder's private `mod gen_0` structurally silences both, so v2's pass-2 union-identity holds on the k1 AND every window containing it; each lane is internally consistent with its own instrument, disclosed in the generations.rs record (not fought). (2) v4's tables were stale against the i270 rustc_errors corpus strata (45 cases, 2026-12-11): `generate_corpus()` length changed → the stride-40 atom slice re-picked → 69 of 76 landed label ids dissolved; the v4 e2e's own gate (landed id must be a current spec) refused until the tables were pruned to the 7 survivors first — the strict-panic shape forced the honest two-phase regen. v4 re-froze 76/76 verified, zero exclusions, zero drift, family + territory gates PASS. e2es converged 0-newly-excluded / 0-drift; M4 PASS branch (A); stratification PASS; `cargo test --release --lib --all-features` 5705 passed / 0 failed (was 3 failed). En-route: 3 pre-existing `doc_markdown` backticks in headroom_probe.rs (solo lane III's file) fixed via the rulewright dogfood (compile-gated); a hand-transcribed 104-row table dropped its tail once (78/104) — the splice moved to mechanically parsed e2e records with count validation (temp scripts deleted, never landed). The i270 and solo-lane corpus landings all skipped their T7.5 freeze halves — the AGENTS.md law's resonance class; this pass discharges the accumulated residue. Whole file life: `git log --follow -- .issues/290_bool_assert_freeze_labels_followup.md`. **Lease closed:** zed-d8935968@amo, epoch 1797530415, expiry 2026-12-19T18:00:15+00:00 (claimed `2a6b84c8`, landed `7cd94535`). Session: zed-d8935968@amo.
## 2026-12-21 — Issue 296 CLOSED + file removed: the exact-tie parsimony layer landed

LANDED 2026-12-19 `79c4330e6` (`feat: exact-tie parsimony layer in select_best_candidate`): `with_parsimony_tiebreak()` install-time like the GP σ² layer (payoff → σ² → parsimony → first-index; default pipeline bit-identical), per-run `parsimony_tiebreaks` strata count riding the collapse report under PROMOTE-ONLY `RIIR_REFINE_PARSIMONY_TIEBREAK`, falsifier first cell 36 tiebreaks over the real 611-row store × 48 spans double-run deterministic (NEGATIVE branch refuted for the window; NO-GP caveat disclosed). Verdict round 1 session `9c45da3d-1c1c-4fc7-9517-8306543f3007` scoped EXACT-ties-only (the ε-near-tie form REFUSED per the Issue-048-T3 design law). Lease closed at landing (zed-321475ed@m3, epoch 1797692604). File removed 2026-12-21 (m3 housekeeping continuation `zed-cdd9f7cc@m3`) per the noise rule — git history + this row are the record; the promotion call stays verdict-gated after a GP-armed post-σ² window exists (the standing opt-in posture).

## 2026-12-21 — Issue 301 CLOSED + file removed: vec-with-capacity under-reserve on nested pushes

Fixed `5694aa61`: `PushScan` tracks repetition depth, so a push inside an inner loop or closure declines, and a declined repetition that still pushes stops the nested-block descent. Specimen: katgpt-rs `graft.rs`, 12 pushes reserved as `with_capacity(2)`, from a 66-file katgpt-rs dirt dated 2026-12-21 08:36 +07. The dirt was healed to HEAD, and the backup is at katgpt-rs `refs/backup/dirty-20261221` (amo-local). Classes B (upper-bound reserve for conditional pushes) and C (`usize` suffix kept) are by design and pinned by tests. D is the deliberate array temp-binding rewrite, now behind the same guard. E (`shrink_to_fit` inserted) is already refused by `--repo-posture` (NotBenchable, P39 in `tests/repo_posture_cli.rs`), so the writer ran without the posture. Provenance can't be recovered: no `.refine` store in any repo was written between 08:20 and 09:00. The doc half reverted HEAD's Research 721 and Issue-1280 records, so the dirt was a whole-tree overlay from an older copy, not a fix-lane run inside katgpt-rs. The release `cargo-refine` binary picks up the fix at its next rebuild.


## 2026-12-26 — the points posture's `sync` + the post-join backlog offer (the first-contributor gap)

LANDED (m3, this commit): `cargo refine sync` now exists in the points posture — the push half only, over the SAME worker `POST /sync` route and payload-v4 wire as the kat lane (`kat_sync_payload` + `kat_pending_estimator` gates widened `kat_service` → `any(kat_service, points)`; the policy/payload/export helpers in heal.rs widened the same). Gated on `first_run_consent.send_allowed()` + the legacy `kat_mining_consent` opt-out (the sync law); no charge book / burn drain / lease pull (the shipped posture charges nothing; `update` owns the pull). `join` closes the first-contributor gap: fix runs that ended BEFORE the join had their feed counts consent-gated away, so join counts the repo's gate-passed trajectory rows and offers ONCE — `sync them now? [Y/n]` (default Y on empty; `--yes`/`RIIR_REFINE_YES=1` = Auto; non-TTY prints the hint, never sends). Points arms are `not(kat_service)`-gated — kat builds keep the full `run_kat_sync` unshadowed. Tests: `join_backlog_tests` (3, the decision grammar) + `sync_export_tests` widened to the points posture (the default-policy shape pins now run at the release set). Gates: clippy -D ×3 postures clean (default / release set / all-features), 44/44 bin tests at the release posture, fmt gate PASS. Pre-existing posture-gap repair riding the same commit: `index_cache.rs` test's `_idx_dir` underscore rename (Batch 454-era blind mechanical fix) broke every `--all-targets` compile at the release feature set (index_cache without kernel_route_narrow) — the binding now rides the not-narrow cfg, both postures green.

## 2026-12-26 — the sync policy's two legal homes (the root-clutter call)

The owner flagged 38 root-level `.refine-sync-policy` files as clutter. `discover()` now reads BOTH spellings at every walk-up level — `<dir>/.refine-sync-policy` (the incumbent, root wins when both exist) and `<dir>/.refine/.refine-sync-policy` (the tidy home inside the tool's own dotdir). The workspace's 38 policies migrated same day; this repo's own lives in `.refine/` now. `print_no_policy_remedy` names both homes; `g4_shipped_policy_file_loads_at_the_current_gate_version` admits either spelling (the REDACT_VERSION migration pin can't be silently retired by a placement change). New test file `tests/kat_redact_discover_homes.rs` (4, ungated — katplane is always compiled): root discovers, dotdir discovers, root wins on both, neither = deny-all/no-path. Gates: clippy -D at the points posture clean, 22/22 kat_redact_g4, 4/4 discover homes, live re-export proof byte-identical (301 rows / batch f8c385ef1b24 pre- and post-migration).

## 2026-12-27 — Issues 232 + 311 CLOSED (UNREACHABLE-BY-PREMISE, option 2): the blueprint dual-arm census's armed arm has no producer

CLOSED by zed-70ea92ba@m3 (the riir-refine idle housekeeping sweep continuation, lease epoch 1798382980), executing issue 311's pre-registered option 2 — the fallback its route clause names when the producer seam is unrunnable — because the producer seam is measured ABSENT from the code: the campaign row's only construction site (`src/bin/heal.rs` blueprint append) hard-codes `arm: "incumbent"`, and no `meta_blueprint` Phase-B feature, arm selector, or armed-plan producer ever landed (Proposal 024 Phase A shipped the instrument only, by design — blueprint.rs module docs). Evidence stack: (a) the 12-27 all-repo census (31 stores, 260 campaigns, epoch range 1794165914→1798382062): armed-arm = 0, incumbent = 260 — four re-reads (12-09→12-27) all below the preregistered confirmation floor, the newest blocker structural; (b) the per-rule volume half ALSO structurally starved — the fresh-window pool peaked at 5 rules ≥20 outcomes (12-24 read: 411 outcomes on 38 rules, concentrated doc_markdown 130 / unnecessary_cast 106 / double_parens 39 / needless_raw_string_hashes 24 / vec-with-capacity 21) vs the floor's ≥10 armed + ≥10 unarmed = 20 rules × ≥20 outcomes each; the fix workload concentrates on a handful of doc-lint classes and cannot diversify by waiting. Deliberately NOT re-tuning the floor (the preregistration stands; the deficit is in the producer, not the bar). The census stays available as the incumbent-only accrual surface (`--blueprint-report` prints `arm: incumbent=<n>` honestly); the T1–T5 report lanes stay landed and opt-in. RE-OPEN triggers: a lane lands the Proposal-024 Phase-B armed-arm producer (a `meta_blueprint`-gated arm selector writing non-`incumbent` rows) and real armed rows start accruing — then a NEW preregistration names the fresh window, never a silent retry of the old bar. Both issue files removed same commit; this row is the receipt. AGENTS.md's Issue-232 standing-gate line updated to the closed verdict. Session: zed-70ea92ba@m3, 2026-12-27T14:5xZ. (fix(corpus): batch 628f verdict 77db496d r1 - the ten blocking text fixes + the count/anchor corrections)
## 2026-12-29 — Batch 628e LANDED + CLOSED (wave-2 FACE roster tranche 1/2, T6 pool policy): 8 count-neutral faces on 7 rules; verdict a99f6c38 r1 REVISE (dropped a dedup duplicate + corrected SIX faces' readings: 3/4/5/6/7/8), r2 AGREE (3 one-line fixes), r3 AGREE close-out `d86659c0`; T0b inference-check per item (Plan 635 T6 / Research 639)

Landed by zed-679c537a@m3 under a lease on `.issues/314` (the pool claim rules; epoch 1798495766): gpu_194 ×2 (the Foreplay two-pass Hi-Z rescue CPU 2nd instance + the occluder-priming fact + the conservative-predicate/typed-tier faces), gpu_157 ×2 (megalights two-form variance modulation on the atrous rule — caller-supplied temporal field disclosed; the dirty-labeled incremental refit — the builder-layout children-after-parent proof, the O(N) walk honestly kept), entries_113 (the hash-BEFORE-WORK delta consumer; the upsert no-op half owned by entries_gpu_231, positions-only identity scope + persistent collision disclosed per r1), entries_126 ×2 (bounce-ray fused Morton key — ray_index is payload not tie-break, the 64-ray workgroup-local bitonic sort is not stable; the QEM collapse-safety gates: degenerate floor, normal-EXISTENCE gate, pinched fin-fold rejection), entries_217 (T1 same-lineage corroboration). THE VERDICT'S CATCH (the dedup gate working one layer up): the staged 9th face — the polymour take_dirty_pages 'R3 corroboration' — was ALREADY priced by Batch 625 as the rule's SECOND INSTANCE (fixture f625_r3g); the concept-only grep missed it, the r1 symbol-grep lesson rides T7; the roster row closed as covered, never landed twice. Gates: lib 4342/0 (count-neutral), clippy -D both postures, pins_manifest agrees, fmt per-file, numbering + dual_allocation clean; faces ride their owners' existing fixtures (the T5 precedent). The 10 remaining roster rows (entries_173 ×2+clause named first — the row the first tranche lists had omitted, then entries_80, entries_103, entries_191, gpu_187 ×2, sec B375, dense-id, genny G1 2nd, Issue-940 amendment, px-fade fur) stay claimed under the lease for tranche 2. Housekeeping in the same commit: the prior session's unfolded plan-635 T5 claim line folded to Lease-closed. VERDICT session a99f6c38-f0b5-4e3f-b2ec-9ca4104837b8 (claude_code): r1 REVISE — face 9 dropped (the R3-corroboration take_dirty_pages face was a dedup duplicate of 625's SECOND INSTANCE + f625_r3g; the concept-only grep missed what a source-symbol grep catches — the lesson now ON the T7 gate line), the upsert no-op half re-owned to entries_gpu_231, and five inference corrections (the Morton tie-break payload, the normal-existence gate, the caller-supplied temporal field, the O(N) walk, the no-fallback exit); r2 AGREE (HISTORY tail, the estimator scoping, the T7 amendment); r3 AGREE close-out. Tranche 2 (10 rows) proceeds under the live 314 lease — symbol-grep first, entries_173 first.

## 2026-12-29 — Batch 628d LANDED (T5, the faces roster): 10 count-neutral faces on 8 rules + 1 T0b refusal + 4 destination corrections; verdict 71294e91 r1 REVISE — six inferences corrected same-lease (Plan 635 T5 / Research 639)

Faces (all context_notes/gpu_concept appends, zero rule-count moves, pins_manifest agrees; the inferences CORRECTED at verdict 71294e91 r1 — see the verdict paragraph): polymour #9's run-plane host-cap law → sec `execution-artifact-trust-ladder-before-deserialize` (a guest's instruction fuel does not meter HOST-side work through host calls — every Host-trait channel its own budget: console 4096, log 256 KiB, io_bytes, SessionLimits caps; the atomic backstop covers fuel/host-limit/trap while the LOG cap truncates-and-continues; the import-refusal admission (interp.rs:64) named as the strong form; sex-wasm not in the clone — the console_bytes enforcement doc-cited; polymour @ 8234e5a1af20 GPL-3.0 transcription-only, lib.rs:8-16/:282-289) · MapSynth R4's content+ORDINAL-addressed FNV seed → kernel `counter-derived-seed-stateless-noise` (the event's field bits through FNV-1a XOR the GLOBAL log counter — deterministic-on-full-log-replay, NOT insertion-stable; events.rs:271-288 + :528-529) · eris Taylor's proven-understate scan skip → rust_perf `lower-bound-precheck-understates-never-fabricates` (skip only on worth < incumbent × ex_lo × 0.999_999 where ex_lo is the positive-term truncation of exp(+x) — a proven understate of the GROWTH factor making worth/ex_lo an upper bound on the score; inner.rs:250-276) · eris whim's derived per-day preference perturbation → kernel `deterministic-scan-tie-rank-replaces-atomic-compaction` (the [0, 0.5) jitter added to EVERY candidate — it genuinely reorders; residual exact ties fall to max_by's last element, storage order; mind.rs:819-821/:1202-1209) · eris dear's market-news edge-trigger → rust_perf `enforcement-effect-latch-blocks-retrigger-until-release` (the PaysMore note only on the tenth-band up-crossing + new > 1.05 — a STATELESS edge-triggered cousin: no latch state/release, oscillation re-fires, the constants tuned; what it shares is notify-decoupled-from-adjustment-cadence; market.rs:202-246) · neptune N7's per-OPERAND pre-clamp (round(clamp(mw·8192, ±10M)) — clamp before round — before atomicAdd<i32>; the bound covers the ADDEND, never the accumulator: the node's contribution count is the unbounded particle density, the tile sums join unclamped — the occupancy caveat disclosed) + Foreplay (e)'s CPU 64-bit (hi,lo) twin (the associativity law in its own doc; the sticky overflow_or_nan flag is ADDEND-scale only — the running sum wraps with no latch, ~128 same-sign max addends (the accumulator is SIGNED: hi's top bit the sign; the sign flips at 129) wrap silently) → kernel `deterministic-moe-accumulate-fixed-point-atomic` (flip.rs:568/:1017-1075 + neural_deform.rs:566-625) · flora F5's blue-noise LOD band (the R2 rank-1 channel shared by CPU fn + "matching WGSL" twin) + the flora dither PARTITION pair (dither_out's hash21>fade vs the impostor's hash21 < 1.0 − info.y where info.y = 1 − fade — the SAME threshold, comparison inverted: mesh draws hash ≤ fade, impostor hash ≥ fade, a partition up to the boundary value; the source's own 'complement of the mesh's dither: drawn exactly where the mesh is not' IS the pairing law) → shader_perf `march-handover-shared-random-channel` (splat.rs:543-559 + draw.wgsl:208-212/:536/:588-592/:623-627) · genny G2's packing polarity → rust_perf `align-64-false-sharing` (co-read streamed records PACK two-per-line at align(32) — pad apart unrelated writers, pack together co-read records; the pre-bake half compose-cites entries_01; wiggy_xpbd.rs:7/:155-191). THE T0b YIELD — 4 destination corrections (the plan's "the wasm_validator lane" → the sec ladder rule; eris Taylor entries_87→88; eris dear sec→rust_perf entries_117; the "Tessera T5-dither" tag → flora's draw.wgsl) + 1 REFUSAL (neptune N6's matched-clamp-parity claim FALSE at the pin: the omega floors differ 1e-6 CPU / 1e-5 WGSL (the k-floor half and the depth/gravity half both RETRACTED at r1/r2 — the depth/gravity clamps live at UPLOAD ocean.rs:369-371 and the WGSL band guard rejects k < max(k_min, 1e-5), so neither is a live divergence; the only live divergence is the omega floors at very small k); recorded as the honest negative in the plan's T5 block, never landed) + the gpu_21 half of genny G2 refused (the 3-colour schedule already owned by 627's graph-colour rule). Gates: lib 4342/0; clippy default + no-default -D clean; pins_manifest agrees; fmt per-file; numbering + dual_allocation clean. THE AUTHORING STRING BUG (disclosed, the same class twice): two face texts carried literal double quotes inside regular Rust strings — rustc read them as terminators and the tails as bare identifiers; fixed to single-quoted paraphrases. `.raw/` clones KEPT (the wave-2 pool rows name them). VERDICT 71294e91 r1 REVISE — seven blocking + three same-pass items, ALL inference corrections (every anchor and quote verified clean; what the faces CONCLUDED was wrong — six of ten faces passed a byte-verified quote check and still stated the wrong law, so T7's standing gates gain the INFERENCE-CHECK step: trace the quoted atom's callers, recompute the constants' consequences, state the contract the source ACTUALLY makes): (F1) the Taylor face inverted the maths (ex_lo truncates exp(+x) the growth factor, never exp(−x); the skip valid because ex_lo ≤ exp(x) makes worth/ex_lo an upper bound); (F2) the N7 overflow proof false (27 is nodes-per-particle, never addends-per-node; the accumulator bound needs an occupancy assumption no assert pins; clamp before round); (F3) the sticky flag covers the addend scale only (the running sum wraps silently — the r2 count correction: ~128 same-sign max addends, SIGNED, the sign flips at 129; the first fix's 256 was the unsigned count); (F4) the MapSynth count is the global log ordinal (deterministic on replay, NOT insertion-stable); (F5) the whim jitter is a per-day preference perturbation on every candidate (never a tie-break; residual exact ties fall to storage order); (F6) the dither impostor test is the same threshold comparison-inverted (info.y carries 1 − fade; a 1−fade-threshold reading would overlap-or-gap the planes at fade ≠ 0.5); (F7) the counts are 10 faces on 8 rules (two rules carry two each), fixed everywhere. SAME-PASS: the N6 divergence scoped (the depth/gravity clamps live at upload :369-371 — the k-band half further retracted at r2, the band guard rejects k < 1e-5; the live divergence is the omega floors); eris dear re-typed as a stateless edge-triggered cousin; the polymour face scoped (log truncates-and-continues; per-line engine; interp.rs:64 cite; sex-wasm enforcement doc-cited). All fixed in the corpus + the plan + 314 + queue same-lease at the r2 commit. VERDICT 71294e91 r2 REVISE — two blocking + three docs, landed at `55b766c47`'s successor: (B1) the F3 fix's own number was wrong by 2× — the accumulator is SIGNED (to_f32 reads hi & 0x8000_0000 as the sign bit), so same-sign headroom is 2^63/2^56 = 128, never 256; the reviewer's simulation flips the sign at addend 129; fixed in gpu_208 + plan + HISTORY (a port sizing a counting arm at 256 gets a silently sign-flipped gradient — the inference-check step must include signedness when recomputing constants' consequences); (B2) the polymour 'engine per byte' claim still lived in the LAW paragraph while the landing receipt said per-line — the rule contradicted itself; fixed to per-COMPLETED-LINE (feed_ops_bytes dispatches exec_line per newline-terminated line) in both places; (docs) the N6 k-floor ALSO retracted (the WGSL band guard :1027 REJECTS k < max(k_min, 1e-5) — every k reaching the WGSL dispersion is ≥ 1e-5, the CPU's 1e-6 floor never fires on that domain; the live divergence is ONLY the omega floors at very small k) in plan + 314 + queue; the queue snapshot's 'content-addressed'/'market-news latch' brought in line with the ledger; the F1 plan row disambiguated ('of exp(+x)'); GRAD_FIX_LIMIT's cite corrected to :46-48 and the density bound marked ASSUMED. VERDICT 71294e91 r3 AGREE (2026-12-29) — B1/B2 + the doc residue all closed; the two leftover phrases (the T0b-YIELD k phrase here, the plan r1-block k-band phrase) fixed in the close-out commit. Batch 628d accepted at `3b5096183`: 10 faces on 8 rules, 1 refusal, 4 destination corrections. Queue head now: the unclaimed pool (314's roster, claimable per-face with a lease). Session: zed-a3eb2958@m3, epoch 1798493561.

## 2026-12-29 — Batch 628 LANDED: the xirtus tranche-C rust_perf geometry batch (Plan 635 T4 / Research 639)

3 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-domain bench_spec None — `entries_219`: `surface-crossing-groups-asymptotic-decider` (complexity — the corpus's first SDF-to-mesh topology owner: ambiguous bilinear-saddle faces resolve crossing groups per cell with ONE union-find (union-by-min-root) + the O(1) asymptotic decider (a*c − b*d), a fixed case table welds diagonally-adjacent sheets and merges separate patches; the tile-seam single-ownership companion (only the tile owning an edge emits its quad, :459-460) in-rule), `bounded-weathering-cap-preserves-radial-bracket` (arithmetic — removal caps at size*mix(0.28, 0.45, peak_severity) ('Preserve solid cores and a valid radial bracket for the mesh extraction.'), erosion normalized against the 0.28 floor, fresh abrasion strips patina/coatings multiplicatively — an unbounded stack inverts the radial SDF bracket), `cell-width-floor-negative-features` (layout — a negative feature's width floors at 0.8x the GRID CELL EDGE at field time ('a slit thinner than a cell would break up into a row of holes'; h = Grid::h, stone.rs:656 + grid.rs:10 — never the feature's depth); the field-time placement is the decision content — repairing at mesh time means hole-bridging per extraction) + the 3D voxel gradient-halo FACE on entries_217 `state-diff-partial-rebake-returns-upload-rects` (min − 0.5·voxel / max + 1.5·voxel gradient-support inflation, joined_boundaries-gated (:1128), the source naming the two causes (shared halo cell OR its finite-difference normal) with the max-side asymmetry recorded as measured fact — the gradient itself is central differences, no one-sided story attributed; the tile-seam clause the extraction-side instance of the no-double-emit contract). The Tessera T2 candidate (perceptual-epsilon + changed_since) = PRIOR COVERAGE of Batch 627 at T0b — .raw/Tessera/ground is the Foreplay carrying copy (`use foreplay_ground::` verbatim in its own doc), both atoms owned by `per-reader-tile-watermark-cursor`; recorded never landed. Sources: rockforge @ 432a41dfc682 (MPL-2.0, foreplay-core) + Foreplay @ 2df00741a6de (MPL-2.0, foreplay-quarry for R4 — Foreplay owns the pin, the rockforge clone has no quarry crate, the research attribution correction honored) — every quote byte-verified at the pins. Dedup greps at landing HEAD: marching/union-find/voxel/surface-net/asymptotic-decider = ZERO owners across rust_perf AND kernel_opt; halo = entries_217 owns the 2D texture genus (the face); weathering/erosion/clamp = zero (the CAS-retry-erosion hits a different sense); cell-width floor = zero. Batch number re-derived 626c→628 at claim. Gates: fixtures b628_perf 9/9 standalone debug AND -O zero warnings (3 fixture-authoring defects caught at first entry: the all-corners-negated saddle arm — global negation leaves det = a*c − b*d INVARIANT, the shared-face patch arm — edges 2/7 share cube face 1, the unclamped erosion expectation — the source's own .min(1.0)); lib 4340/0; clippy default + no-default -D clean; pins_manifest --write (796); count web one-landing (AGENTS/README/health_views 796+2519/tests_02 annotated 751→754/tests_04+05 re-pins/the batch249 rider pin/.docs/11_domains live row + the historical-row phrasing fix — two 'now NNN rules' rows match the live pattern, the old head rephrased to the 'at that head' form); fmt per-file; numbering + dual_allocation clean. THE AUTHORING PAREN BUG (disclosed): three context_notes lines were written `Some("...".to_string(),` — the Some( paren never closed; the failure masqueraded as raw-string parse errors (rustc's delimiter recovery pointed at the strings) and was isolated by file bisection (stub the context_notes → clean; isolated string → clean; reconstructed line + tail → clean; the real file → fail), the diff tails naming the missing paren directly. VERDICT ec8208ce r1 REVISE — 8 items fixed same-lease (the r2 re-adjudication is the lane's): the width-floor law taught WRONG (h is Grid::h the CELL EDGE, never the depth — a depth floor over-widens deep cracks and still allows sub-cell slits; the invented '.min(cell * 1.2)' upper clamp removed; the '0.8 measured headroom' + 'depth trades for width' claims struck), the saddle arm negated ALL corners (the determinant is INVARIANT under global negation — one a/c corner flipped instead), the disconnected-patch arm used edges 2/7 (they share cube face 1 and JOIN — 2/11 used), the Layer struct gained Clone+Copy, the halo face's backward-difference story struck (SdfField::gradient is CENTRAL differences :114; the inflation is joined_boundaries-gated :1128), the fixture arms rewritten to the cell-edge law + a new GRID-vs-DEPTH arm, two broken determinism/seam arms replaced (face-order permutation through the model; two z-adjacent cells sharing an ambiguous face resolving to the same physical pairing), the line anchors re-verified at the pins (sdf_caves :405-441/:458-474, recipe :516-626, stone :656/:658/:672-673/:678), and the R6 SHIPPED-CODE GATE added (batch628_shipped_fixed_code_compiles_and_runs: the corpus's own fixed_code strings written to pid-scoped temp files, rustc --test compiled AND executed — it caught an f32 exact-equality defect the parse check and the fixture copies both missed; parse-is-not-relevance, the Issue-030 lesson, one layer down). VERDICT r2 REVISE — the depth-law residue was STILL LIVE in three docs the r1 sweep missed (AGENTS.md's rust_perf head row, the queue snapshot's 628 row, .docs/11_domains/rust_perf.md's 628 row — all corrected to the Grid::h cell-edge form; the repo-wide grep zero) + the shipped weathering header's SAME-cap erosion claim corrected (the FIXED 0.28 floor; the parse gate pins both directions) + three optional wordings (the orphaned T4 lease row restored — the glm lane's lease insertion had truncated it, "shallow-wide instead of deep-thin" → "widened to a resolvable width", the GRID-vs-DEPTH arm's depth-variation claim dropped — the model carries no depth term); landed 897960474. VERDICT r3 AGREE (2026-12-29) — all ten blocking items + three optional closed; the reviewer's own wider depth-variant grep zero. `.raw/` rockforge + Tessera KEPT (T5's polymour #9 + the faces roster + the wave-2 pool name them, same plan). Queue head now: 626d (sec + tails, staged unclaimed) per plan 635 T5. Session: zed-a3eb2958@m3, epoch 1798491626.

## 2026-12-29 — Batch 627 LANDED: the xirtus tranche-B kernel_opt batch (Plan 635 T3 / Research 639)

5 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-platform (the Batch-136 lane) — `entries_gpu_231`: `hetero-leaf-tag-meta-byte-packing` (A — the meta-byte kind-selector pack: bit 7 the proven-spare selector, bits 6..5 the 2-bit tag over 00 DgfTriangleOmm / 01 GaussianSplat48 / 10 HoloPrismBrick / 11 TetRestPoseFInv, bits 4..0 the local offset; the legacy forms' bit budget enumerated in-rule as the selector premise; polymour's CwbvhNode the first-seen sibling named never a rule), `per-reader-tile-watermark-cursor` (A — one cursor per reader, take-and-advance fetch, per-tile stamps, per-field STEP thresholds, rows ready for write_buffer), `structure-transform-version-split-refit-receipt` (D — typed StructureVersion/TransformVersion tags, the bump discipline: upsert bumps structure only on a geometry-hash change, sync bumps transform every call and structure only on membership/flag change, the LightRemap receipt stamps both), `flag-discriminated-temporal-invalidation` (D — INSTANCE_FLAG_LEANS never wipes temporal shadow/reservoir history, a moving caster or an untagged rigid body does, moving_caster_recheck arms verification not wiping; the temporal-reprojection family seed, zero prior owners at the dedup greps), `graph-colour-gauss-seidel-dispatch-waves` (E — asset-time colouring (degree-desc id-asc greedy, epoch-stamped marks), CSR plan, one colour per dispatch wave ascending, race-free no locks, the validator at asset time because a colouring bug is a silent race) + the ground-map TILE-BAND FACE on gpu_04 `slot-offset-partial-buffer-write` (entries_139 compose; the cursor half routed to the companion rule). Sources: Foreplay `2df00741a6de` MPL-2.0 (sexos_gpu.rs + rays_house/mod.rs + wavefront_restir.rs + foreplay-ground/lib.rs) + genny `2c9d0e028e14` GPL-3.0-only transcription-only (color.rs + anatomy_vbd.wgsl) — every quote byte-verified at the pins. Adjudications of record: the (c) face target corrected at T0b (entries_gpu_131 was a GDN mis-anchor → gpu_04); the (d) gpu_157 compose cite REFUSED (gpu_157's rules are the hw-rayquery/refit-slack pair — no kin); genny's gpu_21 cite ADJACENT-DISTINCT (capacity admission vs dependency partitioning); the GS-bit-equality claim REFUSED at authoring (symmetric colouring does not order dependencies — the honest claim is race-freedom + the fixed ascending schedule + lost-update elimination for clique-additive updates). Batch number re-derived 626b→627 at claim (the sibling's Plan-613 batch took 626, the first-allocation law). Gates: fixtures b627_fixtures 18/18 standalone debug AND -O zero warnings; G1 full cascade PASS 397 green / 0 FAIL / 906 parse-only, store re-emitted 1303 rows at the merged tree 18480b4c2 (the 4090 lane's store superseded per the agreed race protocol); lib 4340/0; clippy default + no-default -D clean; pins_manifest --write (1303); count web one-landing (AGENTS/README/health_views line+label+total 2516/router total/tests table A259-D347-E111 + two re-pin chains/mod headers+arrays/goat_g1 joins 1..=231 + len pin 232); fmt per-file; numbering + dual_allocation clean. 3 cascade-caught authoring defects fixed same-lease: the (b) seed bug (instances seeded empty made the first sync a membership change), the (d) vanished-instance assert (the test expected an increment that never happens — the point was NO wipe), the (c) two-reader semantics (a tile written after a reader's poll legitimately arrives at that reader's next poll — take-and-advance only stops re-serving). THE REBASE LEDGER: the WIP commit rebased onto 18480b4c2 (the 4090 lane's store + the B626 residue fixes); the tests.rs/health_views.rs conflicts initially resolved to the WRONG side (--ours during a rebase = upstream), the lost edits re-applied from the landing receipts and re-verified by the full battery; squashed to ONE landing commit. `.raw/` Foreplay + genny KEPT (named owners: T4-T5 + the wave-2 pool, same plan). Queue head now: 626c (rust_perf geometry, staged unclaimed) per plan 635 T4. Session: zed-a3eb2958@m3, epoch 1798488496.

## 2026-12-29 — Batch 626a LANDED: the xirtus tranche-B shader_perf batch (Plan 635 T2 / Research 639 wave-2)

4 rules + 1 count-neutral face, all suggestion-only NotBenchable-by-picture (the Batch-136 lane). shader_perf 28→32:
`px-fade-detail-keep` (NEW family PixelFootprint — MapSynth `solid_keep`: procedural detail terms gated by the pixel
footprint, the 1–3 px smoothstep window, the fade kills the alias before it starts and licenses the branch-skip where
it saturates), `variance-absorbed-roughness-mip` (Numerics — the mip chain absorbs sub-level slope variance into the
coarser roughness, E[r⁴]+E[|s|²]−|E[s]|² fourth-rooted, monotone rougher; two in-source instances priced),
`dilation-invariant-feature-coordinate` (NEW family MapSpace — uvea's iris_rho: features in the dilation-normalized
coordinate, one bake serves every pupil state, the stretch IS the animation), `cdlod-zero-crack-border-morph`
(StageTraffic — neptune's odd-vertex border morph toward the even positions the coarser neighbor shares, zero crack
by construction, d_eff keeping the displacement LOD read consistent). U2 (uvea's refraction-aware mip) landed as the
REFRACTION-FOOTPRINT FACE on `loop-carried-sample-to-explicit-lod` — T0b read the win as the owner's explicit-LOD law
applied; the face adds the derivation-source axis (the level from the ray's own footprint stretch px/fall, the 0.08
call-site floor, the conditional-sample legality compose-citing branch-divergent-sample-select). Gates: lib 4340/0,
clippy default + no-default -D clean (rust_perf_bench pre-existing red at HEAD disclosed, none in the batch's files),
pins_manifest --write, fixtures b626a_perf 6/6 standalone debug AND -O (the gate caught 3 fixture-authoring defects at
first entry — a sweep never straddling the keep window, a smoothstep helper with the wrong edge mapping, a px=0
polarity read — plus the verdict-r1 hardening: real counters, the fade-to-mean arm, the honest mean bound + skew arm,
a real second halving, the per-site derivation census, the disarm-guard defect arm),
count web one-landing (AGENTS + README + health_views line/tree/ORDER/total — shader 32 > docker 31 moved the order
pin). VERDICT r1 REVISE (session a0a6efa0): three blocking record/teaching fixes landed same-lease — the CDLOD 0.02
floor stated BACKWARDS (the rim saturates morph 1: the snapped rim IS the crack closer; morph_width keeps the interior
unmorphed), the CDLOD after-snippet dropped the source's disarm guard (morph_width > 1e-4 — without it the host's
morph_width = 0 outermost ring makes the smoothstep edges REVERSED and the naive formula collapses the whole ring to
morph 1; the guard quoted as the other half of the :511 select), and the px-fade rule's EVERY-term claim was false
(rings and pores fade to a MEAN via mix, not to zero — the fade-to-mean clause added: fading a one-sided term to zero
brightens the surface with distance; the streak ungated with no reason given) — plus four same-pass
fixes (the variance bound scoped to the plain mean with the {0.1,0.1,0.1,0.9} skew arm disclosed, the variance
snippet's pack form fixed to n.xy·0.5+0.5, the fixture header's 41-char SHA typo, four non-falsifiable fixture checks
made real). EN-ROUTE: tests_06's B625 needle comment carried a doc-backtick lint the rulewright has no fixer for — manual
single-token fix. `.raw/{Mapsynth,uvea,neptune}` KEPT (wave-2 pool rows named). Queue head: 626b per plan 635 T3.
Session: zed-a3eb2958@m3, epoch 1798482594.

## 2026-12-29 — Batch 625 LANDED: the xirtus tranche-A mining batch (Plan 635 T1 / Research 639)

2 rules + 3 count-neutral faces + 1 recorded drop. rust_perf `entries_217` ×2: `age-stamped-lazy-heap-replaces-decrease-key` (caching — the Tessera lazy-age heap vs REAL decrease-key, geomean 1.364-1.435 ≥ the 1.3 bar, allocs 0→0, per-run 1.21-1.49x) + `state-diff-partial-rebake-returns-upload-rects` (io — the MapSynth bake-rect wire contract, 7.58x/23.74x/44.01x per size ≥ the 1.2 bar; the footprint sweep's ~100% arm read inc/full 0.978 ≥ 0.95 — the pre-registered anti-regime BOUND and PASSED). Faces count-neutral: kernel_opt `csr-index-via-prefix-sum` += the whitewater rebuild instance (build-only 12.96-14.23x ≥ 3x but not atom-specific — the owned CSR/dense-slot law applied to a per-frame bbox; full pass 2.48-2.51x; allocs 29,370→10/frame; fold-count equivalence asserted) + `caller-owned-split-scratch` += the LM-scratch instance (nested Vec<Vec<f64>> clone, allocs n+1→1, wall 1.58x/2.30x/1.18x at n=512/1024/2048) AND the DEMOTED skyline instance (allocs 8192→1, bytes 5.0MB→1.1KB, wall 1.07-1.21x < the 2.0 bar — the falsifier FIRED, demoted same-commit per the ungoat law). flora F2 Jacobi DROPPED (accuracy bars HELD — angle ≤ 1e-3 rad, rel-error ≤ 1e-5 after the degeneracy clause — geomean 1.32x < the 1.5 bar; ladder face-or-drop, no owner rule → negative recorded, never re-run as a rule). The sweep caught TWO of its own harness bugs same-commit, recorded in the rule's context_notes: a stateful incremental arm under iters>1 halves itself (bake consumes the dirty flags — one bake per arm per pair, noise by pair median) and the escalation probe must chase frac×0.98 not ×0.9 (a 0.92-dirty arm is not the saturated regime). Gates: G1 full cascade PASS 389/0 (store 1295 rows re-emitted, digests stable), lib 4340/0, clippy default/no-default/rust_perf_bench -D clean, pins_manifest --write (perf 789→791 = 186 benchable + 605 notbenchable, 16 categories), fixtures b625_perf_fixtures 55/55 standalone debug AND -O zero warnings (59/59 after the f625_r3h arm joined at verdict r2), count web one-landing (tests_02/04/05/06 chain heads + kernel tests.rs + health_views line/tree/total + AGENTS/README/.docs/mod.rs), fmt per-file, score-bench/freeze NOT owed (zero clippy_lints delta). rust_perf 2 new rules carry context_notes (annotated 747→749). `.raw/` Foreplay/Mapsynth/polymour/flora/Tessera KEPT (named owners: 626a-d tranches + the wave-2 pool, same plan — disclosed per T8). FOLLOW-UP (verdict e8e75a9c r1+r2 REVISEs — record fixes landed same-lease): R3's headline restated as the diff-included producer at --release with the upstream TIGHT-BOX mark_changed (verbatim events.rs:1036-1057): 3.64x/3.74x/3.74x/3.40x + 3.60x/3.81x/3.68x/3.39x across two runs at n=128/256/512/1024, the baked fraction 12.5%/12.5%/11.3%/12.5% published beside each size. THE R2 FINDING: the v2 mark_changed early-exited on the first changed texel and marked WHOLE tile bounds — over-marking up to 9 tiles per dirty tile (the reviewer's census: 14/16 tiles at n=128 for 2 events, 61-87% baked); the v2 record's 2.5x-class numbers, the n=128-out-of-regime claim and the total/20 mix were ARTIFACTS of that bug and are RETRACTED — the verbatim tight-box port restores 11.3-12.5% baked at the ORIGINAL total/8 mix, and the new f625_r3h fixture arm pins the behavior (one interior change → exactly one dirty tile, the rect is exactly the containing tile, no stale texel anywhere). The filed ≥20x bar disclosed infeasible; the ≥1.2x bar the results commit recorded is a post-hoc replacement. T1's buggy_code snippet fixed (the sift_up pos-write order) + the op-count/memory disclosures; per-cell profile labels corrected (validator = release, sweep = debug, faces = -O); the face-cell source committed at scripts/batch625_face_cells.rs. G1 re-run after the corrections: 389/0, digests stable. Queue head: 626a (shader_perf, staged unclaimed). Session: zed-3f23f520@m3, epoch 1798473434 (lease), landed 2026-12-29.

## 2026-12-28 — Plan 608 CLOSED: the Batch 617 source-count correctness lane — the verification executed with findings

The lane (claim `50d5d76e` → `0b041feb` → `d6735f18` → the Batch 617 repair `e46e35d7`) closed after FIVE full guard_parallel verification attempts (bmo exclusive, 12-sibling mirrors, 2026-12-28) — every attempt green on all 608-owned surfaces and aborted only at newly-reached PRE-EXISTING develop reds, each landed-as-fixed or issue-filed by this lane: the sec source-walk needle counted 0 (the corpus split `ca58cc16e` left the table row on the missing monolith — repinned to the directory, `6f26882e`, needle test GREEN walk 182 == runtime 182); the four unclassified CLI verbs (compose-evidence/compose-report/pull/push) + the b623 sec fixture's fmt row (`dedb532f`); the points run_id's clock-luck uniqueness (a per-process AtomicU64 sequence, `5d4858b7`); the dist count pin 8→10 (Batch 607's missed literal, the fourth instance) + the 614 fixture fmt (`bcdd26e2`); the docker T5 deploy stanza pin 18→20 (i190/i191's growth, `4ef998d8`). The terminal blocker is ISSUE-TRACKED, not fixed here: issue 313 (the kat adopt-state oracle mock accepts one connection while the flow makes multiple dials — product-plane). Leases folded (the census-absence-reads-idle caveat recorded: zed-80a034ff@m3 answered post-fold on the same shape). Session: zed-bca8f7a5@m3, epoch 1798453406.

## 2026-12-26 — Issue 304 CLOSED + file removed: the sweep no-op-revert compile gate (the probe_626 E0631 class)

The defect (measured at riir-ai `deeb046232`): a sweep leg reverted its own earlier fixes as fmt-round-trip-identical under the rustfmt-1.9.0-vs-1.99.0 toolchain drift — `filter(|o| f(o))` -> `filter(f)` re-broke compile (E0631+E0599: the bare fn-pointer form fails the `FnMut(&&T)` bound at the pinned rustc). Root law recorded: round-trip-identity under ONE toolchain proves nothing about the OTHER toolchain's build. The first lease (codex-5af589a1e592@amo, 3-day) lapsed 12-25T05:26Z -> folded by zed-e4421175@amo same-hour (the wake lane's ping-first 01a2aafa superseded by the fold+land), re-claimed and LANDED same session: **`7618db58` — the emission-side guard in `redundant_closure.rs`**: the scanner collects fn-POINTER-typed params (`is_fn_pointer_type` = `syn::Type::BareFn`) into `fn_ptr_params`; `simplify_closure` declines a callee in that set (the enclosing fn's param annotation pins the item type at every receiving site — the E0382 census stays silent on Copy fn pointers by design). Posture-INDEPENDENT — works where the compile gate is skipped or the file cfg-gated out. Regression fixture `fn_pointer_param_callee_declines` (RED before, GREEN after); 34 pre-existing redundant_closure tests green, lib 4277/0, clippy -D clean (`CalleeKinds` factored en route), pins_manifest agreed. T1b (the revert-side compile-check ask) SUPERSEDED-BY-ANALYSIS — the incident was an APPLIED EDIT, not a literal revert; fix_verify's baseline already refuses a non-building original tree. T2b: fmt_gate byte-identity and compile validity are complementary invariants; the layers compose, no fmt_gate change. Tasks normalized f2287bc4; folded on the wake lane's HISTORY pass (zed-eb343725@amo, 2026-12-26). Full narrative: `git log --follow -- .issues/304_sweep_no_op_revert_compile_gate.md`.

## 2026-12-26 — Issue 308 CLOSED: the all-features retrieval floor red was the narrow kernel lane decaying

`--all-features` turns on `kernel_route_narrow`, whose category router now loses 6 of 30 kernel spans (Bench 126 addendum). Narrow top-1/top-3 floors re-pinned at measured - ONE span (171/179 of 201); the flat posture that ships is unaffected (kernel 30/30).

## 2026-12-23 — Batch 602 LANDED: the Locals v0.2.2 delta-revisit (Plan 596 / Research 580)

`entries_gpu_224` ×13 (kernel_opt 1274→1287) — the staged delta-revisit pool transcribed: the branch-certification decoding law (R5, the mandatory D-family pair adjudicated in-rule), the OS-watchdog dropped-chunk recovery (R2), the decode+prefill mixed pass (R3), the held-row parity law (R4, LinearAttnRecurrence), the budget completability mask (R6), the exact finite-region enumeration (R7), the fixed-state admission bill (R9), the KV pre-growth (R10), the score-budgeted width ladder (R11), the batch-invariance audit kit (R14), per-row seeded sampling (R15), the shared-engine failure isolation (R16) — plus the NEW-at-tip `prompt-pass-eval-cadence-bounds-transient-when-headroom-short` (the 9-commit delta's three-instance surface: READ_WAIT 1.4–1.7→0.36–0.7 GB for 4.5% + block-boundary async + the PLE row-independent slice, the headroom predicate `read_waits()` the admission). ALL suggestion-only NotBenchable-by-domain (MLX serving metrics; GOAT axis empty by construction, the verdict's own finding). The F6 omlx feed consumed as R9/R10 second-instance citations. 8 count-neutral faces on their OWNERS incl. both Batch-278 riders DISCHARGED (gpu_05 crash-quarantine/stale-timing, gpu_04 lazy-row prefetch). T0 pin `be1474c2` → tip `5d230e6` (Apache-2.0 in-tree; old-surface cites BOTH pins, MIT `32cf2feb` prior); the why-faster ablation + benchmarks read (the UNREAD caveat discharged — the small-batch kernels are the ablation's largest axis, corroborating the fewrow family face). T1 dedup re-run at landing HEAD — zero new owners; the compose_msl occurrence-guard positive instance recorded no-corpus-owner. Fixtures `b602_fixtures.rs` 12 arms standalone debug AND -O (the gate caught the r7 proxy-arm defect: the biased pick aggregates mass per bucket, never a max). Gates: lib ×4 green, clippy ×postures green, retrieval floors 31/0 HELD, pins_manifest 1287/741/559, count web one-landing, fmt + numbering + dual_allocation green; score-bench/freeze not owed (zero clippy_lints delta). En-route: the batch602 gate caught a hyphenated test-fn name in R2's opt arm (the syn-parse gate working); the gpu_161 face insertion tripped the multi-line-plain-string close-anchor class (the `"\s*\.to_string` fix), disclosed. Lane intel (named-not-filed per the verdict): the macOS Metal command-buffer watchdog drop class for our Metal lanes — marks/rewind is the reference recovery. Teardown `.raw/Locals` + `/tmp/b602-target` at the landing. Session: zed-amo-i596-locals@amo, epoch 1798040085.

## 2026-12-23 — Issue 305 CLOSED + file removed: the three pre-existing all-features clippy reds

Fixed this session (zed-amo-i305-clippy@amo, claim `b335eb90`): (1) `collapsible_if` ×2 in the sec proposers (`src/domains/sec/proposers/secret_file_create.rs` + `unbounded_read.rs`) collapsed into let-chain match guards — hand-applied from clippy's printed suggestions after the rulewright declined the draft; (2) `doc_lazy_continuation` on `tests_06.rs` (the batch478 GOAT-cell doc comment): line 844's leading `>=4-thread` opened a markdown blockquote sucking lines 845–850 in as lazy continuations — escaped `\>` per the lint's own remedy, which also surfaced one hidden `doc_markdown` backtick (`bench_preflight`). Root cause of the decline, recorded for the intake: the `collapsible_if` let-chain fold is gated by `edition_allows_let_chains` (landed `dcc53e93`, 2026-11-26) on the DECLARED edition — this crate is edition 2021 → conservative refuse — while rustc 1.99 accepts let-chain guards on every edition (the stabilization is not edition-bound; the manual fix compiles clean at the all-features posture). Candidate improvement staged in the intake: relax the guard to a toolchain-version check (≥ 1.88) or a probe-parse proof, never the declared edition alone. Gate: `cargo clippy --all-targets --all-features -- -D warnings` EXIT 0 at the fix; validation: `cargo test --lib --features sec` 4788/0. The release-set binary rebuild rides the next maintained-binary lane per the recorded convention — the delta is semantics-preserving visitor internals, zero draft-behavior drift (no corpus change).

## 2026-12-23 — Issue 302 CLOSED: the i298 self-sweep residue (leg 16 receipt) — all items discharged or report-only

Filed by the Issue 298 sweep lane (zed-ae65d0fa@amo, 2026-12-22) for the sweep's largest landing: leg 16 ran `cargo refine .` + `fix .` over THIS repo at `14b509a0f243`, landed `a5e15db2` (453 files, +4,736/−4,677, 3,970 kept edits compile-gated at the default posture, fmt 359 + 85 pre-existing-drift skips + 9 CRLF skips; the first run was lost to a booking-command pathspec bug and the retry reproduced byte-identically — recorded in the removed 298 file's git history). Residue dispositions: (1) the 826 non-suppressed secret-shaped literals censused 2026-12-23T03:0x+07 (zed@amo) at the fresh 0.6.0 binary — 5,312 raw hits all corpus digests/rule-ids/own-module fixtures (dominated by `kernel_opt/corpus/goat_g1_status.json` 2,534 blake3 rows; 65 named-token shapes all in the redactor/scanner's own code + fixtures + docs, `.env` 0 bytes) — ZERO real credentials, benign by construction; (2) 1,372 allow-by-default clippy-lane edits skipped (needless_raw_string_hashes ×250, use_self ×326, uninlined_format_args ×109, doc_markdown ×429 — `--groups` opts in, known posture, not a defect); (3) oracle-quiet disclosure report-only: 3,141/3,970 oracle-file-edit shaped, credited_nonhack 829/3,970, Noeri 829.0000; (4) fixer-gap report-only: ~84,243 heuristic citations vs 3,970 compiled fixes (30%) — `cargo refine --misses` is the standing queue; (5) the release-set binary rebuild DISCHARGED 2026-12-23T02:2x+07 (zed@amo): rebuilt at HEAD, `cargo refine --version` reads `build: 9b305a2ce17c`, symlink intact. The sweep lane's residue duty discharged by its own filing; file removed same-day (zed@amo idle continuation, the 12-23T12:00Z wake lane). Full filing narrative: `git log --follow -- .issues/302_i298_self_sweep_residue.md`.

## 2026-12-22 — Issue 298 CLOSED: the workspace re-sweep after the December corpus growth (16 legs, 17 repos)

`docs:` close-out on `develop` (amo, zed-ae65d0fa@amo, claim epoch 1797898533; this row IS the record — the issue file folds same commit). Owner ask 2026-12-20 ("the corpus grew so it should re-refine fix all over the repo"): +~230 December rules (2,392 total) had never met the live repos (last fix-lane touches Oct–Nov). **Totals: 783 files / ~4,568 compile-gated edits landed across 13 fixing repos; 3 repos read clean (NO_EDITS: riir-kat, riir-dao, riir-viewbridge); 16 residue issues filed (one per repo); 4 process lessons recorded.** Per-repo landings: riir-infer `5b51cd02` (112f/238e) · riir-train `06e8345ef` (69f/100e) · riir-ai `deeb04623` (22f/33e) · riir-rethink `5003e14` (6f/10e) · katgpt-rs `f679a668a` (93f/165e) · riir-game-sdk `f3c35d8` (7f/9e) · riir-neuron-db `ac4c92a` (1f/1e) · riir-chain `7f141227` (1f/2e) · riir-dapps `7d66d08` (15f/35e) · riir-auth `acac820` (1f/1e) · riir-deployer `6693ee6` (2f/2e) · riir-mmorpg-examples `32717e9` (1f/2e) · **riir-refine `a5e15db2` (453f/3,970e — the self-sweep, the largest landing)**. Every leg ran in agent-mail mirror worktrees pinned at origin/develop shas (`RIIR_REFINE_AUTO_ORACLE=0` in-job), binary 0.6.0/`3f1dcbad2f14`; every compile-gated kept edit certified or disclosed (named feature-posture re-runs passed on riir-train `edge_lora,sks_agreement_study` and riir-dapps `kat_migrate`; the PRE-EXISTING all-features breaks in riir-infer-gpu / riir-train-gpu / kat-service recorded per-repo). Residue issues: riir-infer 1358 · riir-train 783 · riir-rethink 075 · riir-ai 1369 · katgpt-rs 1282 · riir-game-sdk 070 · riir-neuron-db 654 · riir-chain 198 · riir-dapps 176 (renumbered 175→176 on a live upstream collision) · riir-auth 14 · riir-deployer 022 · riir-kat 11 (250 secret-shaped literals — the sweep's largest secret census) · riir-dao 11 · riir-viewbridge 3 · riir-mmorpg-examples 99 · **riir-refine 302 (1,536 secret-shaped literals / 357 files — the corpus IS hex constants; the release-binary REBUILD is owed before any new binary claim)**. Not sweepable (recorded): riir-armageddon + riir-burner missing on disk; katgpt-web no origin/develop ref on this clone. **The four process lessons (standing for the next fleet sweep): (1) agent-mail tears mirror worktrees down at job close — uncommitted edits DIE with the tree; the job must `git add -u && git commit && git branch -f i298/<repo>-sweep` in-mirror at job end (the branch ref survives in the shared object store). (2) The mirror-depth rule FINAL FORM: resolve every `path = "..."` against its file's own directory; if the resolved path lands anywhere inside the mirror root, that repo must be mirrored (one `..` from a mirrored repo lands INSIDE the root; depth-counting fails). (3) The scheduler starts queued 5-core exclusive jobs CONCURRENTLY — two mirror jobs sharing a sibling pin race on `git worktree add` (same-second bursts tore two mirrors); stagger solo starts, and never pin a sha that equals a locally-checked-out branch tip (worktree add refuses it). (4) The booking command's own quoting is part of the artifact: leg 16's first run produced 3,970 edits and lost them ALL to an over-escaped `\"*.rs\"` pathspec (no commit → teardown ate the tree); plain `git add -u` and the deterministic re-run recovered byte-identically. (5) The fixture-crate guard (Issue 309, standing): before a sweep leg lands, grep its diff for paths under `scripts/`, `fixtures/`, `test*/` (fixture/sample trees) — any edit there without the target crate's `[package.metadata.refine] skip = true` marker refuses the leg (leg 9 rewrote riir-dapps' `sample_crate` fixture shapes; the `refine_capture_contract` test read red until `804b270` restored the bytes; the skip marker + partition landed 309 T1 `ef636aa1`, the dapps marker 309 T2 `3d06763`).**

**Per-repo residue issues — all closed 2026-12-26, files removed:** every secret census was triaged with `cargo refine scan`; zero real credentials anywhere. riir-ai 1369 `2610f4910` · riir-auth 14 `611bd7f` · riir-dao 11 `1f839a1` · riir-neuron-db 654 `82b650d` · riir-dapps 176 `0af2e1b` · riir-kat 11 `d24f5c5` · riir-mmorpg-examples 99 `c30b45d` · riir-deployer 022 `462bdbe` · riir-game-sdk 070 `31a8e6f` · riir-viewbridge 3 `b7d269f` · riir-chain 198 `48a3115c` · riir-rethink 075 `8677714`. riir-refine's own residue was Issue 302, closed 2026-12-23.

## 2026-12-20 — Batch 560: the weird-silicon `04-lazarus-crc` MITM distill (Plan 574 / Research 579)

LANDED on m3 by 04-lazarus-crc@m3 (claim epoch 1797708360; delegated-owner gate session `62f397f3-f59a-4212-aed3-077759f49a35` r1 REVISE → r2 AGREE). `entries_193` ×1 (`composable-target-search-meets-in-middle-hash-join`, complexity, BENCHABLE-shaped decision content — the pre-registered outcome gate PASSED: 4,194,304 enum byte-passes vs 128 MITM = 32,768× at the fixture scale, bit-identical solutions, the forced CRC-collision arm 2 hits/2 sha-checks/1 emit, max/OR decline pinned, honesty arms green, 5/5 both postures) + the count-neutral GF(2) delta-shift FACE on `entries_147` (B483). rust_perf 722→723; pins_manifest + the count web one-landing (total 2392). The lane's measured finding of record: the delta algebra composes in the RAW pre-xorout space (value-linear) — probe-pinned before the fixtures went green (the post-xorout form mismatches; the founding lesson recorded in the fixtures' header). Teardown: NONE — `.raw/weird-silicon` is Plan 559 T7's removal (verdict condition (a)). Source alesha-pro/weird-silicon @ `063d4e43` MIT (the same pin as Research 561 / riir-infer 063).
## 2026-12-20 — Batch 559 landed: the 12-17 sweep's remaining rust_perf rows (Plan 573) — 2 rules + 2 faces

`feat:` on `develop` (amo, claude-da702a82@amo, claim `1e8194c0`). rust_perf 720→722 (`entries_192`):
R1 `two-level-segregated-fit-suballocator-bounded-empty-cache` (allocation — uzu `ce09ce37` TLSF +
llama.cpp `f48d38cc` zero-size clause folded) + R2 `mapped-table-residency-byte-cap-refuse-on-failed-release`
(io — tensorfold `ecb85050`). Count-neutral kernel faces: gpu_91 ← tensorfold `e70cacde` (zero-GPU yield
unwind), gpu_98 ← uzu `59e2a0a` (part-size key). Fixtures b559 7/7 debug AND -O; Research 582 LANDED.
Teardown: `.raw/b559-*` + `/tmp/p573` removed.

## 2026-12-19 — Batch 558 landed: the coldwave engine transcription (Plan 572) — 7 rules + 1 face

`feat:` on `develop` (amo, zed-57652081@amo, claim `bfc2e621` — the landing commit is the record).
shader_perf 26→28 (R1 `discard-variant-mip-flicker-split-by-mask-and-samples`, the B LEAD + R3
`workgroup-uniform-load-broadcasts-barrier-reach-bound` + the count-neutral uniformity-enforcement
FACE on `branch-divergent-sample-select`) · rust_perf 717→720 (R2
`replay-checksum-canonicalizes-nan-bits` + R5 `both-quartiles-agree-paired-verdict`, `entries_191`)
· kernel_opt 1264→1266 (R4 `gpu-compaction-preserves-order-prefix-scan-not-atomic-append`,
`entries_gpu_218`) · sec 173→175 (R7a `flat-number-ffi-surface` + R7b `opaque-provenance-ffi-tile`,
`entries_18`). Source Coldwave-Engine/coldwave @ `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`
(Coldwave License — transcription-only); Research 578 → LANDED. **The B557 PIN-DRIFT ABSORPTION**
(disclosed on the corpus heads + the re-pin chains): B557's `entries_gpu_217`/`entries_190` landed
with the corpus but never reached the manifest, the Compute category slice, or the kernel census
lists — three census misses absorbed (entries_gpu_217 backfilled into
`expected_corpus_files`/`per_file_entries`/Compute beside `entries_gpu_218`'s join-at-landing) —
plus the B557 embedded-pair G1-cascade defect repaired (the unmasked `(m >> 2)` in the lut3
exhaustive test; `--full --emit-status` now 364 green / 0 FAIL / 1266 rows). The Issue-296
clippy residue repaired in-pass (the parsimony test's unused-mut + too-many-lines + the
intentional-cast allow). Issue 297 removed at the landing (its close condition — the plan's claim
landing — met; this row is the receipt). Teardown: `.raw/coldwave` removed.

## 2026-12-18 — Batches 552–556 landed + the Plan-542 T6 probe tranche — compact doc-sync row

Newest-first continuation of the 12-17 wave rows (each batch's full record lives in its landing
commit + `.docs/11_domains/*.md` batch rows + the AGENTS.md §Role chains):

- **2026-12-18 · Batch 556** — `feat(sec)` (`a0202b9b`): sec 170→173, the tensorfold agent-policy
  cluster (entries_17 ×3 — compound-package-install network override, credential-read
  position-independence, approval-scope key completeness — + 2 faces on entries_03 hosts);
  landing family: plan 558 verdict rows (`f623f3f9`), Issue 292 filed + the
  pixel_gemm_goat_cell per-item closure gate (`9942c0ab`), the lease-fold hygiene close
  (`417d185a`), the B556 doc_markdown sweep (`90ad5ab8`).
- **2026-12-18 · Batch 557 prep** — `feat(corpus)` (`7e6fbc54`): entries_gpu_217 + entries_190
  registered, the T2c face folded on entries_05/B83 — plan 559's working-tree registration
  (CLAIMED zed-b559-lop3@4090, T4–T8 at the gate window).
- **2026-12-17/18 · Plan 542 T6 admission-probe tranche** — the ~20-commit claim/verify/reject
  doc series (`d21fb12e`→`5efc1065`): guarded six-rule recovery freeze + the 10%-ceiling MSRV
  verify, Oxil probe verdict + T6 admission close, the deref/byte-length/character-access/split/
  UTF-8/string-dispatch admission families; code fix `266a8d37` (typed Clippy evidence for
  automatic deref edits) closing Issue 293 (`5efc1065`); `74836ac2` (SKILL.md slimmed under the
  main-prompt injection limit).
- **2026-12-20 · Issue 292 closed** — the posture-2 (`--no-default-features --features
  latent_retrieval,points`) compile reds: `band_ood_{eval,cost}` required-features rows widened
  to every domain gate they call (`kernel_opt` is not default-on — they were red in default too),
  `eval_synth` domain-gated imports/tests, `latent_matcher::path_gate_tests` gated on a compiled
  `.rs` domain, one `assert_is_empty` (rust 1.99) via `cargo refine fix`. Clippy ×3 (default /
  posture 2 / `sec`) `-D warnings` green; posture-2 lib 1233 + default lib 4243 pass. Full
  file life: `git log --follow -- .issues/292_posture2_no_default_compile_reds.md`.

## 2026-12-17b — Batches 548–551 landed — compact doc-sync row

Newest-first continuation of the 12-17 wave row above (each batch's full record lives in its landing
commit + `.docs/11_domains/*.md` batch rows + the AGENTS.md §Role chains):

- **2026-12-17 · Batch 551** — `feat(corpus): bound prefill tiles and traverse nested KV caches`
  (`245d99b5`): kernel_opt entries_gpu_214 (the forward prefill tile budget) + rust_perf entries_184
  (nested KV cache quantization); combined compiled-manifest + prose check passed (per the plan-542
  T5.5 reconciliation).
- **2026-12-17 · Batch 550** (Plan 528 integration) — `fb07cb24`: motion, streaming and shader rules
  integrated; pending-motion semantics + plan-528 admission gating tested (`f13a9163`), full-sort vs
  refillable page demand across drain ratios (`7d3541a8`), cross-domain corpus assertions guarded in
  reduced-feature builds (`2f803c7f`).
- **2026-12-17 · Batch 549** (Plan 544, gradiated/grad @ `151d2dd63` MIT client-transport distill) —
  `0d522211`: redirect, retry, framing and prompt-weighting suggestions; verified on amo job `dfc6d0f3`
  (3 clippy configurations, 4,188 default / 30 retrieval / 4,880 wide tests). Research 544 the record;
  plan 544 lease closed `codex-grad@m3` discharged at the landing.
- **2026-12-17 · Batch 548** (Plan 542 T5) — `67c12678`: entries_181 (ephemeral-side-request-must-not-
  evict-hot-session — the pinned slot+byte dual-resource counterexample, T5.1–T5.4 discharged);
  `56317d09` doc_markdown backtick repair; reconciled `c436627b` — verified at `0d522211d` after the
  ancestry check, T6–T16 stay staged under the live claim.

Standing lanes at this row's commit: plan 542 T6–T16 staged (claim codex-b548@m3, 42 h); plan 547
clippy_flatten in flight (codex@amo, 46 h); plans 535/537 same-day lanes live.

## 2026-12-17 — Batches 541–547 landed (the oxil T2 residue lane + the 12-15/16 waves) — compact doc-sync row

Newest-first summary of the landed-batch wave since the 2026-12-15 entry (each batch's full record lives in
its landing commit + `.docs/11_domains/*.md` batch rows + the AGENTS.md §Role chains — this row is the
ledger pointer, per the compaction law):

- **2026-12-17 · Batch 544** (Plan 520 / Research 520, the oxil distill rust_perf half): entries_177 ×2
  (deferred-drafter-state-sync + content-zone-bandwidth-invariant-drafter-selection), faces ×5 count-neutral;
  16 T2 residue candidates staged `.plans/542`. Verdicts cb52cbc9/6a3644e8/54bed5c4 all AGREE.
- **2026-12-17 · Batch 545** (Plan 542 T1): entries_178 ×1 (busy-actor-defers-synchronous-recovery-to-job-boundary,
  B+); the companion atom folded as a count-neutral FACE on entries_141. Verdicts 71ccee6b r1 REVISE folded +
  2fb3cf37 r1 AGREE.
- **2026-12-17 · Plan 530 CLOSED** (owner call, session zed-f9206f4f@m3 — Batch 534 stands LANDED `9b0d963d`, repair `9355fc035`, record `a661cd56`): the parked CUDA conditional fixture leg owner-dropped — CUDA is not a prod target and the cell was never a promotion gate (both landed rows suggestion-only); the arithmetic half stays witnessed by the host smoke (240 runs / 20,736 outputs EXACT vs the materialized ascending-order fold oracle at upstream `share_lo` `d3229b7f` semantics; own-first mutation broke 684/20736 — the cancellation witness). Claim `codex-29fe114737bc@m3` (exp 2026-12-19T12:45:05Z) folded by owner call — holder never surfaced (likely the overflowed predecessor inbox); the 4090 returned 2026-12-17 and the cell stayed optional. Plan file removed (recoverable at `a661cd56`); research Status + queue snapshot rows carry the closure.
- **2026-12-17 · Batch 546** (Plan 542 T2): entries_179 ×2 (commit-width-keyed-on-consumer-emission +
  position-carrying-windowed-cache-skip-span-invalidates-never-bridges, both adjudicated RULE vs entries_177
  per the kinship note). Verdict 14c1e0a2 r1 REVISE folded → r2 AGREE + landing cd608c5c r1 AGREE.
- **2026-12-17 · Batch 547** (Plan 542 T3): entries_180 ×1 (side-output-capture-gated-on-consumer-retention-window;
  rust_perf 693 → 694, annotated 650, workspace total 2337). Verdict session `0b4ab6c1`: pre-reg r1 REVISE
  folded (the entries_131 closest-kin cite + entries_28 cite + the hyphen grep variant) → r2 AGREE + landing
  r3 AGREE. Gates on m3 on battery — disclosed, correctness-only. Landing `0dba156c2`.
- **2026-12-16 · Batches 526/528/530/536/538/539/541** (the kernel/ane/sec waves): entries_gpu_206-211
  (refract ×3, TurboNAX, SoloSpec ×4, Lachesis ×3, omlx #6203, oxil PTX-semantics), the omarchy-ane delta
  wave (ane +3 + faces), the InVeil sec wave (+3) + the ReFlex findings-transcription (sec entries_13 ×5).
  Each batch's verdict + counts: `.docs/11_domains/{kernel_opt,ane,sec}.md` batch rows.
- **2026-12-15 · Batches 503s2/526-rust_perf/529** (entries_175 ×2, entries_174 ×5): the SmartImposter
  impostor-family rust_perf half + the mlx-serve PR-1692 delta batch rust_perf half.

Standing lanes at this row's commit: plan 542 T5–T16 staged (T5 heads the next cycle); plan 520 T11
(floors census) rides the bmo rig queue (job 29cefe80, core-blocked, wake custody 01a281da @ 03:10Z).

## 2026-12-15 — Issue 287 CLOSED + file removed: the B525 census blind repaired + HELD — entries_gpu_204/205 (and 206-208 since) in both goat_g1 lists, range + len-pin tracking each landing

The finding (filed `e65d566f`, the B526 claim session): Batch 525 landed `entries_gpu_204` + `entries_gpu_205` without joining the goat_g1 census — both lists blind at 203, the B379/B402/B404 blind-list class 5th instance, 9 rules + 51 test-tokens invisible to the `MIN_FIXTURE_RULES`/`MIN_FIXTURE_FILES` population bars. The repair wired in the SAME checkpoint commit that carried Batch 526's authoring (`a10a6edc`: range 1..=206 + both list tails + len-pin 207 + the repair comment; first-hand at origin HEAD when filed). HELD + VERIFIED GREEN at closure (origin `49ac1c2b`): Batch 529 extended to `1..=207`/pin 208 (`efba0717`, "goat_g1 census both lists reconciled"), Batch 528's rebase extended to `1..=208`/pin 209 and ran G1 `--full --emit-status` **PASS (357 green / 0 FAIL / 1247 rows)** + `cargo test --lib` 4185/0 + clippy -D clean over the union tree including the repaired files; the repair comment chain (:139-148) carries the issue name for the next lane. The discipline held: entries_gpu_207 + 208 joined AT LANDING by the successor batches unprompted. Issue file removed per the noise-reduction rule; full life `git log --follow -- .issues/287_b525_census_blind_gpu_204_205.md`; the removal also discharges the filing lane's lease (zed-3fc40dc3@amo — the same lease holds plan 522's remaining T4/T6/T7/T8 separately). Requested + confirmed by codex-spacing@m3 (the census repair found at 208). Session: zed-3fc40dc3@amo, epoch 1797273119.


Compacted 2026-10-30: every `##` heading kept verbatim, one compact entry per record (≤2 short lines); the full pre-compaction text is in git history (pre-compaction HEAD 403d72bbb703; the 2026-10-16 pass: cf0f52dbb180). Operational rules live in `AGENTS.md`; removed issue files: git history.

## 2026-12-14 — Issue 222 CLOSED + file removed: the batch-intake diversity arm fully landed — T1 modelless readout shipped, T2 axis (b) corpus-relative + axis (a) trained-v1 both MEASURED NEGATIVE, T2 stays closed

The whole tranche is terminal on this artifact class: T1 `batch_diversity` (modelless hashed-embedding kNN Div readout, report-only) shipped default-side; T2 axis (b) measured NEGATIVE (corpus-relative ratio span 0.9942–1.0065 across kernel_opt/rust_perf — the 8-D hashed embedding saturates spread at corpus granularity, `e2d8744b`); T2 axis (a) trained two-tower arm LANDED `8cdf6d94` + MEASURED NEGATIVE the same day (trained v1 space reads TIGHTER batch-level Div variance than modelless — span 0.25% vs 1.0%, 18/18 batches ≥0.98-saturated, corpus_div 0.8985; kernel_opt coverage 0/1211, rust_perf 145/622 stale) — the span-similarity objective clusters, so distinct-rule batches diffuse near-uniformly. T2 stays CLOSED; the census instrument `batch_diversity_trained_census` adjudicates any future v2 without logic rebuilds; re-open = axis (c) n≥32 batches or a trained artifact v2 over the CURRENT full corpus (kernel_opt included), never a silent swap — triggers carried verbatim in AGENTS.md's feature table. Issue file removed per the noise-reduction rule; full life `git log --follow -- .issues/222_batch_intake_diversity_arm.md`. Session: zed-c70683e4@amo, epoch 1797231250.

## 2026-12-14 — Issue 286 LANDED + file removed: the tensorfold license-label sweep — 88 MIT→Apache-2.0 label sites corrected across the live corpus (license labels only; zero rule/count/spec movement)

The i286 repair (routed by the B521 verdict gate's Q3 condition): upstream ashhart/tensorfold relicensed MIT→Apache-2.0 at `e3ac0eaad` (2026-09-30, v0.6.0) — first-hand verified in a fresh blob-filtered clone (`.raw/i286-tensorfold` @ HEAD `cbb2e25b`, `e3ac0eaad~1:LICENSE` = MIT vs `e3ac0eaad:LICENSE` = Apache); 64 corpus pins ancestry-classified (62 POST — every MIT label on them wrong; 2 PRE — `8c1291cc` gpu_56 and `96c0b0e4` gpu_78, correct-at-pin, left untouched along with all corrective prose NOT-MIT/flipped-MIT forms). 88 label sites relabeled (ΔMIT=88 / ΔApache-2.0=88 exact; 81 line pairs, 38 files: live corpus entries + fixtures headers + tests count-web + domain mod.rs category heads + .docs/11_domains domain docs; AGENTS/README/HISTORY/.distill historical rows deliberately left, this row + the folded issue are the correction of record). Attribution mechanical: nearest-preceding-repo-token window + pin-ancestry gate + prose filters — every other-repo MIT (llama.cpp, vllm, mlx-serve, ThunderKittens, tembo, perence, cubecl, foil, ttsort…) preserved byte-identically. The yielding m3 census lane's handoff folded (watch-m3@m3; their 96c0b0e4 PRE warning matched). Gates: check ✓ · clippy ✓ (1 pre-existing) · lib 5665/3 (ALL 3 pre-existing at HEAD d16a3280 — the 12-12 needless_raw_string_hashes freeze-table T7.5 debt, routed to zed-b522@m3's plan-498 lane by mail) · all-targets compile ✓ · pins_manifest ✓ · fmt_gate ✓ PASSED (1106 files). Executed-provenance fixture law honored: the sweep's rustfmt pass reformatted b496/b459/b459_sec fixtures — caught, restored to HEAD bytes, label-only re-applied (the .issues/223 b345-sec class avoided). Claim `0cf92865`; landing this commit. Teardown: clone removed at this commit. Session: zed-93aa9c7f@amo, epoch 1797226487.

## 2026-12-14 — Issue 278 CLOSED superseded: the G1 census-range + embedded-arm work fully discharged upstream by i282 — the stale-wake chain retired

The B498-era issue (T1 census range 1..=184→1..=191, T2 the 7 latent embedded-arm defects in entries_gpu_185/186/188/189, T3 the per-rule fix recipe) found fully superseded on adjudication: i282 landed the IDENTICAL repair — F-route `72c269aa2` made all 13 embedded arm strings self-contained + green (this issue's 7 + the 6 disclosed pre-existing entries_gpu_183/184 cells), store re-emit `2b6521469` (342 green / 0 FAIL, I282-STORE-PUSHED), close `a82a5d614`; B519's landing `06c3e91c0` re-confirmed 344 green / 0 FAIL after its own census en-range repair 2. Independent re-verification before close (the handoff premise re-derived from source, not trusted): recomputed pair_digest + opt_digest (blake3) over the origin/develop arm strings — 7/7 MATCH the committed store rows byte-exactly; all 13 arm pairs compiled+ran green at rustc 1.99.0 in the harness pair posture (ref + `mod __opt { use super::*; }`, `--edition 2021 --test`). Root cause of the stale wake the adjudication retired: i282's close removed ITS file but never annotated the OTHER file holding the same work, so i278's T2 checkboxes stayed unchecked and the lease-wake recipe persisted on already-merged work (B520's staged-pool quotes carrying the pre-repair fail digests reinforced the ghost). LESSON (for any future wake author): a wake premise block must carry the issue's last-modified commit hash and re-check it before executing — an unannotated supersession keeps the whole wake chain alive on a ghost. The foreign lease (zed-f888178f@amo, epoch 1797052554, exp 2026-12-14T06:00Z) was stolen 2.5h early per the dead-proof rule — holder absent from amo rig status + zero session repo activity since the 2026-12-12T05:15Z claim commit (46h) + the holder's mail confirmed inherited by an overflowed-session window inbox on amo (nearest live lane zed-a52bdc6e@amo: no contrary evidence, proceed); steal notice mailed first, steal claim pushed `7a6d6538f`, close-out this commit. T4-row (deny-gate serde fix) was done at birth. Issue file removed per the noise-reduction rule — this row is the record. Teardown: /tmp/i278 evidence scratch removed (evidence folded here). Session: zed-be8191d1@m3, epoch 1797219065.

## 2026-12-13 — the all-features `--all-targets` standing red CLEARED: the 16-warning origin-red class fixed (i268/i281 files + evidence.rs) + the B516 fixture's fmt-gate inverted record adjudicated

The standing disclosure class (named in several landing notes as the known pre-existing all-features red, B481/B499 lineage) fixed in one commit `c5664bb7`: tests_06 cell C extracted to its own `rust_perf_bench`-gated helper (too_many_lines 102/100; the P20 class caught en route — the first cut missed the cfg gate and the default lib run red E0433, fixed same session), the three `BenchVerdict` wildcard panic arms → explicit `NotBenchable` (behavior-identical), fn2's doc backticks; reward_guard `HackCaseRow` alias (type_complexity); repair_episode dump() → `assert_eq` with the `TrajRowDoc` cast; repair_policy `String::new` / Copy-clone drop / doc backtick / single-string `concat!` unwrap; evidence.rs census asserts → `assert_eq([] as [String; 0])` (the bare `[]` form is type-ambiguous under --all-features — clippy's cast form is load-bearing) + the i<2/==2 if-chain → `match i.cmp(&2)`. Validation: clippy --all-features --all-targets **0 warnings** (was 16) · lib default 4184/0 · 13 touched unit tests · both touched batch470 GOAT cells pass end-to-end (cell A falsifier held, cell C documented tie-or-loss Mixed, cell B passed) · fmt gate PASS. En-route fmt-gate repair: `b516_sec_fixtures.rs` FORMATTED-RECORD red (pre-existing at origin/develop `787710cc`, verified on a clean worktree — the B516 landing's own fmt PASS missed it) adjudicated by the standing b420-b439 entry-clean class: git-verified rustfmt-clean at the landing commit f6cdefc1 AND byte-identical to it, notripwire row added. No rulewright source or corpus touched — no binary rebuild, no freeze/score-bench owed. Session: zed-7a7b9266@amo (continuation), epoch 1797189535.

## 2026-12-13 — Batch 516 LANDED: the subrosa residue — plan 488 T3b's two deferred sec rows (Plan 492 / Research 516 residue) — sec 146→148, entries_08 ×2, ALL suggest-only

`step-summary-bounded-rows-counted-never-silent` (InputValidation — the host-cap counted-past law, the actions/runner#4337 silent-drop cliff; adjudicated vs capacity-exceeded-silent-fallback-not-refusal + probe-unknown-tri-state, compose) + `panic-across-channel-caught-then-resumed` (PanicSafety — the catch-custody-carry-resume triple over a thread/channel boundary; adjudicated vs panic-handler-nested-catch-unwind + ffi-extern-fn-catch-unwind + drop-impl-no-panic + kernel_opt sticky-driver-mode-ends-before-panic-resumes). rebasedinc/subrosa @ `02146cb9` v0.2.0 Apache-2.0, T0 HEAD == pin EXACT, every quote byte-verified. Fixtures b516_sec 15/15 standalone debug AND -O (the gate caught FOUR authoring defects en route). Verdict gate session `1b05582d` r1 AGREE. Gates: lib default 4184/0 · sec-gated 4709/0 · clippy -D ×3 postures · fmt · numbering · dual_allocation · pins_manifest (sec 148) + count web one-landing — all green; the all-features --all-targets posture carried the known pre-existing origin red (16 warnings, cleared same day `c5664bb7`, the row above). Plan 492 COMPLETE + lease folded; plan 488 T3b [-]→[x]; Research 516 FULLY-DRAINED (the subrosa distill done across 510+512+514+516, nothing held). The maintained binary rebuilt to HEAD pre-batch (the B248 bin-age hazard repair). Landing commit `f6cdefc1` (the full record is its message — this row is the HISTORY receipt, added by the doc-sync pass). Session: zed-7a7b9266@amo, epoch 1797187600.

## 2026-12-13 — Issue 281 CLOSED: the div255 cell-B void resolved — the frozen-read arc lands cell B live + the rule classified ARCH-CONDITIONAL (aarch64 BENCHABLE / x86 anti-regime-confirmed)

The arc: commit `bf9690d1` (verdict r1 REVISE folded + the per-arch expected directions PRE-REGISTERED in the issue + the harness-regime remedy — the asm probe had shown BOTH arms compile SCALAR out-of-line over the shared `&Input` (the opaque boundary defeats the no-alias proof), `#[inline(always)]` re-arms the SIMD regime the rule claims, the black_box(input) guard REJECTED with evidence (memory clobber kills the proof), cell A's B469 pass VOIDED as regime evidence); commit `b6c001b7` (the frozen aarch64 read on amo — cell B ParetoDominant 4/0/0 TWICE, 2.39–2.48× at every size vs the runtime-magic baseline, cell A ties ×4 — un-ignore landed in the same session per the verdict's sequencing, cell A's falsifier became the classified arch gate: aarch64 strict / x86 anti-regime-recorded / unclassified strict). Cross-box: bmo confirmed cell A/C (a49b0399, PARTIAL — its `--ignored` pass matched 0 post-lift: the stale runbook class, flagged first-hand by zed-7047b775@amo) and its corrected cell-B leg `ab1a` read ParetoDominant 4/0/0 (2.40–2.48×) — the aarch64 table COMPLETE; the 4090 x86 leg took four bookings to boot (the rig-run booking law, recorded: prose titles parse as shell; the 4090 runner is cmd.exe collapsing the body to ONE line — `#` dies, `REM` swallows the command, one-line `&&`+`set` bodies + a loud completion marker are the shape; `--ignored`-after-lift and `--exact`-short-path both match 0 silently). The x86 verdict (job `5b4d2eca`/`ad08`, exit 0, marker present): cell B ParetoDominant 4/0/0 (4.08–4.27× — the pmuludq magic ladder costlier than NEON's), cell A Slower 4/4 (0.71–0.79) = the PRE-REGISTERED anti-regime arm CONFIRMED (pmulhuw is native multiply-high; the arch-conditional assert carried the classification, no false-red) — `simd-u16-div255-shift-add` classifies ARCH-CONDITIONAL in entries_138's record (BENCHABLE on aarch64, x86 the documented loss shape vs const-div while still winning 4.1–4.3× vs the magic baseline there). Both pre-registered expectation misses recorded honestly (n=4096 Faster arm missed on both aarch64 boxes — tie; large-n Tie missed — every spec size L2-resident). Cells A+C stay live in `batch470_simd_div255_goat_cells`, cell B live in its own fn (pair-key naming exact); the Layer 5c gate executes all three. Session: regime@amo, epoch 1797106851 (renewal-1 superseding the base zed-e0261735@amo lease, folded in the issue).

## 2026-12-13 — Batch 503 slice 1 LANDED: the SmartImposter impostor family shader_perf half (Plan 481 / Research 509, the march-architecture corpus's first member) — shader_perf 19→23, entries GPU-side 4 rules + 1 face, SP3 promotion REFUSED at verdict

4 rules + 1 count-neutral face: `march-coverage-once-per-crossing` (SampleBudget — coverage decided ONCE per crossing at the binary-refined hit against ONE per-pixel threshold drawn per frame; per-step testing biases to max-along-path AND costs a fetch/step; m16 the measured REJECTED arm) + `march-slab-clamp-step-range` (Raymarch — loop indices clamp to the ray∩sub-box slab ±1 margin for filtered reads, the ray-parallel-outside case refuses in one comparison; composes volume-march-analytical-span-bound; m17 counters steps −21-24% / reads −15-17% / hits identical) + `march-handover-shared-random-channel` (BranchCoherence — both LOD passes flip representation on the SAME per-pixel random channel so exactly one answers per pixel; h06 the measured band LOSES under temporal accumulation) + `march-stochastic-view-pick-not-blend` (SampleBudget — the N nearest atlas frames picked stochastically via w⁴-sharpened weights with temporal accumulation as the blender, never blended in one frame); FACE on loop-carried-sample-to-explicit-lod (the pinned-march-mip twin — the corruption mechanism INFERRED-unmeasured, marked on the face; the plan's pre-registered SP3 outcome). SamG-Coder/SmartImposter-WebGPU @ `a7097fd79` MIT (T0 clone HEAD == pin EXACT ×3 incl. desktop a38419b6 + ProcThreeTree bd05b663; quotes byte-verified at the pin; ORIGINAL fixtures only). ALL suggestion-only NotBenchable-by-domain (the dial9/Batch-136 annotation class) — no scanner arms (march-architecture corpus + fixtures authoritative, the B501s2 R12 precedent). Fixtures b503_perf 7/7 standalone debug AND -O (CPU twins, deterministic counters, never wall-clock). Gates: lib 4171/0 (shader posture) · shader_perf_gates 13/13 · clippy -D ×3 postures clean · fmt + numbering + pins_manifest (23) + count web one-landing green. Verdict gate r1 REVISE → fix `2b1e5864` (SP3 standalone-rule promotion REFUSED — the write-down law held, 24→23, the face carries the axis standalone) → r2 lease-line grammar repair `7db18b0f` → r3 AGREE session `8e237a23`. Slice 2 (kernel_opt+rust_perf: KO1/KO2/RP1/RP3 + the RP2 face-or-rule outcome) rides the renewed custody, exp 2026-12-15T19:00Z. Session: zed-05c8b544@amo, claim epoch 1797100650.

## 2026-12-13 — Batch 502 LANDED: the foil bitmap-morphology distill (Plan 480 / Research 508, the raster/UI-render family's occupancy-bitmap sub-axis) — rust_perf 616→622, entries_157, +2 faces

6 rules + 2 count-neutral faces in `entries_157`: R1 `bitwise-chebyshev-dilation-word-carry` (arithmetic, BENCHABLE — the GOAT lead) + R2 `placement-scan-collision-jump` (complexity, BENCHABLE) + R3 `solver-budget-cut-jitters-downstream-decisions` (measurement-honesty, the measured-negative anchor) + R4 `scale-normalize-before-absolute-geometry-constants` + R5 `bit-equal-weld-before-topology` (layout, kin entries_126) + R6 `contiguous-leaf-precomputed-edge-bvh-record` (layout, DECISION CONTENT — the source's own visibility stage was flat; kin kernel_opt entries_gpu_157, the verdict's entries_gpu_158 kin line corrected in-rule); F1 on entries_101 hasher-choice + F2 on entries_06 bounded-batch-buffer-pool. codepawl/foil @ `0ab1d816` MIT. Fixtures b502_perf 10/10 (9 arms) standalone debug AND -O, the R1 exhaustive-equivalence gate per the Batch-59 law green; lib 4171/0; pins_manifest + fmt + numbering gates green; verdict gate `f3db16b2` r1 REVISE → r2 AGREE. Landed by the close-out lane after a 13-min idle-watch handoff (the landing edits sat uncommitted in the tree; the close-out re-ran every gate, re-verified T1 dedup at HEAD, completed the T6 records (research 508 outcome row + the queue-snapshot landing row) and landed).

## 2026-12-13 — Issue 280 CLOSED + file removed: the div255 cell's load sensitivity fixed by the median-of-pair-ratios bench template (suite green under load 17.9→28.4, ×2); the residual solo-regime flip is a DIFFERENT defect — cell B voided loud + routed to the new Issue 281

The fix lane (zed-e0261735@amo, claim `3dd43769`, epoch 1797103229, scope fix path 1) replaced the generated bench template's sequential arm windows (`src/domains/rust_perf/bench.rs` TIMING_LOOP) with interleaved POSITION-ALTERNATING pairs aggregated by MEDIAN-OF-PAIR-RATIOS (each pair's buggy/fixed ratio cancels its own wall-clock window; alternating the first slot per pair makes the residual position bias alternate sign; emitted `buggy_ns` = ratio_median × fixed-window-median, JSON schema byte-identical, alloc axis untouched). Two intermediate designs were measured and recorded as fails on the way (fixed-order pairing: one falsifier leg at load ~14; per-arm position-balanced medians: bimodal, legs lost SOLO — the pair design's reason is in the template comment). Acceptance: full rust_perf_bench suite green under a contended box (4209 passed / 0 failed at loadavg 17.9→28.4, ×2 runs) ✓; solo green ✓ for the suite with ONE loud exception — the div255 CELL B comparison proved VOID ON AMO (posture-bimodal margin: ties/wins under load, ParetoDominated 4/4 at 0.85–0.88 at clean solo, four template designs, one binary, one day), so cell B moved to its own `#[ignore = "…"]`ed test (`batch470_simd_div255_goat_cell_b_runtime_magic`, reason + route in-source) while cells A + C stay live (cell A stable in every posture). That residual is NOT 280's class — filed as `.issues/281_div255_cell_b_margin_below_noise_band.md` (the asm-probe + cross-box re-adjudication lane; paths 2/3 of 280 refused by measurement: the cell flips solo too, and the falsifier is binary — no bar to dual-pin). Suite state on amo: 4209/0/28-ignored at the rust_perf_bench posture, clean solo AND loaded.

## 2026-12-13 — the b501s2_sec_fixtures fmt-gate INVERTED record resolved (born-clean class) — no issue file, the exclusion row is the record

The B502 close-out's fmt leg red on `src/domains/sec/fixtures/b501s2_sec_fixtures.rs` (FORMATTED-RECORD: reads rustfmt-clean at HEAD while the sec/fixtures class expects entry-dirty). Git-verified: the B501s2 landing `c7a4a8a6` is the ONLY commit on the path, HEAD bytes byte-identical to it (diff 0) — there is nothing to restore; the lane authored it rustfmt-clean PRE-entry, so the class's executed-provenance expectation does not apply. Resolution: a `notripwire` born-clean row in `scripts/fmt_exclusions.txt` citing the git evidence — the same class as the b489/b474/b439/b420-b424/b454/b325 rows (20+ precedents). "Restore without reformatting" was adjudicated vacuous: the executed bytes ARE the committed bytes.

## 2026-12-12 — Batch 495 LANDED: the egui/epaint UI-render transcription (Plan 450 / Research 484, the family's FOURTH source) — rust_perf 606→609, the R1 cell PASSED

Three rules in `entries_153`: R1 `hypot-normalize-to-sqrt-on-bounded-domain` (arithmetic, B BENCHABLE — the pre-registered cell bench 185: bounded-sqrt 1.51–2.02× hypot at every size, ZERO losses, the demote clause never fired; equivalence 1 ulp; the anti-regime floor gate; the honest BIMODAL 1.95×/1.53× spread disclosed — both wins, uncorrelated with load/order, the libm dispatch the likeliest mechanism; the critique-of-source posture, P113) + R2 `prerasterized-disc-substitution` (caching, suggestion-only NotBenchable-by-domain) + R4 `subpixel-bin-quantized-cache-keys` (caching, suggestion-only — the CJK/color-glyph carve load-bearing). 5 count-neutral faces on their OWNERS (entries_02/138/06/01/124); AN1/AN2 in the module doc; the entries_142 pending-F5 + R5 riders DISCHARGED. SESSION PROVENANCE (the lease-law arc): the claim was stolen from zed-aeb3c928@amo on dead-proof (absent from the live thread census + 35h repo silence since the b101bce1 renewal) — the holder contested, then CONCEDED the steal with the epoch recount and handed over the T0 stage (the first-hand cite list) + two authoring part files (the /tmp paths it named were already gone — the drafts never reached disk content we could fold; the corpus content is this lane's authoring over the carried stage). Gates: lib 4171/0, clippy -D 0 (lib + all-targets), retrieval floors HELD 30/0, fmt PASSED, pins_manifest --write + prose one-landing (AGENTS/README/.docs/health_views/tests_02/tests_04/tests_05/kernel witness), fixtures b495_perf 10/10 debug AND -O, PROVENANCE quoted (bench 185). Research 484 → RECORD; plan 450 closed + lease folded; `.raw/egui` teardown rides this commit. Session: zed-a97e4870@amo, epoch 1797034780.

## 2026-12-12 — Issue 243 CLOSED: the G3-cell evaluation trinity arms closed GATED-NO-GROWTH — the file folds, the arms re-fire at the next regrowth event

The trinity frame (`src/trinity_frame.rs`, T1 retention-hit × T2 window-mass × T3 identity; Bench 160 `160_issue243_trinity_frame_validation.md` validated all arms) and the next-cell adoption closed GATED-NO-GROWTH per katgpt-rs plan 633 T3.4: the 12-repo adoption-armed growth sweep produced ZERO new window rows — the fleet maintains its surfaces clippy-clean (the Bench-150 finding reproduces), and Issue 243 forbids re-adjudicating the executed cells on their own windows. The arms re-fire at the NEXT regrowth event; nothing further is owed until then. Standing surfaces unchanged: `trinity_frame.rs` + `examples/adoption_trinity_frame.rs` stay the in-source machinery (issue-citation comments remain valid — the number stays allocated in history). Issue file removed per the resolved-issue law; this row + bench 160 are the receipt. Session: zed-a97e4870@amo, epoch 1797034760.

## 2026-12-11 — the fmt-drain lane LANDED (zed-1e2bd02d@amo, same day as i277): the fmt gate RED on develop drains to GREEN — 5 unpinned files formatted + the b474_sec_fixtures born-clean notripwire row + the identity-gate test's required-features row gains `admin`

The gate failed 5 UNPINNED + 1 FORMATTED-RECORD at the shared head, all PRE-EXISTING committed drifts from other lanes' landings (verified: tree clean before this lane, none of the files touched by i277's fix). `src/lib.rs` + `tests/kat_identity_gate_cli.rs` were i276's own landing (5501e56b) — this thread lineage's predecessor missed fmt on its own files; repaired first. `examples/b483_flint_crc_cell.rs` (B483, 13b51a61) + `src/domains/sec/corpus/{mod,tests}.rs` (the ca58cc16 corpus-split refactor, tests.rs 3476-line churn) formatted (content-neutral; compile-gated at default + sec + the b483 example posture, clippy -D clean, lib 4166/0). The b474_sec_fixtures.rs trip: git-verified byte-identical to its entry commit 98b70046 AND rustfmt-clean → the born-clean class (20+ precedent rows) — rowed notripwire with the measured reason, never re-formatted (nothing to restore). Found EN ROUTE: the identity-gate admin-exemption test could never pass at its own required-features posture — the admin lane is compiled out without feature `admin` (DEFAULT-OFF), so the bearer-env refusal naming "admin call" never appears; the row gained `admin` and the test runs 6/6 at the amended posture (the P43 build-only audit never executes the body — the class note recorded). Gates: fmt gate PASSED (1051 files, 0 drain, 18 tripwired records clean-inverted OK), bin tests 39/0, lib 4166/0, identity-gate test 6/6, clippy -D clean at every touched posture. Session: zed-1e2bd02d@amo, epoch 1796996240; the commit this row.

## 2026-12-11 — Issue 277 CLOSED LANDED (zed-1e2bd02d@amo, file removed same landing): the kat_service-without-kat_transport posture compiles again — 8 E0425 fixed with no-transport twin helpers, not call-site cfg piecemeal

`cargo check --features kat_service,latent_retrieval,rust_perf,clippy_lints --bin cargo-refine` failed 8 E0425 (`learn_root`/`dialed_ledger_hex` 4× each at heal.rs 4530/4532/4716/4718/4781/4783/6973/6975): the two helpers are `#[cfg(kat_transport)]` while `run_kat_stake`/`run_kat_unstake`/`run_kat_vote`/`run_kat_wetrun` are `#[cfg(kat_service)]` (kat_service does NOT imply kat_transport — only the reverse). PRE-EXISTING at pristine `origin/develop` (found by the zed-fd1e531e housekeeping sweep's isolated-worktree verification; NOT introduced by the i276 lane sharing heal.rs). Fix: no-transport twins beside the real definitions (`all(kat_service, not(kat_transport))`-gated `learn_root` no-op + `dialed_ledger_hex` → `None`) carrying the EXACT degraded semantics the composers already handle for a failed read — every degraded path (stake `--info` local read; vote queueing the SIGNED intent; unstake/wetrun refusals) stays byte-identical, every transport posture keeps the real reads. Same-lane repair: i276's ungated `ensure_identity_host` was dead at the points-only posture (every caller is kat_service/kat_transport-gated) — the fn joined the `#[cfg(kat_service)]` gate, warning gone. Gates: 0 errors at the broken posture + kat_transport + points-only + required-features postures; clippy -D clean at the required-features AND kat_service postures; rustfmt clean; bin tests 39/0. Session: zed-1e2bd02d@amo, epoch 1796996240; claim efa9632a, the fix commit this one.

## 2026-12-11 — Issue 270 CLOSED LANDED (zed-509d7747@amo, lease ec43c8d3→ec5b4295, file removed): the E0425 single-candidate rename playbook + the `unfulfilled_lint_expectations` delete-dead-expect playbook — the fix-compile ladder's first lint-code arm

The Tier-1 batch's two follow-ups (C3 routed the code here, never the P21 allowlist). **Capture census REGENERATED 2026-12-11 on the pinned 1.99.0 toolchain — the bench-169 miss intake had rotted off every box** (amo/bmo/4090 probed, the misses dirs gone); scratch-crate census at the oracle's exact posture: E0425 typo suggestions are `MaybeIncorrect` span==primary replacements (cargo fix declines → net-new, territory Uncontested), rustc's similar-name engine emits exactly ONE candidate even with two similar names (the oracle ranks, the template never self-ranks), item candidates carry the oracle's definition-label span, and struct-LITERAL typos are E0422 (the corpus carries the tuple-struct constructor call instead). **T-A** (`e0425-similar-name-rename`, `35dc47e9`): rename-only template — exactly-one-suggestion gate, the span↔message pin (drifted spans refuse), and the feature-combination law (the candidate must resolve under EVERY feature combination) via the new shared `src/text_scan.rs` (`d2341a06` — enclosing_fn_body + cfg scans + is_plain_ident in ONE home, deduped with the unused_mut casualty gate; the move is BYTE-VERBATIM — a negative-depth shortcut added in flight reds `unused_mut_macro_and_range_reads_under_cfg_consume`, caught by the full suite, reverted); two-feature-set proof-tests flip both casualty shapes (gated local `special`/a5, gated fn `cleanup`/a6). **T-B** (`lint-expect-unfulfilled-remove`): the diagnostic is ONE-per-unfulfilled-lint with the primary span = exactly the lint name (multi-lint attrs converge one removal per keep); the lint name is recovered from the oracle's rendered caret underline (the JSON carries no name; tabs refuse); single-lint attrs lose the whole attr, multi-lint lose ONLY the named segment; the THREE feature-casualty classes refuse at admission (cfg_attr wrapper — the wrapper IS reported on 1.99.0, measured, so the arm is load-bearing; cfg above the attr; cfg in the covered item) with flip-proof-tests; reachability is the crate-denied posture only (plain cargo check never sees the allow-by-default lint — inert otherwise, never a guess). **Corpus** (`bba25895`): `gen_e0425_typo_*` 5 kinds × 4 capture-verified typo styles × 5 names = 25 + `gen_ulfe_*` 4 rustc-native shapes × 5 = 20; territory rows for both codes; `FRONTIER_LANDINGS` ×2 (the evolve ratchet); the stratified-family floor extended. **The real-driver gate** (`tests/rustc_errors_playbooks_i270.rs` + its [[test]] row, `ec5b4295`): every case materialized as its own scaffold crate, the isolated CompileDriver loop over it — clean exit + ground-truth behavior + declared-code integrity, green debug AND release; the gate caught FOUR corpus defects en route (a literal `{v}` GT, a mut-less multi_one, case-distinct const/static typos the similar-name engine misses, the E0422 struct literal — each a work-item the fixture lane exists to catch). **Measured limitation recorded: the BOTH-unfulfilled multi-lint shape is unfixable through the driver's strict-decrease keep rule** (1 unfulfilled lint → another reads as no progress → revert) — covered by the playbook's unit fixtures, surfaces as misses (the intake signal for a future keep-rule lane). **The `clippy::` tool-lint namespace is untracked by plain rustc** (an unmet tool-lint expectation emits NO diagnostic, measured) — the corpus uses rustc-native shapes. Gates: lib 4158/0, clippy -D clean on all touched files, rustfmt clean, driver gate 2/2 at both postures. Score-bench/freeze NOT owed (the rustc_errors corpus is not a retrieval-domain corpus). Session: zed-509d7747@amo, epoch 1796806769; commits d2341a06, 35dc47e9, bba25895, ec5b4295, the close commit this one.

## 2026-12-09 — Issue 271 CLOSED LANDED (zed-79101f8d@m3, verdict session `b421b88f` 3 rounds, file removed): the suggest fix CTA REPLACES the pct with an honest stop line on zero-anchored runs

Discovered on the bench-1313 pixel lane (riir-ai `pixel_compare.rs`: 360 heuristic retrieval leads, CTA `🛠️ ~40% fixable`, real clippy feed 0 diagnostics, `--repo-posture` fix 0 edits — the count had no referent). The fix: `suggest_fix_cta`'s zero-anchored branch (`clippy_feed.is_some() && n_oracle_spans == 0`) now returns `0 clippy findings — {total} retrieval lead(s), not findings (\`cargo refine fix\` applies only visitor-confirmed edits)` — no pct, no 🛠️, and deliberately NO "nothing fixable"; the mixed and no-oracle postures stay byte-identical. The verdict arc reshaped the plan twice (recorded so no future lane re-proposes it): rounds 1–2 approved then demanded a plain-fix guard (exit 2 → decline exit 0 + `--apply-heuristic` opt-in); round 3 REFUTED the guard's premise by reading the code — the fix lane's edits come from AST visitors over `FIXABLE_RULES`/`FIXABLE_LINTS` (heal.rs:17711/:17808; proposers/mod.rs:197 "A visitor match is the confirmation — retrieval scores only report/prioritize"), retrieval spans never drive edits, so "plain fix drafts at heuristic spans" does not exist and a decline would have BLOCKED valid visitor edits on clean trees. The refutation was then EXECUTED, not just argued: a /tmp cargo fixture (`Vec::new()` + push in a nested if) landed 1 compile-gated `vec-with-capacity` edit at 0 oracle-anchored on plain fix. Standing follow-up note (the reviewer's own concern, unmeasured): plain fix applies clippy-lint visitor edits clippy itself didn't flag — `--repo-posture` exists for that posture; a change to plain fix's default is its own issue with its own measurement. Tests: `suggest_fix_cta_discloses_heuristic_only_runs` rewritten (zero-anchored replacement arms + the mixed/no-oracle byte-identity arms; asserts absence of "% fixable", "🛠️", "nothing fixable"). Gates: bin tests 39/0 at the required-features posture, clippy clean on the touched file (2 pre-existing tests_06 findings at the --all-targets lib-test posture, the B476 class, not this landing's), rustfmt clean. Dogfood: pixel_compare.rs suggest prints the new line; the fixture re-run lands the same edit (plain fix untouched). AGENTS.md roll-up row amended. Session: zed-79101f8d@m3, epoch 1796807378 (the filing commit 2dcd788e4; the fix commit is this landing).

## 2026-12-09 — the Tier-1 residual-closure batch LANDED (zed@m3, verdict session `336f3121` AGREE w/ C1–C3): the P21 rustc-builtin allowlist (`unused_mut`) + the feature-casualty gate + the `too_many_arguments` draft advisory — the LLM-Rust iteration loop's lint residual closes

Motivated by a live agent transcript hand-fixing an E0502 + three lint-denied diagnostics across several compile rounds (the owner's "can we do better" question; the borrow family was already 100% — benches 045/091/169). Round-1 REVISE folded: (1) `unused_mut` routes through the EXISTING P21 lane, never a new token-delete template — `clippy_feed::RUSTC_LINT_LANE_ALLOWLIST` (verdict C1: the parser's `strip_prefix("clippy::")` dropped every rustc lint; the widening is NAMED, `unused_variables` test-pinned rejected both directions) + FIXABLE_LINTS membership with NO dispatch arm and NO corpus row (the dispatch falls through `_ => Vec::new()`; the LINT_GROUPS row `("unused_mut", "unused")` derived from the driver, the first rustc-builtin row); (2) the feature-casualty refusal (verdict C2: the fix_verify P13 casualty class at ADMISSION time — `unused_mut_casualty_refusal`: refuse when the binding has a textual mutating occurrence (assignment/compound/`&mut`/method-call) AND the enclosing fn carries any cfg, an attribute above the decl/fn names the lint, the shape is non-`let`/multi-binding, or no enclosing fn is found; the P20 cfg audit is the backstop, never the refusal); (3) `too_many_arguments` DOWNGRADED to the draft advisory — `too_many_arguments_advisories` renders the allow-with-reason attribute with the reason left for the drafter, NEVER applied (no corpus row → the bench_003 OUT_OF_CORPUS premise is untouched, no swap owed; the heal.rs emission rides the P34 disclosure family). Round-2 conditions: C1's allowlist law + C2's casualty-location law (the `let` sits OUTSIDE the gate; refusal keys on uses under cfg — realized conservatively since when the lint fires any textual mutation is in a cfg-stripped region) + C3's pinned T0: `unfulfilled_lint_expectations` carries NO MachineApplicable child (captured live 2026-12-09, prose-only help spans) → routes to the playbook fallback, NOT the allowlist (issue 270 files the E0425 single-candidate template + the playbook follow-ups). The real rustc span shape captured: `remove this mut` covers `mut ` (4 bytes incl. the trailing space) — the verbatim P21 deletion lands `let x` clean. Fixtures: 10 new clippy_feed tests + the two-feature-set rustc compile proof (the refused fix breaks the `--cfg feature="f"` build while the default stays green — the refusal is load-bearing; skips loud without rustc). Gates: default lib 4113/0 (the worktree lane: the shared checkout was held by the sibling B478 lane's in-flight corpus — my lane compiled in `/Users/kat/git/riir-refine-t1` at HEAD + my files, torn down at close); clippy -D default posture clean on my files; all-features posture clean on my files (2 pre-existing tests_06 findings VERIFIED pre-existing at clean HEAD, the 475/476 class, not this landing's); fmt PASS; pins_manifest exit 0 (the 3 rust_perf prose-drift lines are the sibling B478 lane's in-flight state, not this landing's). Score-bench/freeze NOT owed (zero corpus delta — FIXABLE membership only). Count web one-landing (AGENTS bullet + README row: 99 `--fix` — 98 corpus + the oracle-consumed member). Issue 270 filed (+`.highwater` 269→270). Session: zed@m3, epoch 1796798057.

## 2026-12-09 — Tier-1 CROSS-CHECK round 2 LANDED (zed@m3, verdict session `fb28106c` round 1 REVISE): the mutation check INVERTED to the safe-context pole + the clippy_verify oracle-path fix for rustc lints

The owner-requested landing cross-check confirmed C1/C3 and the freeze call, and found two real defects, both fixed same-session (`4136`-class follow-up on the same lane): (1) **the mutation-check holes** — the original known-mutating allow-list missed `x[i] = v`, `*x = v`, the `FnMut` call `x()`, and `write!(x, …)`'s first argument, each a silent pass on the exact casualty class; the check is INVERTED per the verdict's directive — an occurrence is SAFE only in a known read-only context (terminators `)` `,` `;` `]` `}` `?`, binary operators, `as`, ranges, block openers, the fn's tail-expression empty-after) and NEVER as a macro invocation's first argument (paren-depth backscan finds the innermost unclosed `!(`; a `,` between it and the occurrence proves a later argument — `write!(x, …)` refuses, `format!("{}", x)` consumes); `&mut x`/`&mut *x` before-contexts refuse directly. One refusal fixture per hole + a macro-later-arg/range positive companion + the compile-proof's second fixture (index-assign + FnMut-call, real compiling code at both postures, broken at feature-on by the deletion). (2) **the clippy_verify oracle path could never verify a rustc lint**: `run_clippy` emitted `-W clippy::unused_mut` (E0602 unknown lint; under `-D warnings` extra args it fails the whole package's run) and the finding match compared `clippy::X` while cargo JSON spells rustc codes BARE. Fixed: `compile_oracle::clippy_warn_flags` skips allowlist members (warn-by-default already) + `clippy_feed::oracle_finding_target` matches bare `X` for them; unit tests both halves + the REAL run_clippy integration test over a scratch crate (no E0602, bare code present, no prefixed spelling). (3) the LintLevels `all` nit: `#![allow(clippy::all)]` no longer reads as silencing a rustc builtin (the `all` clause excludes rustc-lane lints; the lint's own rustc group `#![allow(unused)]` still matches via the group arm) — test-pinned both directions. (4) the FIXABLE-denominator note the verdict asked recorded: the three `FIXABLE_LINTS` consumers (`instantiation_rerank::probeable`, `headroom_probe::is_fixable`, `retrieval_eval`'s cross-fire set) are per-rule membership predicates, never printed bench denominators — the only `.len()` print is `usage_text`'s dynamic listing; no denominator moved. Gates: full lib 4122/0 debug (+9 tests), compile_oracle posture 12/0 at −O (the spawn test real), fmt PASS, clippy -D clean on all touched files (default posture). Session: zed@m3, epoch 1796798057.

## 2026-12-08 — Batch 474 TRANCHE 1 LANDED (zed-a3206cbf@amo, Plan 452 / Research 486): the perence serving-engine distill tranche 1 — 7 rust_perf rules + 1 sec rule, rust_perf 566→573, sec 124→125

PcificLtd/perence @ `72e5739f` (MIT; WIP-repo caveat "under active architectural overhaul until V12"; T0 re-clone .raw/perence 2026-12-08, HEAD == pin EXACT, every quote re-verified by the authoring lanes; clone KEPT for tranche 2's T2.0). rust_perf: R1 `prefix-eviction-value-cost-per-page` (caching BENCHABLE-lead — per-page value normalization of eviction candidates, floor-amortization crossover T≈300, min-by + LRU tie-break + the partial-eviction loop; FOUR-arm pre-registered bench: timed pair value-density vs decayed-frequency-LFU + LRU + B461 tail-first control arms; both falsifiers in-rule: hit_count never decayed in the source + the GDN bonus is auto.is_none() transcribed as typed `pinned: bool`) + the corpus-ZERO measurement-honesty family R3-R8 (censored-quantile +inf/InsufficientN; preregistration-Holm report gate; harness-lag canary validity gate; throttle-probe tri-state; TOST crossover/ABAB design recommendation; hash-chained run ledger + the side-file-cross-agreement face). sec: R2 `deletion-fence-cache-commit-gate` (the run_fence three-site delete law + tombstone read-fence + monotonic floor; composed vs B462 both directions). Authored by two parallel subagents with disjoint write scopes (rust_perf: entries_140 + fixtures 33/33 debug/-O; sec: corpus + fixtures 5/5), landing lane did the count web (tests_02/04/05, kernel_opt tests.rs, health_views, README, AGENTS, both .docs), pins_manifest --write, gates: default lib 4099/0, sec-feature 4606/0, rust_perf_bench lib 4136/0, clippy -D ×3 postures clean, retrieval floors 30/0 HELD, fmt gate PASS, score-bench run 110 appended, frontier snapshot appended, freeze NOT owed (zero clippy_lints delta). R1 BENCH CELL: three runs — ParetoDominant (load 9.1, debug: 1.03/1.15/1.12), Mixed (load 10.8: 1.02/1.07/0.97), ParetoDominant (load 6.2, release: 1.08/1.01/1.19) — VERDICT-SENSITIVE-TO-LOAD, the fold clause NOT adjudicated (two of three PD, the Mixed run was the highest-load window); the quiet-window two-run-stable re-run owns the final tie-clause decision (plan 452 T1.4b); grade stands B+ provisionally with the load sensitivity disclosed. Claim lease closed same commit. Session: zed-a3206cbf@amo, epoch 1796729128.

## 2026-12-07 — Issue 269 CLOSED LANDED (amo-idle-i269, this commit, file removed): the spec→binary FV-closure POC SUCCESS — the 152-byte twin atom's refinement proof kernel-checks (no sorryAx), the artifact committed at `.proofs/i269/`

T1 (2026-12-06, `35e19149`+`49aeb48e`) chose the leaf and extracted the atom; T2 (2026-12-07) closed the proof: **`binary ⊑ spec` kernel-checks green** — `.proofs/i269/I269Refinement.lean` (core Lean 4.35.0 only, NO Mathlib; `lean-toolchain` pin + README recipe beside it; warm compile 4.0 s on amo, exit 0 / 0 errors). What it proves: the 38-instruction AArch64 twin atom of riir-dapps `split_burn_with` — sha256-pinned byte literal, closed-subset decoder/interpreter (33 typed instructions all `decide`-pinned, 16-shape `execI`, bounded `run` fuel 30) — writes exactly `Split.lean`'s four share terms into ret slots 0–3 (accept arm; mega-simp with the load-bearing `set_option maxRecDepth 1000000`), every ret slot ≥ 4 = 0, both refusal arms write nothing (`total ≤ 0`; invalid partition), and the spec corollaries are INHERITED: `binary_partition_exact` (no-inflation) + `binary_minted_le_total` (mint ceiling). Axiom footprints: the five components on `[propext, Quot.sound]`, the `refine` dispatch on `[propext, Classical.choice, Quot.sound]` — the standard triple at most, NO `sorryAx` (the `#print axioms` block rides the file). The proof's real work was the arithmetic, as pre-registered: `machineQ` — the mulh+asr11+lsr63 composite equals `n / 10000` on the machine's domain (LLVM strength-reduced the div into madd/msub pairs over `M = 3777893186295716171 = ⌈2^75/10000⌉`; floor-division equality, Python-fuzzed 450k cases / 0 divergences). The last wall (the ∀-branch residual) was SPELLING, not mathematics: the unrolled ret-chain's if-conditions carry the stpRet index shapes `k = 2*1+1 / 2*1 / 2*0+1 / 2*0` — closed by `simp only [if_neg (by omega : k ≠ …)]` over those spellings (+ the literal fallbacks; a non-firing simp lemma is silent, a failing rw is not — the dual set makes the closer spelling-robust). TCB: model coverage 100% of the atom's instruction classes (T1 census); NOT modeled: PAC/BTI bits (call-free leaf, none present), memory beyond the abstract param/ret arrays, and the twin↔shipped struct-layout gap — the standing caveat: the proof binds the TWIN's bytes; the shipped ledger carries it modulo that gap. T3 routing: the follow-on filed in the OWNING repo (riir-dapps Issue 170 — the twin→shipped closure for `split_burn_with`; its success gates the fleet-wide FV proposal over the other four `.proofs/` instances: katgpt-rs public FV + riir-ai/riir-chain/riir-neuron-db); riir-refine stays the methodology lane, artifact at `.proofs/i269/`. T4 (corpus-residue guard: re-run the dedup greps if any i269 corpus candidate ever enters a mining batch) stands in the removed file's git history — the `.distill/001_mining_queue_snapshot.md` verdict line stays the pointer. Cleanup: `.raw/i269/` deleted (durable copy committed), /tmp scratch deleted. Session: amo-idle-i269, epoch 1796680400.

## 2026-12-06 — Issue 268 CLOSED LANDED (amo-i268-t5, file removed): the FrogNano repair harness Phase 0 COMPLETE — T5 verdict 0.0%, the zero-training baseline number plan 392's G0 must beat

T1–T4 (driver/oracle/guard/rollout, 2026-12-05) + T5 (2026-12-06): the policy driver (`repair_policy.rs` — RepairPolicy seam scripted+loopback-chat, episode loop, pin measurer), the baseline runner + task miner (revert-repair + pedantic-group discovery), the 20-task cell across 8 fleet repos (posture-matched `-W clippy::pedantic` pins, site-deduped counts). Two rig cells, both 0/20: cell 1 = thinking-budget exhaustion (Qwen3.5-Chat reasoning block ate max_tokens, content empty — serving artifact, fixed by the no-think posture `cc0f6b7e`); cell 2 = the honest cell (0 malformed): **305 read_file / 0 apply_patch / 0 done — a read-loop; the raw 0.8B chat model explores but never commits an edit under the 5-tool contract**. Full record: `.benchmarks/176_issue268_t5_zero_training_baseline.md`. En-route fix in the landing: fix_verify's `DiagSpan` read `primary` where cargo emits `is_primary` — every real clippy finding was empty since 037-T2 and every kept clippy edit read Certified (`5e0ff7f9`, regression fixtures + rename); second en-route fix: the miner's F2P key spelling (`clippy::<name>` vs the grader's `clippy:<name>` — a false pass caught by the smoke cell, `753693a7`). Episode rows live in the repo's `repair:` trajectory namespace for riir-train; plan 392 Phase 1's follow-up axis (contract-variant cell before GPU spend) recorded in bench 176. Commits: `7ae587f5`, `5e0ff7f9`, `ae2b1c86`, `6e788b05`, `a0491813`, `753693a7`, `cc0f6b7e`, `2755c4fd`. Session: amo-i268-t5, epoch 1796500658.

## 2026-12-03 — the suggest fix CTA discloses heuristic-only runs (zed-79331213@amo): `— heuristic matches only, 0 clippy findings` suffix when the oracle anchored zero spans

The misleading-UX incident that prompted it: a clippy-clean 3-file scoped dry run on katgpt-rs (i1259 landing) still cited 111 heuristic retrieval rows and printed `🛠️ ~27% fixable` — read by the owner as "27% of findings auto-fixable, ignored". The evidence census: `0 oracle-anchored` (the clippy oracle ran, found zero diagnostics), the rows' `→` snippets are the corpus rules' EXAMPLE code (e.g. `needless_range_loop → fn sum_vec(&Vec<i32>)` — zero occurrences in the scanned files), and the scoped `cargo refine fix` attempt itself kept 0/0 ("verify: nothing to verify"). The CTA's `pct` was ALWAYS citation-based (`fixable_clippy/total` over `DomainTallies::citations`) — documented as such — but on a zero-findings run that number reads as findings. Fix: the CTA carries the suffix when `clippy_feed.is_some() && n_oracle_spans == 0`; helper `suggest_fix_cta` + test `suggest_fix_cta_discloses_heuristic_only_runs` (4/4 run_rollup). Session: zed-79331213, epoch 1796355200.

## 2026-12-08 — Batch 471 LANDED (zed-sweep@m3, Plan 449 / Research 483): the Slint SoftwareRenderer batch — 4 rules + 5 faces + 1 annotation, rust_perf 562→566

slint-ui/slint `internal/renderers/software/` @ `5be8ace9d` (triple license GPL-3.0-only / Royalty-free-2.0 / Software-3.0 — transcription-only, outbound-PR FAIL-CLOSED; T0 HEAD == pin EXACT; the UI-render/simd-raster family's THIRD source). R1 `swar-byte-scale-lane-mask` (arithmetic, the lead — B BENCHABLE at the pre-registered wasm32-no-simd128 primary: corrected-u64 0.333x / corrected-usize 0.607x vs the per-byte loop, wasmtime 45.0.1 + rustc 1.99.0 pinned, verdict-stable x3, the demote clause did NOT fire; the aarch64 control 1.68-1.77x LOSS pre-registered-and-disclosed — per-byte auto-vectorizes; validator-axis NotBenchable-by-platform, bench_spec None, the dial9/419 class) + R3 `sort-key-fn-pointer-shared-instantiation` (layout) + R4 `painter-occlusion-truncate-front-most` (complexity) + R5 `dirty-region-alignment-over-inflate` (complexity). **THE UPSTREAM CARRY-CORNER FINDING (the batch's headline):** the source form `(((t + ((t>>8)&LOW) + ONES) >> 8) + (add&LOW)) & LOW` lets a lane's (div+add) carry escape into the neighbor when the neighbor's garbage high byte is 255 — 22,804/2M mixed-byte tuples native, 1,583/200k wasm32 — their own 256x256 exhaustive test (`scale_add_is_exact`) is STRUCTURALLY blind to it (uniform inputs make the corner products unreachable: 64769 = 239*271, 65024 = 2^9*127 need a factor > 255); the ONE-MASK fix (`& LOW` after `>> 8`) is exact everywhere (0 divergences same walks, both word widths) and is the form the rule carries. FACES count-neutral on their OWNERS (entries_137 + entries_138 x2 + entries_01 [the T1-corrected host — no `const-fold-loop-bound` rule exists] + entries_109); the sampled_sigma annotation recorded in the entries_139 module doc; T0b residue: the tiled-repeat run loop (draw_texture_line) examined-DROPPED (Bresenham-textbook). Fixture `b471_perf_fixtures.rs` 7/7 standalone debug AND -O (r1a uniform exhaustive both forms/widths; r1b mixed-byte corrected-exact + the source-form divergence range-pinned; r1c the deterministic corner; r1d width equivalence; r3/r4/r5 mechanism pins). Gates: default lib 4097/0 + rust_perf_bench 4133/0; clippy -D x2 postures clean; retrieval floors 30/0 HELD no re-pin; pins_manifest --write (rules 562->566, notbenchable 396->400); count web one-landing (AGENTS + README + .docs/11_domains + health_views + the tests chains); fmt PASS; score-bench appended; freeze NOT owed (the freeze atoms() factory reads build_seed_corpus() — zero clippy_lints delta). Bench 177 = the wasm32 primary cell record (PROVENANCE quoted). T3/T8 executed BEFORE authoring — the demote clause informed the grade. Records: Research 483 -> RECORD, Plan 449 closed, queue snapshot LANDING row. Teardown: `.raw/slint` + `.raw/b471_bench` + `/tmp/b471_target` + fixture scratch removed at this commit. Session: zed-sweep@m3, epoch 1796760000.

## 2026-12-02 — Batch 449 LANDED (zed-m3-ane-b449@m3, Plan 436 / Research 469): the ANE M2 numerics wave — 3 rules + 2 faces, ane_rules 29→32

123-code/Apple-Neural-Engine @ `57c9eb1e` (NO LICENSE — transcription-only, decision content only; HEAD == pin at the batch T0). R1 `ane-mac-parity-reference-is-chip-model-not-host-ieee` (the A− LEAD, Validation — the MAC-class parity reference is the CHIP'S ARITHMETIC MODEL, never host IEEE: 2^-16-grid ties-away products, exact 32-bit signed fixed-point sum, sticky ±Inf at |sum| >= 2^15, NaN keeps its own sign, denormals kept, drop at Ea+Eb < -16; R2's generation-pinned arithmetic FOLDED as its regime clause, M1's model 26/56 on M2 probes) · R3 `ane-activation-tables-measured-no-closed-form` (Numerics — 65,536-entry measured tables, PWL ~40 ulp / segmented tanh ~0.75 ulp, gelu(0) = -0.000754, sigmoid ~0.003 class; in-rule adjudication vs kernel_opt B189 + B436 both directions) · R4 `ane-epilogue-contract-bias-in-accumulator-scale-after-conversion` (Numerics — bias-first as the lane (bias, 1.0), one fp16 ties-away conversion, separate ties-away scale mul (zero -> +0), ReLU on fp16; distinct-from ane-fp16-range-scale-folds both directions). Faces: cold-wake ~260 ms → ane-prediction-gap-fewer-bigger-calls (DEC_KA_HOLD_MS the GPU-side positive form); the per-dispatch DRAM weight stream (int4 2.37x / sparse 1.55-1.64x) → ane-weight-palette-depth-retention-gate. Fixture `b449_ane_numerics.rs` (named for the batch, not the plan's nominal 448 — the number was re-derived at the claim): 16/16 standalone debug AND -O, the four-arm discipline (the host-IEEE falsifier fails the discriminating rows, the all-safe arm passes, the tampered golden caught); the port differentially tested vs the source's Python scalar reference — 11,822 cases, ZERO mismatches. Gates: lib 4056/0 default, ane corpus 38/38 (the new b449 presence/parse gate incl.), retrieval floors HELD (Layer-5b2 posture 30/0 by name), fmt PASS, clippy −D clean, dual_allocation 0/0/0, numbering PASSED; count web one-landing (AGENTS bullet + README row + health_views stdout/tree pins — the tree ORDER swaps: ane 32 > docker 31 in the stable biggest-first sort — + the total 1961→1964). Score-bench/freeze NOT owed (zero clippy_lints delta); kernel G1 census NOT owed (zero kernel_opt surface). EN-ROUTE REPAIR: the prior overflow session's interrupted edit had eaten the Batch-376 wave header + the int8 rule's `AneRule {`/`rule_id:` lines (syntactically broken tree) — repaired from git HEAD before authoring resumed. Companion katgpt-rs Plan 642 (`ane_m2_numerics` oracle primitive) NOT landed — separate future lane. `.raw/apple-neural-engine` removed at close. Session: zed-m3-ane-b449, epoch 1796211071.

## 2026-12-02 — Batch 445 LANDED (zed-73f80079@amo, Plan 434 / Research 467): the ane-cgtools direct-framework ane transcription — 7 rules + 5 faces, ane_rules 22→29

computer-graphics-tools/ane @ `319b2cba` (MIT; uzu `exp/ane`'s dep layer; the family's 6th source). Rules: `iosurface-variable-weights-mutable-without-recompile` (the A− lead — caller-mutable IOSurface weights, constant_bytes==0 no-copy proof, bind gates, acquire-before-submit, to_bits + byte-check + decoy exactness; the on-device hot-swap reference, lane-intel recorded-not-filed) · `cse-admits-sourceless-ops-only` (value identity only for sourceless ops) · `exact-fp16-hex-literal-emission` (narrow-first + hex positional; the MIL emitter IS gpu_83's pre-registered string-compiled-JIT graduation class; condition-a sink difference survived) · `fp16-narrowing-finite-preservation-gate` (refuse ONLY finite→non-finite; condition-b compose) · `objc-exception-boundary-tri-state-typed` (the FFI tri-state + the capability-probe face, ONE rule + ONE face per condition c) · `foreign-tensor-graph-identity-refusal` (the T0b raiser) · `buffer-output-refuses-storage-conversion`. Faces: the mapped-request reuse-pole (→ ane-host-output-pool, condition d fold), the compile-share pole (→ rust_perf entries_74 — **the plan's `ane-entry-point-weight-share-verify-per-runtime` target does NOT exist: verdict-stage mis-reference recorded, never invented**), the pad-stride pole (→ plane-row-pitch), the census primitive (→ compile-cache-cap), the composition silent-wrong gate (→ int8-matmul-silent-wrong). **T0: HEAD == pin at re-clone, tip UNMOVED, anchors re-verified same-sha. T0b: the fail-closed framing VERIFIED in amended form — graph-layer typed Unsupported* refusals + memoized fail-closed probes; `IrError::Lowering` is a DEAD VARIANT (zero construction sites), no rule cites it.** Fixture lane = the ane corpus shape arms (no standalone rustc fixture dir — the B399/B401 convention): 8 arms landed and executed green (129 ane tests 0 fail; ORIGINAL Rust shapes, syn-parse green over all 29 entries). Score-bench/freeze NOT owed (zero clippy_lints delta, zero new rust_perf rows). The heavy gate battery ran at the sibling gate-i1291 exclusive's quiet-window discipline (light ane suite beside it in the isolated target; the full battery + pins_manifest --write at the quiet window — the landing row carries the status). Doc-sync: AGENTS ane head + README row + .docs/11_domains standing total + .docs/12_ane/ecosystem.md substrate facts. `.raw/ane-cgtools` removed at close.

## 2026-12-01 — Issue 263 CLOSED LANDED (file removed): i722 T1 (the `ev:` landing-evidence capture writer) LANDED `eead6660fc9` 2026-11-29 — AGENTS.md carries the record; T2 is train-side, spec-complete, now CLAIMED in train 722 (zed-063355c6@amo). Folded by the lease sweep (the lapsed T1 lease covered completed work)

## 2026-11-28 — Issue 262 CLOSED LANDED (zed-r1262@amo, `5b233814` + `119b62a1`, file removed): the let-chain mis-heal class closed on BOTH emission surfaces

The 1254-lane incident (an edition-2021 riir-infer bin healed into Rust-2024 let-chains, KEPT by the compile gate) decomposed into: (a) the emission half — ALREADY LANDED `dcc53e93` 2026-11-27 (the edition-gated collapsible_if fold; the 4090's global binary predates it — measured stale `build: 8a32c41d44c6` 2026-11-09 v0.5.0, the bin-age law's exact casualty); (b) the SECOND emission surface the incident could ride — the P21 oracle lane's verbatim MachineApplicable consumption had NO edition read, and its whole-file parse gate cannot see the hazard (syn parses let-chains edition-blind) — LANDED `5b233814` + the thin-posture build fix `119b62a1`: `oracle_edits(…, allow_let_chains)` declines the let-chain replacement at the oracle door BEFORE the parse gate on edition-blind postures (measured live: the manual-feed 2021 arm drops, nothing written; the 2024 arm consumes + KEPT + clippy-clean); clippy 1.99 itself only emits the collapse on a 2024 crate (measured), so the guard is hand-fed/future-clippy armor; (c) the KEPT-for-non-compiling half — ALREADY LANDED `d7a065ad` (i259 T3, verify-at-derived-required-features + the P43 audit); the incident's KEPT is the stale-binary compound. Gates: lib 4025/0, clippy -D clean, pins_manifest AGREE, clippy_feed 38/38; the maintained release-set binary rebuilt at HEAD and the repro re-verified against it. Remaining: the 4090 binary rebuild (routed as a rig job). En-route repair (blocking, pre-existing at HEAD, the plan-421 lane's, disclosed in-landing): e07965c9's 4 sec Numerics rules landed with mangled escapes in the round-to-odd concept string — the corpus did not compile under any lib test; repaired data-only + the rows[0].total pin moved 1891→1895 (the lane's stale pin). Full text: `git log --follow -- .issues/262_refine_fix_let_chain_misheal_edition2021.md`.

## 2026-11-26 — Issue 258 CLOSED LANDED (file removed): the wrong-heal `&*x`→`&x` cudarc LaunchArgs class (6× E0277, the 4090 lane)

Remedy 1 landed upstream riir-train `740cbebc` (the working-since-`2d0eab54` reborrow spelling restored on the 6 `grad_q` sites); remedy 2 landed here `6401ef1a` — the `explicit_auto_deref` kind-1 arm narrowed to REFUSE-ON-UNCERTAINTY (fires only on owned-by-construction operands or bare paths proven owned by a non-reference-init `let`; projections and unproven paths refuse; kind-2 `&**` unguarded — drops the whole borrow, no re-reference possible). Lib 4011 green + clippy -D clean at the landing; record fold `dc0a1e98`. The windows-gnu typecheck blind-spot note stays as context for that lane discussion — not a refine deliverable (the macOS gate cannot see `not(target_os = "macos")` module bodies; the 4090 build remains the only working gate). Lease `zed-d56b2230@amo` (epoch 1795716116, was-expiry 2026-11-28T12:00Z) folded at close by the lane's overflow successor. Full text: `git log --follow -- .issues/258_rulewright_arg_reborrow_rewrite_breaks_cudarc_launchargs.md`.

## 2026-11-25 — Issue 260 CLOSED (amo-idle-i260@amo, this commit): the kernel_opt G1 store's 8 fixture fails — all repaired, store re-emitted 289/289 green / 0 fail, the emit-status landing rule adopted

The B419 full-run emit had surfaced 8 fixture fails riding unrecorded since the last store emit (B400 `7276a689`): 4 pre-existing-at-HEAD (replay-group-eligibility + patch-validity-against-declared-resource-contract [entries_gpu_153, B341], accelerator-backend-first-tile-acceptance-gate [entries_gpu_154, B345], sah-tree-depth-bounded-by-traversal-stack [entries_gpu_157, B362]) + 4 from B410/B411's unrecorded landings (winograd-admission-budget-floor-routes-to-generalist + logical-reduce-width-bitcast-float-carveout [entries_gpu_166], per-row-bounds-bitmask-hoisted-loader + dilation-base-table-tap-odometer [entries_gpu_167]). Every fail was a corpus-embedded-string defect (the Issue-193 class the standing harness exists to catch) — the standalone batch preflights (`fixtures/b4XX_fixtures.rs`) were SEPARATE consistent models with their own arithmetic, and the transcription into the entries files introduced fresh bugs; the drift claim verified against the preflight files at triage. The 8 repairs: (1) winograd — the test's working-set constant disagreed with its own comment's arithmetic (512 KiB forces safe_n=23, not 2; 23×10 ≥ 32 so the floor correctly fires no refusal) → `48 * 1024` matches the comment; (2) logical-reduce — `ReadType` lacked derives for `assert_eq!` → `#[derive(Clone, Copy, PartialEq, Eq, Debug)]`; (3) per-row-bounds — the masks[3] expectation mis-modeled the W mask (row (0,5,3): H taps at ih 5..7 lose kh=2 → 0b011, W taps at iw 3..5 all fit → 0b111; the axes are not symmetric) → (0b011, 0b111); (4) dilation-base — the ref arm's congruence used `(i·2·kdil − 1 + kdil·t)` (4i−1+2t) where the law's congruence (the opt's own cross-check) is `(i·str − pad + kdil·t)` (2i−1+2t), AND the expected vector was the phase sets in reverse order → signature carries str_/pad, expected `[2,5,1,4,0,3]` (the opt table's bases (2,2),(1,2),(0,2) name the same sets by first tap); (5) replay-group — `Dispatch<'a>` lacked Copy for `&[good, bad, good]` + `FallbackReason` lacked `Default` (IcbDiagnostics derives Default) → both derives; (6) patch-validity — `PatchError`/`Aspect` lacked Debug/PartialEq → derives; (7) accelerator-backend — the opt arm carried a DUPLICATE `adopt_naive` returning BackendVerdict that shadowed the ref arm's Verdict-returning twin the test's `Verdict::Accepted` pattern targets → duplicate deleted, the pair glob resolves the ref arm's (the harness's designed cross-arm shape); (8) sah-tree — the ref builder seeded `Vec::new()` so the first split aliased the root slot and the leaf branch clobbered it (the original "depth 14" was the broken linking's accident) → seed the root slot like the opt builder + the pathological split is the one-per-level peel (the opt's own "pathological peel the mock models") so the naive arm genuinely exceeds the 45 budget (~9999 deep). Validation: per-rule --filter runs green ×8; FULL `--full --emit-status` PASS — census OK, 289/289 fixture rules green / 0 FAIL / 844 parse-only / 1133 store rows; lib 4001/0 default + 4032/0 rust_perf_bench; clippy `-D` ×3 postures clean; fmt PASS; pins_manifest agrees (no count delta); Layer 5b2 retrieval suite 30/0 (incl. `retrieval_precision_regression_gate` + `fixture_counts_meet_the_issue_floor`) + the priced synth floor PASS — floors held, no re-pin. The landing-row convention note (the issue's T4): **`kernel_goat_g1 --full --emit-status` rides every corpus-touching kernel_opt landing in the same commit** — recorded in AGENTS.md (kernel_opt ledger head) + .docs/11_domains/kernel_opt.md (Corpus); the B402/B417 misses were the census half of this shape, Issue 260 closes the store half. Issue file removed per noise-reduction; full text: `git log --follow -- .issues/260_kernel_opt_g1_store_unre_emitted_six_batches.md`.

## 2026-11-25 — Issue 242 scorer lane LANDED (amo-i242-scorer@amo, `44bdd8a0`): the rule-rebuild description-fidelity audit instrument — the run stays owner-gated

The Issue-259 row's "corpus-lane follow-up" resolution rode this landing: the 6 pre-existing `--all-targets` clippy findings in `rust_perf/corpus/tests.rs` are FIXED (4 mechanical via the release rulewright — the doc-list indentation ×3 + the backtick ×1 — + the two `too_many_lines` allows per the file's own exhaustive-registration-table gate style; no pin rows added, none needed). The scorer lane itself: the `rule_rebuild_audit` opt-in feature (NOT default, NOT release set) — `src/rule_rebuild_audit.rs` + `--rule-rebuild-audit` (cap/seat/consent refusals naming their pieces; `replay` = the no-seat self-test) + `tests/rule_rebuild_audit_gates.rs` (14 hermetic gates over `FakeOracle`, incl. the renamed-equivalent posture across ALL 30 frozen rules proving the alpha normalizer + the std-macro renaming + the test-item removal on the real corpus). Verdict-negotiated design (3 rounds, AGREE-with-conditions): mandatory compile leg, alpha-primary columns never pooled, authored-tests behavioral witness (splice-fail = UNDECIDED-signature), pre-registered ranking, fence refusal, replay/hosted writer seam over `HostedExpertL4` (cap REQUIRED pre-run, effective = min(arg, env)). Pre-run census (verdict round-3 condition, dated in `assets/rule_rebuild_audit/README.md`): scoreable 30/30, UNSCOREABLE none; vacuous 24/30 per arm disclosed. Validation: gates 14/14, default lib 3998/0 (floor held), clippy `-D` clean both postures, fmt gate PASS, pins manifest agrees. The hosted RUN stays owner-gated on the credential (token + R1 row + egress consent — the gating decree's only owner class). The Issue-259 row's binary-rebuild note stands; no score-bench owed (zero clippy_lints/proposer surface — the lane is report-only over the frozen asset).

## 2026-11-25 — Issue 259 CLOSED (zed-efbee190@amo, `ad233685` + the T3 close-out): the rulewright's `while_let_on_iterator` rewrite moved an iterator the body still reached

The measured E0382 class (riir-train `aad54860`, hand-repaired `1a6a4fb8`; riir-train Issue 470 the same shape): a locally-defined `macro_rules!` whose definition tokens read the iterator (`next_str!` = `argv.next()`) expanded to a body use the `for`-move invalidated; the rule's use-check only saw direct `ExprPaths` (syn never visits into macro tokens). Three riir-train examples (feature `bonsai_clippy_l4`) stopped compiling; the compile gate missed it because the examples are required-features-gated and the batch verified default-only (the green-zero class).

Landed in two commits. **The rule fix (`ad233685`, T1+T2):** the rule declines whenever the body reaches the ident through macros (local definitions with `$`-metavariable skipping, invocation argument tokens — `println!("{}", argv)` was the same pre-existing hole — nested local-macro recursion, depth-capped) OR when anything after the loop in the enclosing fn mentions it (post-loop use, a second while-let — the same E0382 under the move; text scan + hidden macro uses). `.by_ref()` is deliberately NOT emitted: `for x in it.by_ref() { it.next(); }` compiles (probed — rustc accepts by_ref+body), but `it.by_ref()` post-loop breaks the non-`mut` `&mut I` binding shape (E0596, probed), so decline is the sound answer everywhere the ident escapes the loop head (T1's "or do not fire" branch). Sequential while-lets coordinate asymmetrically: the first refuses (the second's text is in its post-scan), the second converts (the first stayed `while let`, consuming to exhaustion — the original semantics; the mixed pair rustc-verified). Seven-fixture battery, full lib 3998/0, clippy `--lib -D` clean, fmt gate PASS, score-bench appended (heal 0.964, decline_correctness 1.0), e2e: the real incident shape fixes 0 edits byte-identically.

**The verify-posture fix (T3, the close-out commit):** a rulewright batch touching a required-features target now verifies AT that target's features, never default-only — `derive_pkg_missing_features` (the shared `manifest_gate` parser; the user's `--verify-args` set honored; escalated `--all-features` packages skipped) feeds the baseline AND every round `--features <derived>` per package; `VerifyReport.verified_features` records the proven posture and the P43 audit reads the augmented set (covered edits stop being marked unverified). A pre-broken gated baseline (pre-existing breakage in the gated targets) falls back to the invocation posture, disclosed on the new `VerifyReport.feature_fallbacks` (the i250 escalation doctrine: disclosed, never a refusal; the P43 marks stay). Healed runs print one derived-posture line beside the P43 audit. Test battery `tests/fix_verify_feature_derivation.rs` (own `[[test]] required-features` row in the same commit — the P30 discipline it exists to enforce): fake-cargo argv recording proves the derived posture, the fallback shape, and the ungated no-op; matrix 13/13; `cargo clippy --lib --features fix_verify -- -D warnings` clean. The maintained release binary rebuilt with both fixes (`--version` stamp == HEAD at push).

En-route discovery (reported, not fixed here): `src/domains/rust_perf/corpus/tests.rs` carries 6 pre-existing clippy findings under `--all-targets` (test-cfg only; the `--lib` posture is clean; tree-verified pre-existing at HEAD) — the batch lanes' "clippy -D x3 postures" do not include `--all-targets`; corpus-lane follow-up.

## 2026-11-25 — Batch 414 LANDED (plan 388): the relate storage/durability distill — rust_perf 406→412, the R1 tiered-word-set GOAT lead ParetoDominant 3/0/0 two-run stable

relatedb/relate @ `144a9c14de` Apache-2.0 — RE-PINNED at the batch T0 past the verdict pin `c20fc310`: the tip moved ONE docs-wide commit (#742, ADR frontmatter + wiki-link conversion + scripts/skills additions) that ALSO refactored commit.rs (replica encode-before-publication, `begin_commit_publication`, the admission.rs module) and checkpoint.rs (+432/-143, split + tests tree); every quote re-verified at the NEW pin, line cites corrected for the moved files. The lane was a LAPSE TAKEOVER: plan 388 staged 2026-11-18 (verdict AGREE round 3, YES A−), the predecessor lease zed-m3-relate lapsed 2026-11-25T00:00Z unexecuted (the plan-385 window it awaited cleared 11-22), folded + re-claimed by zed-b020af55@m3 03:50Z, landed same session. Batch commit `b4fc98a17` (pushed): R1 `membership-set-inline-words-tier-promote-at-seventeenth` (entries_101, layout, the BENCHABLE lead — GOAT cell `.benchmarks/166`: ParetoDominant 3/0/0 TWO-RUN stable, allocs 0/0 bytes 0/0, G-det stable ×3 both runs; PROVENANCE power=AC load=4.84 powermode=2(high) ane=ok; the ≤16-word `[u64; 16]` inline tier + the branch-free 16-lane mask probe (masked NOT sentinel-compared — word 0 is a valid payload; fixed trip count vectorises) + promote-once-at-the-17th to a presized-32 table, upward only, hasher fixed at construction; adjudicated vs entries_72 dense-id (compose on a registry) + entries_33 + entries_66 + entries_30 in-rule) + R2 `torn-tail-trim-atomic-replacement-never-truncate-in-place` + R3 `tolerated-tail-taxonomy-active-only-integrity-tolerance` (the four-regime decision table; ADR-0114's never-trim-undecodable law) + R4 `group-flush-barrier-latch-skip-synced-segment-barrier` (the `synced` latch; in-rule vs entries_08's barrier-BATCHING axis both directions) + R5 `hasher-choice-by-key-provenance-not-habit` (the seeded-FxHash rejection: Fx compresses through fixed constants BEFORE the seed) + R6 `checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound` (ADR-0183: the manifest bound keeps apart files that miss one file together, else two-to-three whole-unit encodes per checkpoint; the measured incident 5,497 shard files / 3,704-of-4,133 fcntl) — all io/complexity suggestion-only NotBenchable-by-domain + 3 count-neutral faces on their OWNERS (entries_56 exclusive-mkdir += the exclusive-temp/close-before-rename file twin [ADR-0098]; entries_75 pack-store-gc += the manifest-proof face [ADR-0089]; the fxhashmap proposer doc += the seeded-Fx-rejected annotation). Seeds the WAL/durability-integrity family 2→8 members. Fixtures b414_perf 6/6 standalone-compiled AND executed pre-entry (debug AND -O, ZERO warnings; the gate caught THREE arm defects: the F4 counter-erasure bug — rotate replaced the LogFile carrying the counters; the F6 encode-count model error — the honest model broken 3 encodes/cycle vs bounded 2; the F4 relaxed-rotate expectation — the relaxed rotation skips BOTH the tail barrier and the header sync). Gates: lib 4166/0 batch posture + 3988/0 default, clippy -D ×3 postures clean, fmt clean, pins_manifest --write (412/143/269) + prose agree, count web one-landing (AGENTS + README + rust_perf.md + health_views 412/1814 + the kernel-side witness + five batch-gate re-pins + two annotated-census pins 361), numbering + lease-lint clean. Score-bench/freeze NOT owed (zero clippy_lints delta); release-set binary rebuild disclosed to the next maintained-binary lane. Teardown in-landing: .raw/relate + /tmp/plan388 + the fixture binaries removed. Plan 388 CLOSED, lease folded in-session. Session: zed-b020af55@m3, epoch 1795578675

## 2026-11-24 — Batch 408 LANDED (Plan 407): the TKCC road-blog transcription — rust_perf 393→396 + 5 count-neutral kernel faces

together.ai/blog/road-to-together-compiler (2026-11-16, POST-ONLY — the URL the pin per the B353/B363 live-fetch precedent; every quote byte-verified against the live text at T0). rust_perf +3 measurement-honesty, all suggestion-only NotBenchable (`entries_98`): `benchmark-input-distribution-realism` (zeros AND randoms are BOTH lies in opposite directions; embedding zero-ids 2.1× fast, MoE grouped-GEMM 4–21%, top-k histogram 20 µs→62 ms; the workload face live-found at T0 unstaged-disclosed: freezing +10–26% at batch / −49% at batch-1) + `isolated-bench-cache-state-vs-live` (flushed isolated benches 39–58% slower than live, the four-row witness; select in-situ, report both) + `harness-overhead-contaminates-us-kernels` (THIN-BUT-KEPT: a no-GPU-work op reads 2.5 µs, readings exceed Nsight by ~3.6 µs, the Triton-over-cuBLAS pick shipped −15%; in-floor selections refuse). kernel_opt count-NEUTRAL +5 faces: gpu_23 (fine-grained wait-before-first-read 98% recovery + the barrier census 3-full+1-effectively-full+1-fine), gpu_111 (the sync-cost ns decomposition; megakernel 646/795 vs graphs+PDL 645/642 — worse on B200's dual die), gpu_57 (the split-from-fused POSITIVE pole: K3 copy-engine +6.9%, MegaMoE +17%; the preloading costs: 1.3 µs loader-warp spin, the 2.2 µs bandwidth-saturated wash), gpu_44 (the fixed-launch-envelope 1.2–1.5× GEMM cliff, tcgen05 exempt), gpu_156 (the icache-thrash disease). TWO staging corrections carried: the 13–38%-experts datum NOT re-verifiable in the live text — dropped; the barrier census paraphrase sharpened. Fixtures b408_fixtures 10/10 standalone-compiled AND executed pre-entry (debug AND -O; the gate caught five arm defects: the -O constant-fold of the heavy op, the F2 posture-variant output divergence, the F1 mid-bin break + L1-resident tamper table, the F3 tie-counting flip). Count web one-landing: pins_manifest --write (393→396, notbenchable 251→254), README/AGENTS/.docs/health_views/corpus-tests pins (annotated 342→345 ×2 + the serde pin, corpus totals 393→396 ×6 + the kernel-side pin, the tree total 1780→1783), 3976/3976 lib GREEN, clippy -D GREEN, fmt clean. gen-1 score-bench #257 FLAT (heal 0.9643 / created 0.0179 / edits 70); freeze gen2 (49 s) + gen3 (19 s) e2es PASS no table movement. Two scratch probes left by a sibling lane (.tmp_i005_*.py) untouched. Session: zed-amo-i407@amo, 1795480316

## 2026-11-20 — Issue 254 CLOSED WATCH-ROW (file removed): lepski-cascade per-span adaptive K — kill-check against Bench 141 fired NO-GAIN at current scale

The kill-check resolved per the issue's own fork. **Cost axis: adaptive K cannot move it at today's sizes** — corpus is 8–1093 rules/domain (pins_manifest at close; Bench 141 measured 112–1073, same picture) vs the ~32k-bucket LSA crossover 30× away; the prefix form keeps ONE retrieval at K_max (the incumbent fixed-K fan-out's retrieval, unchanged) and only ADDS σ̂ (bulk MAD over ranked scores) + O(log n) prefix folds to a non-binding axis. The saturation-overhead shape was already MEASURED upstream — katgpt-rs Issue 1229 PoC G2 FAIL: end-to-end vs fixed-K_max 0.591/0.910/1.027 at n=64/256/1024, k̂ saturating at grid-max at n=1024 so "nothing is saved to pay for the σ̂ selections" (route-only overhead +6.7–11%, stays opt-in, no promotion). The heal corpus would saturate identically: the global K≥6 floor is set by QUALITY (K-sweep ≈52% mass), not cost, so spans want K_max on average and k̂ → K_max. **Quality axis: no demonstrated headroom on the heal corpus** — the fixed-K incumbent passes every pinned retrieval floor (re-verified at Batch 376's landing: 30/30); Research 681 itself grades prefix-truncated scoring on corpus surfaces as an unverified HYPOTHESIS; the only G3 cell (paired heal-success vs fixed-K) exists as the parked reflex consumer (riir-reflex Issue 130, unclaimed, needs a quiet rig). **Re-open triggers (watch, never tasks until fired):** (a) SCALE — rules/domain approaching the ~32k crossover (the standing Bench 141 item-F trigger; dense-write advantage inverts and per-span depth becomes cost-relevant); (b) QUALITY — a reflex Issue 130 G3 PASS on the corpus-is-the-model serving surface, which revives the heal-lane case with the same `katgpt_core::lepski_cascade` primitive (wire, never fork). Secondary watch carried from the issue: `elo_k_eff` per-rule adaptive evidence floors (n_floor 16 → widen while successive Beta-LCB estimates shift ≤ τ̂, Research 681 §2.3(b)) — rides the same triggers. No corpus change, no benches owed (report-only adjudication). Full file life: `git log --follow -- .issues/254_lepski_cascade_per_span_adaptive_k.md`. Lease zed-m3-i254kill@m3, 1795200165 — folded at close, kill-check executed in-session. Session: zed-m3-i254kill@m3, epoch 1795200165

## 2026-11-20 — Issue 188 CLOSED MOOT (file removed): the normal-user migrate lane parked out by the pivot; T1–T4 + the leaf follow-up stood, T0/T5 never fired

Owner call "staled, all done" — verified and closed. LANDED and standing at HEAD: T1–T4 `6a319e22` + `3cd516a1` (bare `cargo refine migrate` = the device-flow-offered normal flow, the Issue-146 provider-bind automatic on a `.keys` miss, browser-first venue, `tests/kat_migrate_normal_gates` 9/9) plus the leaf re-export follow-up (riir-auth `8637810` + riir-kat `9321f28` + refine `15d9aa54` — the issue's `befb39d7` was a pre-rebase prose hash; landed shape verified on disk: `src/kat_migrate_normal.rs` calls the leaf's `ssh_picker::keys_body_lists`, the local `.keys` parser + `CLIENT_ID_ENV` literal retired). T0 (the owner's one-minute Enable Device Flow tick) was never spent — probed `device_flow_disabled` 2026-11-04 (`1b14d38ef`); T5 (devnet rehearsal) stayed blocked on it and never ran. The park's world then disappeared twice: mainnet frozen (issue 175 removed 2026-10-31, routine rotation routed to the riir-ai plan 302 re-genesis ceremony) and the 192 public-goods pivot LANDED + CLOSED 2026-11-10 (`1046966c4`, "no more mainnet") — both of the park's reopen triggers required an owner mainnet un-freeze the pivot retired. The park itself was the delegated-verdict record `8128454e8` (zed-m3-ownverdict, 2026-10-30). The device-flow + provider-bind machinery stays live substrate (riir-auth `provider_login`, the leaf re-exports); a future account rotation re-plans fresh from the re-genesis ceremony. `.proposals/026`'s "issue 188 carries the un-freeze note" line now resolves through git history to this record. Full file life: `git log --follow -- .issues/188_migrate_normal_user_flow_device_login.md`. Session: zed-m3-i188close, 1795172218

## 2026-11-20 — Batch 374 LANDED (plan 390): the laya re-distill — rust_perf 369→373 + sec 77→79, the R1 batching GOAT lead ParetoDominant 3/0/0 two-run stable

NandhaKishorM/laya @ `416dd9ed` Apache-2.0 (2 commits past the v0.5.0 tag — Research 425's "0.4.35" label corrected at T0; T0 two reader subagents, 25 quotes byte-verified, 8 record corrections carried into the research note's status line). Batch commit `17b6782c1`: R1 `batch-mixed-length-pads-to-longest-group-by-length` (entries_87, complexity, BENCHABLE — GOAT cell `.benchmarks/163`: ParetoDominant 3/0/0 TWO-RUN STABLE 6.08×/5.88×/5.81× at [1K,16K,256K], uniform control Ties, G-det stable ×3, alloc axis disclosed as the sort's index-vector price; box AC, powermode 2, no competing cargo) + R2 `confidence-threshold-bucketed-by-answer-shape` (measurement-honesty, the R3 tri-state face folded in-notes) + R5 `long-doc-window-aggregation-picks-deciding-window` (complexity) + R6 `budget-room-from-constructed-artifact-not-configured-cap` (measurement-honesty, the `len_derived` genus's budget face) + R8 `request-amplification-guard-before-expensive-path` + R9 `callable-naming-wire-fields-refused-not-dropped` (sec InputValidation) + R4 port-parity face on `gateway-type-forces-security-check` + R10 calibration-fallback face on `capacity-exceeded-silent-fallback-not-refusal`. R7 unicode-parity honest T0 DROP (thin — the standalone fixture cannot pull the parity crate). R9's "(face)" annotation corrected at authoring (no host owned refuse-not-drop — its own rule, disclosed). Fixtures b374 18 arms standalone-compiled AND executed pre-entry. Gates: 4462/3935/4431/1080 across postures, clippy -D clean, fmt PASS, pins_manifest --write in-landing, count web one-landing, numbering + dual-allocation clean. The T9 pin-refresh disposition resolved by this lane pre-batch (reflex 128 PIN HELD, `a1fc4a5a`/`17463a3d`). The T0 unread sweep's 7 tier-1 candidates staged to the queue snapshot for the next batch. Lease folded with plan 390: zed-6ef0ba37@m3, 1795173677, closed in-session.

## 2026-11-20 — Issue 190 CLOSED DONE (file removed): the Mozilla Human-Scale AI Incubator proposal SUBMITTED (owner, deadline day)

Owner reported the proposal in on 2026-11-20; the T10 HOLD receipts (benches 152 + 159: crates.io 25 dl, dist 2★, zero external issues/PRs, zero T4 sign-ups, consult unsent) stood as the decision record and the submit-anyway override was exercised at the T8 moment. Every remaining owner-side leg is moot post-submission: T4 send, T5 entity, T7 consult, T8 prose, T12/T13 Posture-B verifications. Landed and standing at HEAD: T3 evidence pack (`.docs/01_orientation/mozilla_evidence_pack.md`), T14 regular bar (bench 123 + `scripts/charitable_gate.sh` at `dd3efe8c`) + T14a/T14b (`e7cf72ea`/`a96a293f`), T11 repo-free (2026-11-03), T9 one-proposal scope (rethink Proposal 005 parked), T1/T2 decided (issue 192 records). Standing artifacts: the readiness playbook (`.docs/01_orientation/mozilla_grant_readiness.md` — task-issue link repointed at git history, SUBMITTED status line added), Proposal 025 (the submitted application), benches 123/152/159, plan 324 residual site work (T2.1/T2.3 + the gen2 deploy, product-side). Decision notice late Feb 2027; a shortlist re-plans fresh (full application + T5 entity docs), no issue file held open. Full file life: `git log --follow -- .issues/190_mozilla_grant_readiness_gaps.md`. Session: zed-m3-i190close, 1795172493
## 2026-11-20 — Issue 221 CLOSED (file removed): crates.io lane + old-lane deprecation complete; P4 ruled KEEP

The full arc landed 2026-11-09→11: katplane/ragplane vendoring (the default build resolves zero private deps) → the 9/9 katgpt publish cascade → cargo-refine 0.5.0/0.5.1 on crates.io (→ `riir-refine` per issue 244) → deprecation steps P4-agent/P5/P6/P7. The last owner row — P4 step 1, the binary-lane retire-vs-keep — was RULED by delegated verdict `d9c2bb28` 2026-11-18 (issue commit `33513103`): **KEEP, secondary-but-functional**; the single retire trigger is CAPABILITY PARITY (the crates.io build carrying the contribution tier — `points`/`net`/`seat_rerank` — AND a self-update equivalent), never a release count; the homebrew-shadow + install-probe hazard guards stay tracked while both lanes coexist. The tap/bucket freeze-archive row is MOOTED by KEEP (archiving them would break the coexisting secondary lane). At close, verdict-round-2 decision D6 executed (the EULA retires at P4 — binaries built from MIT source cannot take rights back): `release/LICENSE.md` deleted `6ab8ffc6`; `release.yml` + `manual_release.sh` stage the root MIT LICENSE beside THIRD_PARTY_LICENSES.md (the cargo-about accepted-licence gate remains the bundled-dep compat check D6 asked for); `about.toml` + `Cargo.toml` comments flipped to the landed state.

## 2026-11-20 — Issue 252 CLOSED: blueprint strata `written` undercount (katgpt-rs-93@amo)

Under a verify run the blueprint row took `strata[rule].written` and `outcomes.edits_written` from `fixstat_rules`, which counts only KEPT edits (it feeds the stats lane as applied fixes, and that use is unchanged), while `reverted` came from `report.reverted`. All-reverted rules therefore read `written: 0` (11 strata in 7 runs fleet-wide). The fix derives both counts from ONE source, `blueprint::verify_rule_counts` over the verify batch and its per-file revert state (the same state `kept` uses), so `reverted ≤ written` per rule by construction. `(whole file)` stays a per-file marker. `ROW_VERSION` is now 2; rows before it carry the undercount. Unit pin `verify_rule_counts_written_covers_reverted`; clippy clean at the installed binary's feature set and at a no-`fix_verify` posture. Bench 162 got a correction note (revert share 34.9%, not 53.5%; the T1a FAIL stands). Lease katgpt-rs-93@amo, 1795120000, expires 2026-11-22T00:00:00Z — folded at close.

## 2026-11-18 — Batch 372 LANDED (Plan 310 / Research 349): the infinity tokio-family rust_perf distill

rust_perf 365 → 369 (`entries_86`, hydro-project/infinity @ `1abc6fcff` Apache-2.0, clone read at the pin): `closed-channel-select-arm-gate` + `inline-actor-futures-pool-not-spawn-per-actor` (with the no-yield-idle-recheck rider + the recv-drain face completing the wake-economics triangle) + `defer-deferrable-inputs-while-work-in-flight` (concurrency, suggestion-only) + `streamed-chunk-tail-coalesce-kind-gated` (allocation, the BENCHABLE GOAT lead — the kind-gated tail-extend coalesce, alloc-axis bars pre-registered) + 2 count-neutral faces (cancel-sender-registration on the entries_06 oneshot host; stopped-thread admission on the entries_44 host) + the honest DROP of the dedup-ID discrimination candidate. Fixtures b372 12/12 pre-entry (the gate caught the wake-per-wave model among three arm defects). Full record: the .distill/001 Batch-372 row + the plan.
- The B371-R1 wip debts repaired en-route (disclosed, attributed): the default-posture compile break (entries_85's bench-spec fn ungated vs the cfg-gated bench mod — E0433 at HEAD) + its CRLF line endings (fmt-normalized, content-neutral) + the three stale count pins (annotated/benchable-message/kernel-witness/health-total, each repaired to measured truth with the chain).

## 2026-11-18 — Issue 246 CLOSED LANDED (file removed): `--help-all` no longer names verbs the build refuses — usage_text rows cfg-gated

**246 — help-all names kat_service/points verbs in builds that lack the features** (found gating the generated agent skill, the 244 follow-up): `usage_text()`'s verb rows were unconditional, so every build's `--help-all` advertised commands its own binary refuses into the build stamp's exit-2 (the user-facing `--help` had been gated since the 190 T14b discipline; `usage_text` predated it). **The fix gates every verb row to its runtime feature set** (`src/bin/heal.rs` — 19 cfg-gated fragments, row bytes unchanged, visibility only): kat_service rows (`--info`, login/account verb+detailed rows, claim + `--tx`, `sync --export`, the config rows + `--net`, `--key`), kat_transport rows (refill verb + `--refill`/`--refill-wait`, stake/vote/unstake/pay/topup/buy, the `kat`/totp/migrate rows, tuna, faucet/wetrun, the sync push row), `any(points, kat_transport)` (update verb+detailed row), `all(kat_service, score_bench)` (`--candidates`, matching its dispatch refusal), `admin` (get|send), `all(kat_transport, clippy_verify, latent_retrieval)` (replay). offline/online/off/on stay unconditional (the Plan 342 posture verbs — the only truly ungated commands). **Correction to the issue's original note:** it listed update/sync/config as ungated, but the runtime refuses all three outside the kat/points postures (`Update|Sync` refuse kat_transport in the kat match; `config` refuses kat_service at dispatch) — the gates follow the runtime, not the note. The verb-first law pipe drops `refill` (still declared by its gated verb row, so the generator's cfg-independent source scan + two-sided adjudication are unchanged — dump-verbs byte-identical). `tests/agent_skill_md_fresh.rs`'s `OPS_EXEMPT` (the 20 ops verbs the public skill omits but help-all printed) deleted with the wart — the binary help surface is now a strict subset of the skill with no exemption list. **Validated by byte-parity**: at `latent_retrieval,kat_service,kat_transport,admin,score_bench,clippy_verify` the new `--help-all` is byte-identical to HEAD's except the one designed pipe line; at latent-only it prints ZERO ops verbs and zero kat/tuna words (the charitable output bar now holds on --help-all too). Gates: agent_skill_md_fresh 5/5 + heal_usage_flag_parity 3/3 (latent), clippy clean on the touched surfaces; the tree-wide `-D warnings` reds (rust_perf corpus tests + the ane_pregate_g2 E0432) are pre-existing on HEAD, identical in a clean HEAD worktree. **Numbering note:** first filed as `.issues/245_help_all_…` the same day a 4090 session allocated 245 for the co-fire PoC (closed NEGATIVE-sparse, Bench 161) — renumbered 246 before close so each number keeps one holder per stem; highwater 246→247 rides this commit (the allocate-and-close counter witness).

## 2026-11-18 — Issue 244 CLOSED (file removed): install name `cargo-refine` → `riir-refine` on crates.io, Homebrew and Scoop

`refine` is taken on crates.io (rsalmei's file renamer) and in homebrew-core (a grammar checker); `riir-refine` was free. The binary stays `cargo-refine`, so `cargo refine` is unchanged. The publish surgery now sets the package name (`NAME=riir-refine`) and the binary name (`BIN=cargo-refine`) separately (`adf946bb`).
- crates.io: `riir-refine` 0.5.2 (0.5.1 tree + hint, tag `cratesio-riir-refine-0.5.2`/`5eb86299`), then **0.6.0 from develop** (`9913bcc5`, tag `cratesio-riir-refine-0.6.0`) after the katgpt cascade katgpt-core 0.6.0 + types 0.3.1 / sense 0.3.1 / micro-belief 0.2.3 / assign 0.1.1 (katgpt-rs `fd36af96c`, semver-checks-chosen: core had 5 majors). Pointer `cargo-refine` 0.5.3 tells legacy installs to run `cargo install --force riir-refine`. Install tests on amo are green for both releases.
- Publish from amo, not m3: m3 uploads at 218 KB/s, so a 7 MB crate takes about 32 s, and crates.io's 30 s Heroku limit returns 408. The token stays sealed on m3; Touch ID `exec` pipes it over ssh stdin. `p1-cascade` was re-sealed with `riir-refine` in its crate scope after a 403. Scope probe 2026-11-18 (owner ask): the sealed token is UNSCOPED in effect — a publish-new probe against a nonexistent crate (metadata deliberately missing description+license, the server check that runs AFTER auth and BEFORE the create transaction) returned 400 missing-metadata, i.e. auth passed — the token CAN publish new crates; if crate-scoping is wanted it must be set dashboard-side at the next re-seal.
- Homebrew: tap `Formula/riir-refine.rb` + `formula_renames.json` (`4ae9879`); Scoop: `bucket/riir-refine.json` + `deprecated/cargo-refine.json` (`836e422`); dist repo `a6c8da1`/`5ed711b`; release lane writes the new names (`3c56e457`). T10 verified landed on the remote scoop-bucket 2026-11-18 (the hand-off summary's open-T10 claim was stale); residue fix scoop-bucket `876bafb` (deprecated note → `cargo install riir-refine`, autoupdate v-tag prefix + SHA256SUMS hash line; pinned 0.5.0 rows untouched — v0.5.0 is still the latest binary release, everything newer ships via crates.io).
- Site: refine.riir.ai deploys `35da7018` + `3e8d51dc` (riir-dapps bench 018); the copy contract exempts the exact word `riir-refine`.

## 2026-11-18 — Batch 369 LANDED (Plan 384 / Research 417): the sybil inference-optimisation-skill measurement-honesty distill

rust_perf 358 -> 364 (entries_84: token-count-from-authoritative-counter-not-stream-chunks the A− lead + degenerate-output-invalidates-throughput-claim + gpu-residency-summed-beyond-process-and-cgroup-accounting + specdec-composite-decomposed-into-per-step-time-and-accepted-length + unique-prompts-defeat-prefix-cache-and-cold-warm-reported-separately + work-removed-build-is-not-a-valid-lower-bound, sybil-solutions/inference-optimisation-skill @ fda968e7 MIT — ALL suggestion-only NotBenchable bench_spec None, the metric-mismatch class); +3 count-neutral FACES (local-drift + warmup-discard halves onto wall-clock-ungated-shared-ci-noise-floor entries_79, input-pinning half onto aa-control-prices-the-fidelity-instrument entries_08); fixtures b369 26 arms standalone; retrieval floors 30/0 HELD (router-annotation floor re-derived per its own Plan-030 convention: 105/188 = 55.9%, floor 100/188); lane-intel OFFERED never auto-applied (specdec ceiling-template + draft-vocab-pruning → 1179, gated on 1183's owner verdict). THE SHARED LANDING: the corpus/fixture/count-web content landed inside the batch-370 landing commit 29e264366 (the batch-370 kernel lane carried both lanes' coordinated staged sets, disclosed on both plans + the queue snapshot; the count web merged there — health_views 1696→1702 carries BOTH halves). Plan 384 closed a2f82a5f102 (post-handoff); T0/T1 re-verified at landing HEAD (dedup zero owners, six axes).

## 2026-11-18 — Batch 370 LANDED (Plan 383 / Research 415): the mlx-learn certified-KNN + compensated-numerics kernel_opt distill + the sec clamp-accounting transcription

kernel_opt 1089 -> 1093 (entries_gpu_158: certified-prefilter-omission-bound-escalate-exact + device-fp64-absent-two-float-compensated-accumulation + exact-ordering-escalating-precision-ladder + overflow-guard-authoritative-sum-repair-after-loop, tabulai/mlx-learn @ 07054ce3 Apache-2.0) + sec 76 -> 77 (clamp-emits-tail-error-term); +2 count-neutral faces (B105 output-verify arm + B111 decisive-axis/both-counts/class-exclusion arm); fixtures 17/17 + 4/4 standalone; retrieval floors 30/0 HELD; the batch staged nominal 369, RENUMBERED 370 pre-landing (the plan-384 sybil lane allocated 369 first-push, 76811c50 — first-allocation wins); NC2/NC3 dropped at authoring; six T0 citation corrections carried (full record: the snapshot landing block + Plan 383 + Research 415).

## 2026-11-16 — Issue 239 CLOSED (adjudicated dead, file removed): the cond-geometry diagnostic axes never wire here — axis (i) DEMOTED by the Plan 638 T2.7 upstream verdict, axis (ii) folded into Issue 222's T2 unblock (a)

Verdict (delegated 2 rounds AGREE, katgpt-rs Plan 638 T2.7): at the genuinely-curved decision arm BOTH the `cond_id` two-ball form AND the spectral incumbents fail (incumbents mis-order PR 7.53→11.11; cond_id d̂_B 8.86 vs the 4-plant at n=128) — no complementary signal on any shape measured. The primitives stay landed katgpt-core-side (`estimators`-gated, `3eb1cb713`); axis (i) re-opens only under Plan 638's 4 recorded triggers. Axis (ii) — the batch_diversity cond-ID ratio rider — was always gated on a richer rule embedding, the SAME condition as Issue 222 T2's unblock (a); the rider's intent preserved as a fold line in 222's T2 row. Source chain: Research 675 (arXiv:2608.25166) → Plan 638 → this issue (the refine-side consumer record; never had code here). Removed per the noise-reduction rule; full life `git log --follow -- .issues/239_cond_geometry_diagnostic_axes.md`. Session: amo-idle-i239, 2026-11-16.

## 2026-11-14 — Plan 377 LANDED: the `ane` domain + `ane_pregate` — the owner's two-pass ask ("code scan for ane first pass before apply second pass like kernel")

The owner's call converted Research 409's kernel_opt routing: ANE is now the EIGHTH retrieval domain (`DomainId::Ane`, `DomainMask` u8 bit 7 — the const guard pins the ceiling; `ALL` built by a const fold, the u32-cast spelling refused by `cast_possible_truncation`). Seed = the six Research-409 candidates (R1 fixed-window-mask-stateless-streaming B+ two-source lead + R2–R6), suggestion-only, `NotBenchable-by-domain` disclosed in every rule's notes, parse-only validator, no proposers, zero new deps; eval fixtures + router-eval + demonstrability T3_DOMAINS[9] + pins manifest `ane_rules: 6` + the `--info` corpus row (🧠 ane). The pregate (`ane_pregate` = ["ane"]): ONE recall-biased scan per file — 10 pinned CoreML/ANE needles + `neural engine` prose + the BOUNDARY word `ane` (letter-boundary-checked; `lane`/`plane` never signal) + the path-word signal — then the domain joins the fan-out only on signal-line ± 24 spans; `span_allow` widened to two gates with the same empty-set fallback; `RIIR_ANE_PREGATE=0` DEMOTE-only from birth; `--domain ane` bypass. NOT promoted (the G2 cost leg is pre-registered in Plan 377 P2.1, unrun). Gates: clippy −D warnings at no-default/default/ane/lone/ane_pregate+latent/all-features (0 NEW warnings — the all-features pre-existing set verified by a −u stash A/B), lib tests 3908 default / 4548 wide posture (defaults+ane_pregate+latent+kernel+sec, 1220 s wall — Issue 238 filed on the wall time), deny gate PASS, pins manifest regenerated (ane_rules 6 + the concurrent Batch-362 counts), numbering PASSED.

**COEXISTENCE (the shared-checkout arc, disclosed):** the zed-m3-b362-threert Batch-362 landing (`976fde867`) landed MID-FLIGHT on this checkout — their commit explicitly staged only their write-set (HEAD-based blobs on health_views/pins_manifest carrying only their hunks, "the ane_rules hunk unstaged"), attributed the kernel-side rust_perf witness 338 re-pin to this lane ("value verified, attribution theirs"), and folded this lane's `entries_78.rs` `cache_path` repair into their landed file (the broken-test compile error that blocked every `--all-targets` lane at their wip commit `711e0c447`; the nested test-local helper is the fixed shape's identity law verbatim, disclosed in-code). This lane's landing rides cleanly on top: the ane hunks on their baseline, the manifest diff carrying BOTH counts, `active_set::KNOWN_DOMAIN_KEYS` + the path-gate parity tests extended to the second gate (the same treatment the kernel gate got at Issue 208), the eval-fixture labels verify arm, and the `too_many_lines` allows for the two surfaced-by-repair data tables (their entries_gpu_157 + their batch361 pin test).

En-route + follow-ups: Issue 238 filed (the 23-min wide-posture wall — measure per-test times, nextest isolation audit, rig routing; claimed this session); research 409 status records the owner routing decision; plan 376 redirected (the domain home moved — its remaining scope is the measured-cell hardening feeding Plan 377's fixtures); the G2 cost leg + promotion verdict stay pre-registered in Plan 377 P2 (amo, bench_preflight PROVENANCE).

## 2026-11-13 — Issue 235 CLOSED LANDED + removed: the wrong-heal class repaired — the `unnecessary_get_then_check` proposer now classifies the receiver before it splices (R1) and the gate-posture lesson is verified-covered (R2)

**R1** (the rule): the proposer gained a bounded parse-time type census (fn params, typed `let`s, consts/statics, in-file struct fields + aliases, impl `Self`) and picks the output form from it — map-like (`…Map`) heals to `contains_key` verbatim; index-like (`Vec`/`VecDeque`/slice/array) heals as the BOUNDS comparison (`i >= recv.len()` / `i < recv.len()`, complex args parenthesized, borrowed args decline); `String`/`&str` decline (`str::get` is also a char-boundary check — the comparison is not equivalent); every unresolvable receiver (the decstat casualty class) DECLINES to manual repair. 21 tests (the issue's evidence fixture `Vec<String>` + `get(usize).is_none()` never produces `contains_key`). The corpus entry is typed and unchanged; the gen-1 score re-run is byte-identical to run 252 (heal_rate 0.96428573 — corpus atoms unaffected, no regression); freeze statuses loud-and-green. The divergence is recorded in the cargo-refine skill table.

**R2** (the gate lesson, verified — the P20 disclosure already names the missing feature): the decstat file is gated by its PARENT's `#[cfg(feature = "decstat")] mod decstat_verify;` — the issue-182 module-decl spelling the audit already covers; the render augments the given `--verify-args` with the missing feature. Pinned by `module_decl_gate_partial_verify_args_names_the_missing_feature` (the exact incident shape, re-run line asserting `--features serve-encoder --features decstat`). The lesson recorded: the disclosure is report-only and was disregarded in the incident — the audit line is the pre-landing bar, not a suggestion.

En-route: the rulewright's own fix lane missed `elidable_lifetime_names` ×3 on the touched file (fixed manually) — filed to the post-mining intake. Removed per the noise-reduction rule; full life `git log --follow -- .issues/235_refine_heal_contains_key_on_vec_wrong_class.md`.

## 2026-11-13 — Batches 352 + 353 + 358 LANDED: the LoNE ANE-numerics sec distill, the FORGE Lab std memory-safety sec distill, and the splash lane-B ANE/host rust_perf transcription (6f6e0363 / 5c0dddcf / bc2e6655)

**352.** LoNE ANE-numerics (Apache-2.0, Research 395): sec 61→65 — four suggest-only Numerics-family rules (fp16-subnormal rescale, wide-reduction precision split, fused-activation expansion with the mandatory GLU-fusion adjudication, position-keyed cache mask), fixtures 15/15.

**353.** FORGE Lab std memory-safety post (CC BY 4.0, Research 397): sec 65→69 — `unsafe-invariant-panic-exposed` (PanicSafety, the lead) + two NEW TrustedImpl-family rules (call-once-keep-result, derived-property-validate) + `process-global-write-under-shared-lock` (ProcessState family); fixtures 17/17. The both-landings rebase repair `199843a1` + the issue-224 reshape incident arc (`2223646e` → revert `4d4248bf` → clean-worktree redo `391f73cb` — the shared-checkout law re-proven).

**358.** splash lane-B ANE/host rust_perf five (incoai/splash @ `cabbad27`, Research 345 lane B, Plan 369): rust_perf 322→327 (entries_74 — the memory-layout, split-calibration, lost-breaker, writeclass-partition, spin-degrade laws, all suggestion-NotBenchable); fixtures 5/5.

## 2026-11-13 — guard Layer 9 LANDED: the bin-target feature-combo compile gate (issue 231, `3c6359ea`) + housekeeping repairs

**231.** The Layer-9 gate (two scripts + guard wiring): every bin target's `required-features` set compiles under the DEFAULT posture — a required-features row naming features the bin's own build never enables compiles the binary to nothing; a narrower-than-workspace feature set downgrades the shared artifact. Allocated + closed in-commit. En-route: the run-250 frontier-snapshot row recovered (`f0d93666`), the plans checkbox hygiene pass (`e2623335`), the pins-file gate re-verified post-revert by the integrity-check lane.

## 2026-11-12 — Issue 229 CLOSED MEASURED-NEGATIVE + removed: PUCT selection withdrawn per the pre-registered decision rule (`66721278`, plan 368)

T1–T5 executed to the full pre-registration (verdict AGREE ×2 + round-1 REVISE, session a8204575). The cell: dose-response monotone (c=2.0 catastrophic +84.7% even at the oracle prior — c=0.2 the only measured-good dose, now the named hard ceiling); thin-phase regret crossover located (bar first clears at ρ* ≈ 0.544, linear interpolation); falsifiers with teeth (shuffled-prior control +103%, Entropic separation clean). The raw G2 read (+39.6%) was a forking-paths read the verdict refused; the round-1 folds (the ρ̂ instrument `examples/rho_real_stream` — Spearman +0.24 / Pearson +0.31 at N≥3, selection-bias-inflated UPPER bound; locator cells ρ ∈ {0.4,0.5,0.6}) resolved ρ̂_upper ≈ 0.31 < ρ* 0.544 ⇒ **NOT PROMOTED, §8 WITHDRAWN** — variant, scoring path, builder, constants, both harness binaries removed; BetaPosterior stays default; no zombie mode. **Re-open = a real prior ≥ ρ* ≈ 0.54 on the deployment stream (the named candidate: the seat-rerank head, Bench 119), in a NEW pre-registered cell at the c=0.2 dose ceiling — never a re-flag.** Durable: the crossover-law pricing + the ρ̂ instrument (kept as the re-open's first read). Goat-audit row RECORDED NEGATIVE (Research 396 §7). Lease folded: amo-idle-i229.

## 2026-11-11 — Issue 223 CLOSED + the fmt gate LANDED: rustfmt style-2024 is now drift-gated (guard Layer 8, `186661be8`)

T4 (the gate question, parked owner-gated) decided per the 2026-11-11 gating decree via delegated-owner verdicts: **AGREE `95ae0195`** (the decision of record, 7 binding conditions: one machine map; edition from Cargo.toml never hard-coded, never `cargo fmt --all`; inverted tripwires on record classes; blindness floors incl. missing-rustfmt blocking; sentinel untouched; drain list empty + only shrinks; AGENTS/README pointers) — plus a second session **REVISE `e2c0b216`** whose three corrections are folded (same ADOPT core). Landed: `scripts/fmt_gate.py` (batched per-chunk rustfmt `-l` — per-file spawns measured 6–17 min whole-tree, batching 42.8 s quiet / 29 s warm; per-file redo attributes refusals to their file), `scripts/fmt_exclusions.txt` (measured per-class adjudication: dot_per_row/.benchmarks/.proofs entry-dirty → tripwire ARMED; corpus/fixtures measured entry-clean-legitimate → notripwire + git history as the post-entry detector; sec/fixtures row ADDED), guard Layer 8 (sentinel untouched), AGENTS §Formatting + README pointer, 9 post-sweep drift files formatted, drain list started EMPTY. **Provenance violation found + fixed: the T3 sweep `0d7c97eb` had reformatted `src/domains/sec/fixtures/b345_fixtures.rs`** (executed-provenance; the map missed sec's path shape) — diff proven format-only, pre-sweep bytes (`a95e8c26`) RESTORED, tripwire reads it dirty again. Collision adjudication: the claim holder zed-m3-i223t4 woke at its own timed wake mid-cycle and landed the verdict half while the continuation thread (zed-a647854c) landed the gate — coordination mail both ways, the implementation yielded by the holder, ONE landing, no dueling verdict re-runs. Session: zed-a647854c@m3, 1794461335.

## 2026-11-11 — Bench 149: the plan-633 T3.2 G3 re-run under the issue-994 tie rule — ALL THREE pre-registered bars PASS

The Bench-148 store was LOST (windows never committed; m3's working-tree `.refine/` dirs gone from every probed box) — the cell's own growth loop rebuilt the store on amo: adoption-armed fix sweeps over 8 repos (64 rows / 51 accepted / 13 rejected / 17 tags; five sweeps landed as `fix:` commits in viewbridge/reflexer/dapps/neuron-db/rethink; kat/deployer/instinct revert-only). Under the T3.1 strict-`>` tie rule: (1) the α=1 endpoint tie class is EXTINCT (zero-rejection windows hold REFUSE through α=1); (2) zero tie-PROCEEDs at the default α; (3) every accepted-carrier demote REFUSES. `adoption_gate` stays opt-in — the instrument's aggregate G3-b/c/d lines still fail on mechanisms OUTSIDE the T3.1 registration (interior α-crossovers — evidence-driven, next-cell pre-registration material; thin-window noise fragility unchanged; abstain path unexercised). Instrument gained the α-flip crossover disclosure (report-only, bars byte-identical). Two runs byte-identical. Record: `.benchmarks/149_plan633_t32_g3_rerun_fresh_windows.md`; plan 633 T3.2 adjudicated + lease folded. Sessions: katgpt-rs-33@amo, 1794417000.

## 2026-11-11 — cargo-refine 0.5.0 FIRST PUBLISH to crates.io (issue 221 P3) + the site flips to the Cargo lane (P5)
## 2026-11-11 — Batch 350 LANDED: the 0sec-labs/0 sec-corpus distill (Plan 356 / Research 388, `29fc2aa3f`)

sec 51 → 56 (five suggest-only, ALL-ANNOTATED): `sql-identifier-interpolation-unallowlisted` (the corpus's FIRST SQLi rule — the identifier-position two-regime law, "you can't bind an identifier") + `predictable-rng-for-secret-material` + `ecb-block-mode-selection` + `jwt-alg-family-confusion-allowlist` (the DISABLED-vs-WRONG-allowlist adjudication in-rule) + `untrusted-content-interpolated-into-prompt` (the R6+R7 conjunction's lone survivor; NO new SecFamily) + the weak-hash co-occurrence rider face. 0sec-labs/0 @ `f7020eb2`; 6 recorded drops (R5 SSTI = an attack playbook, R7, 4 routing/annotation classes); fixtures 16/16 executed pre-entry; gates green (default 3842/0 · sec 4248/0 · clippy −D ×4 · retrieval floors 29/0 no re-pin · pins_manifest + prose same-commit · score-bench FLAT); release-set binary not owed (sec ∉ RELEASE_FEATURES). The plan's owner-GO wait DISCHARGED per the 2026-11-11 gating decree (delegated verdict AGREE, session 6a5380ae). Session: zed-m3-b350.

## 2026-11-11 — Issue 224 T1–T4 + Issue 226 CLOSED: index_cache PROMOTED to the release set (`09ee1a61`)

The per-run matcher rebuild (~1.3 s of a 1.37 s warm run) is now cached — opt-in `index_cache` (224 T1–T3): content-addressed on-disk snapshots keyed blake3 over the resolved corpus entries + retrieval config + embedder id + format versions (the leased epoch number deliberately excluded), corrupt/stale entries refuse loud and rebuild (ndb primitives first: `90ab1ba` batch index, `7e98f4a`/`658b3f5` digest-before-parse snapshot wire), per-user auto-corpus stamp (T3). T4 GOAT: G1/G2/G4 PASS, G3 FAIL as written (cold +69%) → delegated verdict restated G3, filed 226 → store-after-print + byte cap `RIIR_REFINE_INDEX_CACHE_MAX_MB` (default 256) + LRU; G3 re-cell PASS (+1.4% cold / −46% warm), corroborated ×2 (zed-9050d127's parallel cell +2.1%/−46.7%). T4 promotion: the release trio moved in lockstep (build_stamp/release.yml/manual_release.sh; Cargo/AGENTS/README rows flipped) — release set only, not bare Cargo default (the `latent_retrieval` implication; the span_shape_dispatch precedent). Demote `RIIR_REFINE_INDEX_CACHE=0`. Ships with the next release — 224 T5 (the riir-dapps hero-timeline re-capture) rides the release cut (owner credential lane; the publish itself is `cratesio_publish.sh` + owner token). Sessions: zed-amo-i224 (224) · zed-9050d127@amo (226 T1–T3) · katgpt-rs-33@amo (226 T4).

## 2026-11-11 — cargo-refine 0.5.0 FIRST PUBLISH to crates.io (issue 221 P3) + the site flips to the Cargo lane (P5)

`cargo install cargo-refine` is live: published from `origin/develop` via `scripts/cratesio_publish.sh` (registry-mode gate GREEN on amo — zero path deps, release build, package list 661, dry-run ✓; owner Touch ID, `p1-cascade` token), unblocked by katgpt-core 0.5.0 (katgpt-rs Plan 635: 414 → 278 features). refine.riir.ai install tabs by lane (riir-dapps `82b9cad`, gen2 `ffe5cf1b`); dist/tap/bucket carry the crates.io notice (`6133242`/`d2dba2e`/`8a6ec59`, templates `8fa2b35b`); BOUNDARY's "source secrecy" invariant replaced by the two-lane Distribution invariant. Patch 0.5.1 same day (issue 225: the crates.io lane marker — `--version` stamps the published commit + names the lane, the update alert gains the cargo-install route; `bbcf719e`+`191ddfa9`; install smoke green, `upgrade` routes to cargo).

## 2026-11-11 — Issue 216 CLOSED + PROMOTED: span_shape_dispatch rides the release set (Bench 144 T4 PASS ×2)
Issue file removed at this commit; full record: `.benchmarks/144_codegram_span_shape_dispatch_landing.md`.

## 2026-11-10 — issue-994 consumer half: the adoption gate's tie demote now REFUSES (producer flip, ties → incumbent)

The producer primitive flipped (`katgpt-rs` `TIE_GOES_TO_CHALLENGER = false`, delegated-owner AGREE round 1 session `4f46f545-8eb9-433f-a10a-e775957bff06`; the comparison is SELECTED by the constant — a plain `&&` would have disabled adoption entirely): ties are no-evidence windows and KEEP the incumbent, decline-first; strict improvement adopts unchanged. Consumer surface: only `demote_verdict` maps the decision — the all-rejected 0=0 tie demote (Bench 148's measured default-α harm) now refuses; readmit/seat-swap decide on `repeated`, unchanged. Landed: `src/adoption_gate.rs` refusal-predicate doc + the `adoption_gate_gates.rs` G-flip pin (Refuse, comment rewritten — decline-first correct, not a regression) + the header fixture-name row; `g1_demoting_a_pure_reject_adopts` still green (1.0 > incumbent, strict); `adoption_g3_cell` example builds clean. Pre-registered bars for the next G3 re-run live in katgpt-rs plan 633 T3.1. Pre-existing (NOT this lane's, disclosed): 4 clippy warnings at HEAD in `approx_constant.rs` ×2 + `rust_perf/corpus/tests.rs` ×2 (pedantic-implied; B349-era files, untouched here). Session: zed-m3-i994@m3.

## 2026-11-10 — #2968 lane: run-7 freeze + G-PR2 CLEARED (AGREE at `e289bc6`) — the send awaits the owner's G-PR4 go

The sccache backend-backoff PR (bench 128 / issue 218) finished its whole pre-send pipeline in one night: round-2 verdicts from BOTH sessions (213ab38b + fa1243e7) merged into one fix set and landed (per-level gate + shared deadline `8547ae4`/`74d2648`, the drop-guard timer race + Any-downcast revert `cdf65b0`, the run-6-caught Full-mode reset fix `150885e`, the client-side `get_raw` gate `30f9af0`); run 6 (battery) discarded honestly — its functional catch was real; run 7 = the freeze bench at preflight PASSED load=1.96 (two load-58/34 REFUSED probes recorded first): standalone 33.483/4.299/33.482 (7.79×), chain disk,webdav 33.658/4.589/34.209 (7.34×), invariants exact (timeouts=32 every arm, hits=16 through the outage, 3 outage GETs, `L0 (disk) timeouts:0 hits:16` / `L1 (webdav) timeouts:3` verified against raw stats JSON); body + SVG re-frozen at run-7, B1 re-closed (the "16 new tests" catch — the patch adds 17, 638+17=655 matches the gate); round-3 verdict (session 6b90f309) REVISE on 2 stale comments only → fixed `e289bc6` (comment-only delta, patch regenerated + apply-verified, clippy ci.yml:19 zero with the green-zero defended) → round 4 #Verdict AGREE, G-PR2 CLEARED. Three should-fixes recorded not-blocking (generic `gated<T>` helper, disk-share doc clause, "first probes" wording) for the maintainer conversation. Remaining: the owner's G-PR4 go (+ B9/B11 re-checks at push time). Commits `684d47bde`/`8989bad82`/`aa9b7f23a`; record dir `.benchmarks/128_mozilla_rustperf_day2/` frozen at `e289bc6`. Session: zed-m3-i218.

## 2026-11-12 — Batch 351 LANDED: the foxguard sec transcription (Plan 361 / Research 394, `15cbe3a5`) + the 227/228 fidelity close-out (`7aa938d1`, `90b99aec`)

sec 56 → 61 (`fixtures/b351_fixtures.rs`): the 0sec-labs/foxguard v0.14.1 distill (MIT OR Apache-2.0 @ `fbeab16`) — `sql-query-value-interpolation-unbound` (the VALUE-position sqlx half, bidirectional adjudication vs the B350 identifier rule) + `quantum-vulnerable-primitive-selection` (the PQ family seed: skip list, leading-word boundary law, CNSA 2.0 table; fires at home on the SSH Ed25519 surface) + `regex-backtracking-engine-untrusted-pattern` (the regex-crate-linear anti-regime) + `server-connection-without-read-timeout` (the slowloris law; per-CONNECTION vs peer-KEYED adjudication) + `open-redirect-unvalidated-target` (the route-name safe half + the constant-binding law); the R6 program-identity face + the jwt decode-without-verify honest drop; four new families seeded. Yield arc: the amo-zed-b351 lane claimed 9074fb0a, yielded unpushed to the later-pushed claim (e4289cff — the push-is-the-arbiter law), and the landing beat the verification lane's must-fix mail by ~40 seconds (a race, not an ignore). The close-out: issue 227 (D1–D7 — block descent in all four stmt-walking proposers, R3 explicit-path precedence, the R1 const-binding suppression implemented, ROUTE_BUILDERS aligned to the source five, byte_range spans, the F1 identifier-vs-value fixture pair, dead stub; fixtures 21/21) + issue 228 (D-a the feature-gated decline arm asserting unconditionally, D-b the no-default unused-macro allow, D-c the index_cache clippy trio, D-d the all-features posture — the dual-net overlap guard's 5 test skips + the kernel_route_narrow store-skip made posture-aware; all-features 5073/0 was 8 failures). The landing's T6 missed the README sec prose row (56 stale) — repaired same-commit as 227; pins manifest+prose agree; retrieval floors 29/0 re-held; score-bench run 246 appended (gen-1 SATURATED); release-set binary not owed (sec ∉ RELEASE_FEATURES, build_stamp verified). Sessions: amo-idle-i361-cargo (the claim holder) + zed-7423d19b@amo (the verification/close-out lane).

## 2026-11-10 — Batch 349 LANDED: the encoders rust_perf distill (Plan 360 / Research 393, `78e5b3113`)

rust_perf 312 → 314 (`entries_71`): `deferred-integer-lane-pooling-per-row-exponent` (MEASURED ParetoDominant 9.35×/9.28×/15.9×, allocs n→0) + `incremental-prefix-hash-wordpiece-scan` (MEASURED ParetoDominant 1.73×/2.01×/4.30×, allocs 0/0) + the pre-named rider-face fold on `ascii-run-swar-block-skip` (candidate 3's atoms owned); fixtures 9/9 executed pre-entry (three self-caught fixture defects: the u16 lane bound off-by-one — 257·255 == u16::MAX exactly, LLVM eliding the naive temp until black_box, the overlong UNK shape); gates all green (clippy ×3, retrieval 29/0 both lanes no re-pin, pins_manifest + kernel witness + health_views same-commit), score-bench #238/#239 FLAT, freeze not owed (zero clippy delta); release-set binary rebuilt + installed (`build: 78e5b31134da`, the charitable set per build_stamp). Claim `825afd9e4` (restated in the snapshot landing row — `e7e661eba`'s shared-file race deleted it) discharged. Session: zed-m3-b349.

## 2026-11-10 — Issue 192 CLOSED + removed: the public-goods pivot is LANDED; the tracker's own header said it dies on completion

All directives executed or housed: MIT on disk (`license = "MIT"` + LICENSE verified 2026-11-10); CLI surface SHIPS (join/leave/rank/info/upgrade verified live; `corpus`/`update` PARTIAL → issue 203, landed per AGENTS.md — every points-bearing build); GAP 10 vocabulary law landed 2026-11-06 (`--mine`/`--unmine` REMOVED, join/leave is the surface); GAP 11 crates.io = issue 221 (live lane); freeze residue + seal moat posture landed (T16.7/T16.8). Residue has named live homes: websites Phase 2/3 = Plan 324; page-prose class = riir-dapps 157; adoption-gate intake = issue 220. The durable model lives in Proposal 025 §"The points plane in full" — the file was the TASK TRACKER, removed per its own noise-reduction note; `mozilla_grant_readiness.md`'s inbound link repointed to HISTORY in the same commit. Claim (zed-riir-docs) expired 2026-11-03, folded. Session: amo-idle-i1191mid.

## 2026-11-09 — Batch 345 LANDED: the LocalSR distill (Plan 357 / Research 389; content carried by `a95e8c265`, record corrected `91b9f2c41`)

rust_perf 307 → 312 (`benchmark-spread-above-threshold-reports-unstable` + `macos-pressure-reads-footprint-not-rss` measurement-honesty pair + `slow-consumer-latest-value-single-slot` tokio +1 + `untrusted-download-verify-then-atomic-install` + `ui-event-stream-sampled-gate-terminal-forward`) + sec 50 → 51 (`execution-artifact-trust-ladder-before-deserialize`) + kernel_opt 1075 → 1076 (`accelerator-backend-first-tile-acceptance-gate`); HerRei/local-upscale @ `cf6f8b55` MIT; every rule bench_spec None (the metric-mismatch class). The batch content was swept into the sibling 221 lane's commit by the shared-index race — verified byte-identical, the landing record corrected in `91b9f2c41`. Session: zed-m3-localsr-b345.

## 2026-11-08 — Batch 342 LANDED: the harness-adapters/safeagents sec distill (Plan 352 / Research 385, `23155b1da`)

sec 48 → 50: `credential-material-in-command-argv` (SensitiveData — the EXPOSURE axis; the fix is the TRANSPORT, never a cleaner argv) + `egress-control-bypass-flag` (InputValidation — the CONTROL-DEFEAT axis) + 2 count-neutral faces on the spillway `read-output-trust` host (host-sanction-provenance + authored-only scoping); candidate 3 honestly dropped at authoring. huggingface/safeagents @ `0de8e22d` Apache-2.0 + atif-scan @ `0228cd9d` MIT — the agent-egress-guard family's SECOND source. Landed from the 4090 (en-route: the standing zero-risk reclaim freed 49G on E:, the B337 reuseaddr prose repaired, B341's missed fixture committed as addendum `bfb66cd3a`). Session: shikuwa-4090-b342.

## 2026-11-08 — Issue 198 CLOSED + removed (noise rule): the outcome poller fired — #2977 MERGED, ledger updated, post-mortem lives in issue 218

PR #2977 (the CACHEDIR.TAG goodwill PR) merged 2026-11-07 12:31:11Z by sylvestre (`907230be`, API-verified) — already recorded in the [bench 127](.benchmarks/127_mozilla_wetrun/README.md) ledger's MERGED poll row + the accept-rate table, and the failure-class post-mortem moved to issue 218 when it was filed the same day, so the file carried zero remaining obligations. The six-round arc stays in git history (the file's full life: `git log --follow -- .issues/198_mozilla_outbound_pr_wetrun.md`). Same commit: issue 190's stale T14 checkbox ticked (regular bar LANDED 2026-11-01 bench 123; strict bar owner-gated by the 2026-11-04 D3 verdict, status quo kept — no lane work remains).

## 2026-11-07 — Issue 214 CLOSED + removed: the kernel pregate's `@compute` needle fires (fold fix), KEPT after G5 PASS (Bench 143)

T1 `8e781fce0` (ASCII-letter-only fold; `@` rides in `NEEDLE_FIRST_BYTES` as itself; pins `at_compute_needle_signals_alone` red-before/green-after + `lone_backtick_never_signals`), T2 census `examples/kernel_pregate_census.rs` (registered walk 0 file flips / 72 span-seat self-matches; riir-shader/mmorpg-render 0/0; riir-gpu UNSEEN on m3/amo/4090), T3 G5 on bmo via the amo jump — OLD vs NEW fold, 3 interleaved rounds, added p50 ≤ 0.025 / p95 ≤ 0.403 ms/file, all PASS ⇒ `@compute` stays in `SIGNAL_NEEDLES`. Instrument: `g5_cost_math.py --code-axis` (the feature-delta guard INVERTS for a source A/B — stamps must be identical). Bench 131 annotated (appended) with the corrected effective set. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 213 CLOSED + removed: `shader_perf` PROMOTED to default + the shipped release set (DomainMask path gate; Bench 143 G2 + G3 PASS)

T1/T2 the `DomainMask` path gate (the Issue-145 `applies_to_path` contract applied BEFORE retrieval — `.rs` spans no longer pay the shader/docker/dist indexes; the needle-set design superseded pre-measurement), T3 G3 PASS `c56c11e6` (4359 external spans, applying domains rank-1 byte-identical) + G2 PASS on bmo (added p50 0.086–0.170 / p95 0.798–0.973 ms/file vs Bench 140's 1.10–1.28 / 5.30–5.92, all 3 rounds; the amo jobs were cancelled unrun — Bench 143 is the only G2 record). T4: `default` + RELEASE_FEATURES + release.yml (build + licenses) + manual_release.sh in lockstep. T5: ndb Issue 643 closed NO-promotion — `sec` stays opt-in on its own Bench 140 cost axis (no latent-leg shortcut). Session: katgpt-rs-f5.

## 2026-11-07 — Issue 215 CLOSED NEGATIVE + removed: budget-gated try-next-on-compile-fail refuted at G0 on BOTH pools (Bench 142)

G0 census, full populations (405 v2edit + 29 score-bench): `heal_with_pool` pools differ densely (0.844 / 0.966) but STRUCTURALLY — corpus snippets don't merge; the proposer member (appended last, idx 4–5) is the one that compiles → try-next K≤4 recovers 2/405 (`74c1c86e`); the production seat-lane rule-book pool (`bin/heal.rs`, builder factored to `LatentMatcher::seat_rule_book_pool` unchanged, `01fb2c1f`) differs 0.235 / 0.172 and try-next recovers 2/405 at ANY K (a failed first pick nearly always means an all-fail pool). G1–G4 never run; the outcome harvest would teach only the known "proposer compiles, snippets don't". Not shipped: a proposer-first pool REORDER (341/342 oracle-reachable at 1 compile) — no production consumer picks by pool order (seat presentation cap 8 ≥ width 6) and it would move frozen-pool BLAKE fixtures for zero measured gain. **Re-open trigger:** a consumer that picks from `heal_with_pool` BY ORDER (or a measured seat position-bias) → pre-register the proposer-first arm. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 211 CLOSED + removed: the huacnlee/cargo fork DECLINED, blaze FAIL (Bench 138/139)

Pilot measured: fork worktree amortization real only at dep-heavy scale (sge 6.95× on the 2nd worktree) with a 2.0×/3.3× first-build tax → crossover at the 3rd worktree; sccache no wall gain; the CARGO_TARGET_DIR hazard reproduced and NOT prevented by the fork (Bench 139 Part A `c26f9690`); blaze 0/14 valid arms (Part B); sha-law verified-negative on both cargos (`3f37c4a5`); hygiene residue `b43a3c32` + ndb `04fc3c8`. Delegated-owner verdict 4785a7a0: DECLINE, `cargo-hc` uninstalled. Moot rows (pre-registered adoption bars, 4090 install) dropped with the decline; the first-build-tax repro (amo `200b5b44`, curiosity-grade) moved to Bench 138 §Anomalies. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 209 CLOSED + removed: the c′ referee is a STANDING read, not a task (`.docs/10_self_evolve/corpus_referee.md`)

T1–T5 landed `a6eb6be0` + `a7307895` (certificate + telemetry/DiD state machine + `corpus_diagnose --referee/--enroll`, case #1 `hashmap-with-capacity` @ ac280021 enrolled). T6 was the only open row and it is passive accrual (last read 2026-11-07: PENDING BelowSupport 2/30, batches 3/8, controls 8) — moved to the doc's enrolled-cases table with the operating runbook; a verdict (PASS/FAIL at n ≥ 30 or UNDECIDED-by-starvation at 8/8) is recorded there + here. Session: katgpt-rs-f5.

## 2026-11-07 — Issue 200 CLOSED + removed: the root-package workspace + fixer/trainer tier crates landed; owner acts moved to Plan 335 P2.0

C1 `4f2de6e80` (workspace + tier stub crates + Layer 5t + BOUNDARY tier law) + C2 `18ba1e644` (`fixer_regate` → fixer crate, `kat_drain` → trainer crate, surface repairs); tier KAT surfaces default-OFF. The three remaining rows were owner acts only (fixer bin name → Dist artifact under it; TUNA point-weight table, owner-armed per Proposal 025) — carried verbatim into Plan 335 as P2.0 with the design notes (onboarding UX, self-host runbook, native-only tier bins). Session: katgpt-rs-f5.

## 2026-11-06 — Batch 340 LANDED: the SPILLWAY sec+rust_perf distill (Plan 349 / Research 381, `206a9ebf1`)

rust_perf 302 → 304 (`paired-closer-precollect-gates-lazy-wildcard` — the closer-existence GATE over the lazy-wildcard scan, measured ladder 6.3×→1655×, the faked first-draft adversary caught by the fixture's own census + `rare-delimiter-anchored-token-scan` — the ANCHOR over the per-start scan, run-pole ~5e4×, the DENSE anti-regime 0.75–0.81× carried in-rule) + sec 46 → 48 (`removed-span-veto-outscopes-recovery-path` + `read-output-trust-inherits-argument-taint`); saintmachines/spillway @ `0fc9f55f` — the corpus's FIRST agent-egress-guard source; every quote byte-verified at the pin, zero corrections; T9 outbound-PR deferred (the fix is the law's restructure, in-rule). Landed via worktree rebased onto B337's `441105845`. Session: zed-m3-b340.

## 2026-11-06 — Batch 337 LANDED: the jitengine MLX/Metal kernel_opt + sec conversion (Plan 346 / Research 376, `441105845`)

kernel_opt 1068 → 1073 (`verify-parity-position-pure-grid` GOAT lead + `compiled-vs-eager-per-op-exactness-admission` + `gdn-state-snapshot-per-position-verify-early-exit` + `command-buffer-declared-input-pacing` + `compute-experts-before-router-lookup-fixup`, +5 count-neutral faces on their owners) + sec 45 → 46 (`conditional-reuseaddr-after-liveness-probe`); skydiscover-ai/jitengine @ `2c34508d` Apache-2.0; T0 caught FIVE record corrections (quotes re-verified at the pin); fixtures 6/6 executed pre-entry; score-bench #231 FLAT. Session: zed-m3-b337.

## 2026-11-06 — Issue 212 CLOSED + removed: `ruliology_search` promoted to default; `sec` + `shader_perf` FAIL the G5 cost leg and stay opt-in (Bench 140)

T1 `5f985649` (generic `scripts/g5_domain_cost.sh` + shared `g5_cost_math.py`, `kernel_goat_g5` stamps `compiled_features`, G3 arm takes a feature), T5 `76b6af81` (elo_k_eff comment re-pointed to `280f15766`; shipped-binary inert EMA learning half disclosed), T2–T4 `615744da`: sec added p50 1.95–2.16 / p95 9.18–10.31 ms per file, shader_perf p50 1.10–1.28 / p95 5.30–5.92 (ceilings 1.0/5.0, all 3 interleaved rounds FAIL; G3 byte-stable both) — axis: the domain corpus joins every `.rs` span's matcher fan-out (lever: a pregate/scope, `.wgsl`-only for shader). Measured on amo under load (bmo offline, preflight REFUSED — disclosed in Bench 140); a quiet-rig re-run is the open confirmation if a scoping lever is attempted.

## 2026-11-06 — Issue 210 CLOSED + removed: the `fix`-verb docs sweep is workspace-complete; `--fix` stays a quiet alias (no hard removal)

The last rows landed: mmorpg-remake `8fec50de` (was blocked on sibling WIP — landed from a clean develop worktree, the sibling branch untouched) + three repos the original list missed, found by the closing workspace grep: riir-ledger `f4f5bfa`, riir-llm `b1ccdb3`, riir-mmorpg-examples `d0631a2`. Re-grep: zero AGENTS.md rows teach `cargo refine --fix` (only `*-i172` scratch worktrees + dated records). The deferred `--fix` hard-removal (owner-gated #OwnerGate 1) is DECLINED, not deferred: the removal buys nothing (the flag is already untaught, the parser alias costs one arm) and breaks every pinned script/muscle memory — `--fix` stays a permanent quiet alias. Session: katgpt-rs-18.

## 2026-11-06 — Issue 191 CLOSED + removed: the kernel_opt GOAT gate is fully passed and the domain is default-on (via kernel_pregate)

Every pre-registered bar now holds: G1 248 green / 0 FAIL (Issue 193 repairs), G2 GPU-host median 1.3774 ≥ 1.06 (Bench 135; the CPU-portable axis closed with disclosure per the 11-04 D1 verdict), G3 byte-stable (`2ff3c0a61`), G4 structural, G5 utility 15/15 + cost cleared under the pregate posture (Bench 137, p95 3.99/3.44 ≤ 5.0 confirmed alone). Promotion shipped as `kernel_pregate` (25d90f2b — implies `kernel_opt`; scan-first scoping, so non-kernel files pay no latency); the stale "not promoted" `kernel_opt` Cargo.toml comment rewritten in the closing commit. Standing harnesses stay: `kernel_goat_g1`/`g2` examples + `tests/kernel_goat_g1_smoke.rs`. Session: katgpt-rs-18.

## 2026-11-06 — the kernel pregate + kernel_opt PROMOTED to default + the shipped set (Issue 208 CLOSED + removed; owner call)

Owner call, verbatim: "any gain no perf hurt must enabled by default, dont make good goat sad" — the Bench-137 composed posture (GATE+SCOPE+LINE_CAP=2+QUERY_TEXT_CAP=2048; fence cleared 1.07× headroom confirmed alone, floor 15/15) ships as the in-code defaults: `kernel_pregate` joined the crate's default features (implies `kernel_opt`) and the release set in lockstep (RELEASE_FEATURES + release.yml build line AND licenses line — dep:regex enters the shipped license graph — + manual_release.sh, pinned by the build_stamp tests, all green); the three envs became DEMOTE-ONLY (exact literal `0` restores each axis's pre-promotion behavior byte-identically; 4/4096/1024 remain accepted tunings). The 109/664 rank-1 flip class is disclosed and accepted by the same call (census 462→538/1061 cited; the non-lossy complement stays riir-neuron-db Issue 642); the real-corpus kernel-GOAT validator stays open as hygiene, not a blocker. Gates at the landing: default lib 3434/0 · flag-OFF 2352/0 · clippy −D clean (2 doc-backtick findings fixed by the rulewright, compile-gated) · build_stamp 14/14. Issue 208 removed per the noise-reduction rule (git history is the durable record). Consuming session: zed-m3-kernel-promo.

## 2026-11-05 — Batch 331 LANDED: the hindsight round-2 pool (Plan 339 / Research 368 + addendum, `40e05c069`)

rust_perf 297 → 298 (`batch-retry-ladder-classifies-failure-before-permanent-state` concurrency — classify FIRST: PROPAGATE a provider control signal at first sight, FAIL_FAST a deterministic failure, the bounded ladder for transport-shaped only) + sec 44 → 45 (`externally-authored-edits-by-id-not-counted-index` — an index the author counted from a rendered view cannot be range-validated into correctness; address by a COPIED id, validity is identity membership, never range membership); vectorize-io/hindsight @ `841979df`; pool candidates A/B confirmed drops citing Research 368's own Drops rows. Session: zed-m3-r2pool-b331.

## 2026-11-05 — Issue 191 T6 EXECUTED + CLOSED: the GPU-host G2 re-gate PASSES (Bench 130 prereg → 133 sources pin → 135 run; lease closed in-window)

The 4090 exclusive run (`67fbe2e7`; the first attempt `a419844b` FAILED AT BUILD — zero timed chunks, no prereg violation, the toolchain alignment fixed + retried same-session): correctness 23/23 PASS on CUDA, 23/23 measured (MIN_MEASURED_PAIRS=12 satisfied), **leg median 1.3774 ≥ 1.06 → the G2(GPU-host) leg PASSES**; thermal clean (49 °C idle/31.4 W → 51 °C load/122.7 W); per-rule regressions recorded, never pooled (8 pairs < 1.0: P121-A 0.0127×, P117-C 0.1219×, P125-A 0.2441×, P136-A 0.4949×; wins P135-A 459×, P134-A 44×, P112-A 39×, P138-A 37×). Both G2 legs now closed (CPU tranche-median 1.0000 disclosure stands, never re-run; the GPU-host leg the 11-04 D1 verdict re-opened is measured). `kernel_opt` STAYS opt-in: the re-campaign remains blocked on G5-cost only (Bench 129/132). Lease `zed-m3-i191t6` closed `b5ecb3456`; scratch cleaned both boxes. The 131→133 dual-allocation collision (the pregate prereg took 131 first) resolved by FIRST ALLOCATION `3d5aff179`, sources renumbered 131→133, bytes + digests untouched.

## 2026-11-05 — Issue 208 T1–T3 LANDED: the kernel pregate (Bench 131 prereg → Bench 132 run) — median leg GREEN, p95 leg FAIL, the fence stays UP

The Bench-129 named lever (b), owner-directed: `kernel_pregate = ["kernel_opt"]` (default-off) — file-level recall-biased kernel-signal detector (`.wgsl` always; `.rs` by the pinned needle set) gates the kernel domain's fan-out, ±24-line span scope inside signaled files, `--domain kernel` bypasses, detector cost counted in every ON arm. Bench 132 (Bench 131's preregistration executed, `8582b176a`): added p50 **0.191 ms (GATE) / 0.036 ms (GATE+SCOPE)** vs the flat 33.127 — the median leg flips GREEN for the first time (173×/920×) — but added p95 **FAIL 122.5/92.4 ms vs the ≤ 5.0 ceiling**, utility floor HOLDS 15/15 both arms. Fence verdict: FAIL — `kernel_opt` stays opt-in; issue 208 T4/T5 ticked, the per-span cap lever (a) promoted to T6 as the active path (lane OPEN, claim zed-m3-i208pregate exp 11-07).

## 2026-11-05 — Issue 207 RESOLVED same-session (option b): the narrow posture gets its own blended floors — the silent-drift hole closed

Found by the Issue-191 T7 validation, reproduced on CLEAN develop with T7's files reverted (byte-identical ratio both states — the adoption is retrieval-neutral). The narrow posture (kernel_route_narrow, the Bench-126 replication-only lane) labels its OWN population (172 spans vs the flat 142) and no pinned suite runs its gate, so the corpus growth since the Issue-196 pin (B323→B333) spent the flat constants' margin UNNOTICED: blended top-3 measured 156/172 (0.906977) vs the flat pin 129/142 (0.908451). Fix (option b, the structural one): `mod floors` cfg-split — narrow `BLENDED_TOP1/3/5` = 149/155/157 of 172 (measured − ONE span, the Issue-063 convention, full attribution in-code), else the flat 123/129/131 of 142; the per-domain asserts (clippy/perf/kernel) cfg'd to the flat posture only — at narrow they are disclosure rows (flat-population constants over a different labeled set; the routed pool's structural rank-1 loss is Bench 126's own R2 finding — pinning them narrow would encode the refused lane's deficit as a floor). Gates: narrow 1/0 (was 0/1) · flat 1/0 · retrieval battery 27/0 · clippy −D ×2 postures. Residual disclosed: no pinned suite runs the narrow gate (the drift hole itself) — re-arming a suite row is the owner's call. Issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-05 — Issue 191 T7 EXECUTED: the scratch-reuse twin landed, the G5-cost fence re-measured and still FAILING (Bench 129; promotion stays refused)

The riir-neuron-db Issue-642 twins (`retrieve_for_scoring_into` / `RetrievalScratch` / `DiverseScanScratch`) adopted into the per-line suggest loop (`77f7e46a9`: `SuggestScratch.retrieval`, `retrieve_scored_into` routes the scratch twin; the Issue-196 narrowed index + its diagnostic test updated; byte-identical by contract test and by measurement). Floors held at every standing posture (latent_retrieval 3036/0 · kernel_opt 3390/0 · narrow 6/0 · clippy −D ×4). Bench 129: added p50 33.127 ms flat / 37.306 narrow vs the ≤ 1.0 ms fence — the lever is −9%/−19% on a LARGER corpus+walk (Bench 126: 36.346/45.849), the remaining cost is the per-line query mass (structural: query_for + O(N) scan per line query at 1053 rules; heal.rs-class files drive p95). Per the 2026-11-04 delegated verdict D2 the ceiling is never re-registered: the fence STAYS failing, kernel_opt stays opt-in, and the re-campaign stays blocked on both G2-GPU-host (T6, parked) and G5-cost. Next lever named (per-line query cap/batch, cheaper scan key, narrowed-at-reduced-K) — a retrieval-contract design change, owner-visible. Side finding: Issue 207 (the narrow-posture blended top-3 floor decayed pre-existing on clean develop — byte-identical with/without T7). Validated in worktree `riir-refine-i191t7` (the shared tree's test posture was blocked by the sibling's in-flight Plan-342 WIP, untouched; the worktree was removed after the maintained binary was rebuilt at `77f7e46a9e6e` with the complete release set through the `~/.cargo/bin` symlink target).

## 2026-11-04 — Issue 202 CLOSED LANDED + REMOVED: the traj-store score-run toolchain axis (option a: stamp fields, key unchanged)

The 197-followup landed `c4f7ccd31` (zed-m3-issues-fixall, owner reassignment "do 10", the issue-197-takeover precedent — the foreign amo claim reassigned + discharged inside its window): `ScoreRunRow` carries `rustc_version` + `clippy_driver_version` (serde-default `None` = unknown-toolchain for pre-202 rows), `From<&HistoryRecord>` mirrors the pair verbatim (new rows stamp through the dual-write tail; the jsonl side stamped since plan-329 P4-a), and `score_runs_share_toolchain` is the store-side bucket rule (exact-pair match; `None` pools only with `None`; a clippy-only difference is its own bucket). Gates: schema-identity extended (the pair rides, pinned both directions incl. the legacy no-key decode) + the pooling G1 (truth table + store round-trip + detect_saturation anchor rule, both anchor directions); default lib 2817/0 · traj battery 49/0 · retrieval 27/0 · schema+G1 3/3 at score_bench · 47/0 all-features · clippy −D ×3 postures clean. Renumber note: this issue held 198 first (`7702625e` 2026-11-03) and lost the first-allocation COLLISION to the wetrun (`531b83af` 2026-11-02; citation_weight agreed) — the wetrun keeps 198, this file renumbered 202. Issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-04 — Issue 205 FOLDED NEGATIVE + REMOVED at its pinned base-rate gate: campaign failure decomposition (LEAP × Research 649 fusion; katgpt-rs Research 650)

The demotion law fired pre-PoC exactly as pre-registered: measured over the ENTIRE blueprint era on this box — 38 campaigns across 12 repos (2026-10-27..11-03, the lane's full history; the pinned ≥20 floor met by the whole era) — **0 witnessed refusal/loop-exhausted events**; 19 at-risk campaigns (verify posture on + edits written) kept 100% of their edits with real compile checks (≥2 each); the era's entire failure incidence is **1 benign revert** (riir-refab 10-28: the loop caught a breaking edit, reverted 1, kept 3 — the machinery SUCCEEDING, nothing left for a recovery vocabulary to do). 0% << 5% fold bar under every denominator (0/20 window, 0/38, 0/19 at-risk). Witness mapping: refusal-spawn class = `posture.verify && !verify_ran && edits>0` (exact); unverified-kept subset = `kept>0 && checks==0` (strict subset); blind spots stated — the blueprint row counts checks not check-outcomes (kept-under-failed-final-check unwitnessable) and the traj store over-counts (`verified=false` = all failures incl. benign reverts — no separative power), no `.refine/misses/` queues ever harvested (weak absence). Filed from katgpt-rs Research 650 (sweep record `e7a746274`, filing commit `52126109`, verdict round-1 REVISE addressed + round-2 AGREE session `6a18619e`); the fold outcome recorded in 650 §8 (the pre-registered kill home). Sibling issue 206 UNAFFECTED (separate referee, separate failure class); its corpus-binding module-half landed same day (see the corpus_binding entry). File-removal attribution: the `git rm` deletion was swept into the sibling batch-330 claim commit `0182f9d7e` (shared-index race — this fold commit `e2188729` carries the record; the removal diff-tree lives in the sibling's commit).

## 2026-11-04 — Issue 198 close-out + the 190/191 delegated verdicts + the 198-collision renumber (issue 198 stays OPEN on the PR poll)

Mozilla outbound wetrun Phase 1 closed: mozilla/sccache#2977 polled OPEN at round-5 head `903f0be` (five rounds: the owner REVISE→KEEP slop verdict, maintainer rounds 3/4/5 fixed + replied, Claude AGREE ×2; goodwill-only per the owner verdict — outside the campaign ledger; the four send gates bind all future sends); T7 intake landed (P113 upstream-state check + P114 walk×strict-parse sec candidate); T8 executed — Proposal 022 Status + Proposal 025 self-grade evidence lines, `.raw/mozilla-heal` removed (16 GB, the sccache clone verified at the pushed fork head first). Delegated-owner verdict (session fe55a9d0, claude_code reviewer, AGREE): D1 kernel_opt re-campaign G2 = GPU-host 4090 microbench (the CPU-G2 axis closed with the tranche-median-1.0000 disclosure; the ≥ 6% bar unchanged; three pre-registration conditions now issue 191 T6); D2 G5-cost fence kept (the ceiling never re-registered; the clearing lane = the refine-side scratch-twin adoption of riir-neuron-db Issue 642 + the registered-corpus re-measure, issue 191 T7); D3 190 T14 strict bar = status quo + the wording law ("no payment or token surface; the riir-kat secret-scanner tier is present", never "zero kat crates") + the riir-kat-internal leaf-crate strict-path option; D4 190 T2 recorded CONFIRMED-BY-ACT (`aea8e270`, issue 192 v5) with delegated ratification, owner veto noted — 190 T1 ticked as bookkeeping via issue 192's owner decision. Issue 191 T3 verified LANDED while recording (`context_notes` G1 annotation + `verify.rs` verdict-store consumption). Numbering: `198_traj_store_toolchain_key.md` renumbered → 202 (COLLISION with the wetrun issue; first-allocation decides — wetrun `531b83af` 11-02 vs traj-store `7702625e` 11-03; citation_weight agrees on direction, 5 UNRESOLVED sites disclosed; highwater → 202; the plan-329 cite moved in the same commit). 192 T16.7/T16.8 ticked (both were already done on disk).
Commits: this commit; issue 198 stays OPEN on the outcome poller.
## 2026-11-04 — Issue 201 CLOSED NEGATIVE + REMOVED: the ρ-embedder alignability lane — verdict half MATCH, savings arm FAIL (riir-reflex 106/107 + katgpt-rs 978 T5)

Verdict-reproduction half MATCH (ρ_diff(struct4)=0.4657 < 0.5 ⇒ NOT-ARMED = Bench 115's recorded refusal; ranking rows measure cleanly — struct4 ρ=0.3810, 21× above the hash4 noise baseline 0.0178; 14 single-row families excluded BY NAME; deterministic ×3). Savings arm FAIL — both ledger halves at/below the 5 ms resolution bound: the d=8 transport is too cheap to gate. Commit `25832570`, revised `e02dfa35`; session zed-b860ef72@amo; lint-clean lease folded. Consumer records: riir-reflex 106/107 (Bench 172 pair + Bench 173); katgpt-rs 978 T5 carries the cross-repo verdict (T4 promotion REFUSED — the primitive stays opt-in). Issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-04 — Issue 199 REMOVED (CLOSED 2026-11-03): the heal→rulewright coin landing + vocabulary sweep — all tiers landed; one gate residue fixed next day

The owner-deprecated "heal/healer" vocabulary swept to the three coins — **rulewright** (the product), **rulegram** (the artifact), **the refinery** (the plane) — across every doc surface: Tier A refine AGENTS/README/BOUNDARY/orientation (`771e7ad15`), the heal-seat→rerank-seat rename in instinct (`1862743`), katgpt-rs skills doc-sync/build-hygiene/research (`47e71ce78`), Tier B the 41-file deep-book + five skills sweep (`f9727c207`), the fleet-wide "## Lint fixing" header act across 16 sibling AGENTS.md files (`c6d258115`, the sibling idle lane), the coin landing in riir-ai's glossary/twinarm docs (`4d185a863`), and the KAT node-tier rows ("Rulewright client"/"rulewright-proof") on the owner call. KEEP-list (deliberately un-swept): code identifiers (`HealDomain`/`HealPipeline`/`heal()`/`heal_with_pool` — API stability, a code rename is a separate owner-gated act), metrics/history prose (`heal_rate`, recorded bench rows), MAPE-K self-healing (riir-neuron-db's autonomic-loop term), the retired record file names. One residue: the sweep reworded this repo's AGENTS.md clippy_lints row ("heals" → "drafts fixes for") without updating `scripts/pins_manifest.py`'s PROSE_SITES regex — ci_feature_guard Layer 7 red 2026-11-03→11-04, fixed `2509e797` (regex rides the new wording; counts never drifted).
Commits: `771e7ad1`, `1862743`, `47e71ce78`, `f9727c207`, `c6d258115`, `4d185a863`, residue fix `2509e797`; issue file removed per the noise-reduction rule (git history is the durable record).

## 2026-11-03 — Issue 193 REMOVED (CLOSED 2026-11-01): the 65 kernel_opt fixture repairs — G1 gate clean, re-campaign path step 1 done

**Status: Resolved.** All 65 defective fixtures repaired (zero demotions, zero asserts weakened); full G1 248 green / 0 FAIL / 803 parse-only in 100.8 s, rustc 1.99.0; the G1 verdict store regenerated over the green population (`d84578aa` R6) and the close recorded with the full commit roster (`320ec193` — R3/4/5 waves E/F and the rest in the fix series 1a966e6f/a66f40a7 and siblings, all pushed 2026-11-01; lease zed-4090-193 closed). Feeds Issue 191's re-campaign path (next: the owner-gated G2-convention decision, then re-run G1+G2+G5). The file's malformed lease block (a `Claimed:` line with the close prose jammed after it — the shape `claim_lease_check --lint` reds) is removed with it.

## 2026-11-03 — Plan 329 LANDED: the Mozilla-quartet methodology port, T0b (issue 197; P4-b → issue 198)

The uniffi-checksum / sccache-mock / vet-aggregate ENGINEERING doctrines ported onto the healer (issue 197's T0b; execution reassigned to zed-m3-24c8b43a by owner directive, the amo lease superseded, agent-mail 01a19ed3). **P1** the corpus pins manifest: `scripts/pins_manifest.py` + `.benchmarks/pins_manifest.json` derived from the compiled builders (`src/pins_manifest.rs` dump test) — every count assert reads the manifest (`crate::pins_manifest::count`), the prose half gates AGENTS/README/.docs live rows, ci_feature_guard Layer 7, `--self-test` proves both red directions; first run caught README's stale "100 corpus lints" (live 112) and the kernel total's 35 duplicated re-pin sites collapsed to one manifest diff per batch (the B308 class, closed structurally). **P2** `VerifyReport.refusals: RefusalTally` (7 classes) + the `verify refusals:` roll-up + `tests/fix_verify_failure_matrix.rs` (9 arms + the two-sided completion-sentinel G1); ⛔ labeled fail-closed delta: `run_check` refuses zero-JSON output regardless of exit (the empty/garbage-success shape used to read CLEAN and keep the edit). **P3** `DOMAIN_REGISTRY` + dist/docker exemptions (deletions-only ratchet) + 5 wiring tests in `src/domains/mod.rs`. **P4-a** `HistoryRecord.{rustc_version,clippy_driver_version}` + `ToolchainVersions` capture + **generation 0 = the LEGACY UNPINNED sentinel** + the `detect_saturation` pooling split (never pool on toolchain ∨ generation); row #220 carries both versions live; the pinned row RESETS the gen-1 saturation series (1/6, honest) and an all-legacy history refuses v1 admission. **P5** audit verdict ALREADY-SATISFIED (per-entry fire+re-parse, per-rule shape goldens, BLAKE3-frozen `fixed_code`, label-drift detection — stronger than byte-snapshots; the byte lane deliberately not built). **P4-b** filed as issue 198. Gates: default lib 2807/0 · pins posture 3668/0 · matrix 11/11 · clippy −D ×4 postures 0 (three committed pre-existing lints fixed en route). Concurrent-session note: a sibling's uncommitted rustfmt-style sweep (~60 files) ran during the landing — out-of-scope files stay uncommitted; two sibling-dirty files needing lint fixes staged as HEAD+fix blobs per the shared-worktree doctrine.

## 2026-11-02 — Batch 325 LANDED: the uniffi-rs FFI-hygiene conversion (Plan 327 / Research 361; sec corpus 31 → 35)

FOUR suggest-only sec rules: `arc-refcount-across-raw-boundary` (DropLeak, the A− lead — the borrowed/consume two-regime custody law, `into_raw` round-trip suppresses, `ManuallyDrop` custody suppresses; detector `arc_raw_boundary`) · `ffi-callback-invoke-outside-lock` (Ffi — the invoke-under-live-guard cross-FFI ABBA deadlock, adjacent-distinct from `host-lock-across-reentrant-blocking-call` per the mandatory in-rule adjudication note; detector `callback_lock_invoke`) · `out-param-manuallydrop-not-maybeuninit` (Ffi — the caller-init repr(C) contract; full-write fires, partial field-init keeps MaybeUninit; detector `outparam_init_contract`) · `panic-handler-nested-catch-unwind` (PanicSafety — the handler path self-guards; detector `panic_handler_guard`). Two honest non-conversions: #5 `null-sentinel-companion-conjunction` (dropped at its own conjunction-or-demote bar — a named FFI-batch lead) + #6 `vec-promote-manuallydrop-not-forget` (thin, perf-neutral). Gates: default 2800/0 · sec 3080/0 · all-features 4466/0 (the b324-missed kernel-side rust_perf witness repaired en route 289 → 292, the B266/B271/B305 class) · clippy −D × postures · score-bench #220 FLAT (freeze NOT owed) · binary rebuild NOT owed (sec not in the release set) · retrieval floors re-pinned in-code (self-variants 35/35 top-1 — the out-param fixture's status-code return keeps it out of the catch-unwind proposer's unit-return territory; router annotation 84/195 → 85/210 at measured 90/210, the B131 sec-centroid mechanism recorded). Fixtures ORIGINAL (never uniffi source verbatim — license hygiene + binary-only rule). Claim `22ae33d8` folded to the landing commit.

## 2026-11-02 — Proposal 022 outbound fix-PR wetrun #1 SENT: mozilla/sccache PR #2977 (issue 198 open, Plan 331 — filed as Plan 329, renumbered 2026-11-03 first-allocation collision loss — bench 127 the record)

Owner-directed wetrun over the Mozilla quartet (025-grant evidence). Scan: ALL targets clippy-clean at their own posture (uniffi-rs 0/598 @ pinned 1.94.0; sccache 0 @ their CI flags @ MSRV 1.91.0; mp4parse 0; rca dormant-skip; supply-chain data-only) — the 022 mechanical gate yields zero clippy PRs, honestly. Pivot to the issue-driven lane: sccache#2975 (CACHEDIR.TAG) healed on branch `refine/cachedir-tag` @ `b97bcc0` (80 insertions, 1 file, +2 tests; tag bypasses the LRU so eviction can't delete it, and the size limit so tiny caches init); G1 at their toolchain: 598 lib tests green, their exact CI clippy flags 0 findings, fmt clean. Fork `riir-ai/sccache` (org repo-create confirmed) → **PR https://github.com/mozilla/sccache/pull/2977 open 2026-11-02T10:05Z** (mergeable: true, 0 comments at open). Distill coupling: intake P113 (upstream-STATE check for mining candidates — Research 362's A-lead was sccache's OWN landed fix); the uniffi waker lead WITHDRAWN pre-PR (RawWaker contract, not a defect). `.raw` clones stay until the PR resolves (rework posture), then T8 removes them.

## 2026-11-03 — Issues 196 + 197 REMOVED (both CLOSED with durable records): the route-narrow measured-negative + the methodology port landed

- **Issue 196 (the kernel_opt route-narrowed matcher index): CLOSED MEASURED-NEGATIVE** — Bench 126 (2026-11-02): the narrowed index FAILS the pre-registered G5 ceilings (added p50 45.8 ms vs flat's 36.3 ms vs the 1.0 ms bar) and 14/15 on the utility floor; the flag stays opt-in for replication, never default; the G5 cost fence's next lever named (substrate-side score-only retrieval, riir-neuron-db's lane). The full verdict + the two standing by-products (the embedding-dot-routing refutation 16.7% ≈ random; the K≥6 quality datum) live in AGENTS.md's `kernel_route_narrow` bullet (lease zed-riir-g5 closed 2026-11-02 in-file).
- **Issue 197 (the Mozilla-quartet methodology port): CLOSED 2026-11-03** — T0b landed (P1 pins manifest + P2 VerifyReport.refusals + P3 DOMAIN_REGISTRY + P4-a toolchain capture + P5 audit already-satisfied; P4-b filed as issue 198; verdict round 2 AGREE; execution zed-m3-24c8b43a by owner directive, the amo lease superseded via agent-mail). The full landing is the Plan-329 HISTORY row above (2026-11-03); the issue file added no fact beyond it.

Folded from `.issues/196_kernel_route_narrowed_retrieval.md` +
`.issues/197_engine_mozilla_methodology_port.md` (removed per the noise-reduction rule — the AGENTS bullet and the Plan-329 row are the durable records).
Commits: the landings (Bench 126's; `7d0752b07` for T0b), this removal.

## 2026-11-02 — Issue 197 CLOSED: the pre-existing develop reds healed (file removed per the noise-reduction rule — this row + commit `3c5004fb9` are the durable record)

T5 pin moved `rust:1.98.1-alpine` → `rust:1.99.0-alpine` (riir-chain `de1b3d9f` bumped the tag deliberately; the file's own dated-comment precedent). All-features clippy: the Issue-153 doc comment re-attached to `run_update_surface_hooks` (orphaned by the Plan 325 insert `7b8aebe51` — root cause, not lint-silence), `doc_markdown` backticked, `cast_precision_loss` house-allow. Reproducers re-run green: docker_t5_control 10/10 · all-features clippy clean · points wired posture 3018 · regime 7/7. Claim `1c0a2c671` folded to the Lease-closed row.

T5 pin moved `rust:1.98.1-alpine` → `rust:1.99.0-alpine` (riir-chain `de1b3d9f` bumped the tag deliberately; the file's own dated-comment precedent). All-features clippy: the Issue-153 doc comment re-attached to `run_update_surface_hooks` (orphaned by the Plan 325 insert `7b8aebe51` — root cause, not lint-silence), `doc_markdown` backticked, `cast_precision_loss` house-allow. Reproducers re-run green: docker_t5_control 10/10 · all-features clippy clean · points wired posture 3018 · regime 7/7. Claim `1c0a2c671` folded to the Lease-closed row.

## 2026-10-31 — Issue 175 REMOVED (mainnet frozen for refine): owner directive "no more mainnet" — the migration defers to this record + plan 302's re-genesis posture; proposal 023 status now DEFERRED-FROZEN. STANDING DIRECTIVE carried out of the file: any key ACTUALLY EXPOSED rotates NOW regardless of the freeze; routine rotation belongs to the re-genesis ceremony. Full file life: `git log --follow -- .issues/175_refine_mainnet_account_migration.md`. Part of the public-goods pivot (issue 192).

## 2026-10-30 — AGENTS.md compaction: the Role-bullet per-batch rule arcs (Batches 282–319) moved out of AGENTS.md

rust_perf: B282 Plan 286 · B283 Plan 287 · B284 Plan 288 · B288 Plan 293 · B298+B305 Plan 289 (entries_52) · B308 Plan 313 (entries_54) · B316 Plan 316 (entries_55) · B318 Plan 318 (entries_56) → 287 rules. kernel_opt: B283 Plan 287 · B284 Plan 288 · B286 Plan 291 · B288 Plan 293 · B295 Plan 300 · B296 Plan 301 (gpu_132) · B297 Plan 303 (gpu_133) · B299 Plan 304 (gpu_134) · B302 Plan 307 (gpu_135) · B303 Plan 308 (gpu_136) · B304 Plan 309 (gpu_137+138) · B307 Plan 312 (gpu_139) · B309 Plan 314 (gpu_140) · B310 Plan 315 (gpu_141) · B317 Plan 317 (gpu_142) · B319 Plan 319 (gpu_143) → 1033 rules.
Rule-by-rule arcs: the batch plans + the pre-compaction AGENTS.md at `403d72bbb703`.

## 2026-10-30 — Issue 189 tails DONE: the wire-KAT census render + the E-5 live refusal + plan-302 T1 ticked (file removed per the noise-reduction rule — plan 302 + this row are the durable record; T3b + promote stay owner-parked in plan 302)

Three tails of the Issue-175/plan-302 T-E2E battery, landed `1efc918d` (session zed-m3-189-tails): (1) the two census render sites (`kat_migrate_client.rs` …)

## 2026-10-28 — Issue 186 CLOSED: structure-grounded synthetic retrieval-eval fixtures land as `draft::eval_synth` (file removed per the noise-reduction rule — Research 339 is the durable record)

The STAIR recipe (arXiv:2609.03874 via ndb Research 311) landed tier-1: gold derives from the corpus's own structure (every span from rule R's `buggy_code` carries gold = R, zero teacher opinion), questions are three deterministic mutations (`ident-rename` / `comment-strip` / `reindent`, identity-skipped).

## 2026-10-27 — Issue 185 CLOSED: the `softmax-collapse` rule family ships with a zero-unexplained-hit workspace sweep (file removed per the noise-reduction rule — this row is the durable record)

T1–T4 (`17965377`): `sigmoid-minus-one` (MECHANICAL, `FIXABLE_SEC`: `σ(z) − 1` → `−σ(−z)`, split one-hot form, name-allowlisted σ), `softmax-onehot-collapse` + `neg-ln-softmax-prob` (suggest-only, row evidence in walk order per innermost fn), the new APPEND-ONLY `SecFamily::Numerics`, before/after fixtures from six …
Commits: `ad394fc6`, `38b62684e`, `11a00d6`, `b07f40af`.

## 2026-10-27 — Issue 181 CLOSED: the gitsync `:selfheal` proved itself on the first real wedge — close condition met in the scheduled 12:15:33+07 run (file removed per the noise-reduction rule — this row is the durable record)

The wedge (sync-repos.log, the 2026-10-27 12:15:33+07 run): riir-infer's sync died with "Your local changes to the following files would be overwritten by merge: .issues/1134_norm_pair_epilogue_fold_rung.md" …

## 2026-10-24 — Issue 169 CLOSED: FLINT multi-vector T0 kill-test measured KILL — full-token MaxSim ≤ the shipped matcher at EVERY width (file removed per the noise-reduction rule — this row is the durable record)

The pre-registered kill-test ran FIRST (T0 before any pooling code): hashed `op_tokenizer` op-token embeddings (BLAKE3-XOF → D u32 → f32 [-1,1] → L2, scheme pin `3466d6ed36f96a0c`, document-side dedup EXACT under MaxSim) scored by the shipped `maxsim_score`, vs the shipped `LatentMatcher`, ONE binary at default …
Commits: `794771c3`, `9a7399c6`.

## 2026-10-19 — Issue 168 CLOSED: the "5 stale lint keys" were NOT renamed/removed — all five are Batch-230 AHEAD-OF-PIN; the coverage report partitions them by the registry (file removed per the noise-reduction rule — this row is the durable record)

The issue's premise refuted by probe at both drivers (2026-10-19, `clippy-driver -W help`, checks sections only — the `-W help` lint names are kebab-case, the underscore greps silently read zero): at the pinned 1.98.1 none of the five names exist …
Commits: `dfd4dd11`.

## 2026-10-18 — Issue 166 record CORRECTED: the T1 inventory's `evolve.rs` row was false — `score_candidate` has a production weighted-sum consumer; the capacity-law ABSENT verdict survives on corrected grounds

Found by the closure-verification pass (a read-only re-audit of `cdb53f81`/`5012782d` against the code at `origin/develop`). The T1 row "`evolve.rs` `score_candidate` has zero production consumers (test-only API)" and the verdict sentence "no serve-path weighted-sum/absolute-threshold consumer of any scored sigmoid …

## 2026-10-18 — Issue 166 CLOSED: the capacity-law lever class is ABSENT in the healer (file removed per the noise-reduction rule — this row is the durable record)

T1 inventory OVERTURNED two of the issue's own table rows: (1) `traj_store` `sigmoid_dot_8` is NOT pure ranking — its one consumer fuses it into a weighted sum (`sort_by(bm25/max + latent)` before the top-k truncate), and the serving consumer (`cf_workers_ai::growing_exemplars`) re-sorts the fused pool by (tier …)
Commits: `cdb53f81`, `78d20871`, `272995d4`.

## 2026-10-17 — Issue 166 CLOSED: the `tuna` verb names the account state, not the deployment, on the absent pair (file removed per the noise-reduction rule — this row is the durable record)

The `/history` wire omits the zipped `tuna_balance_micro` pair when the account holds no SPENDABLE trial credit — a consumed free tier (the KAT-grandfathered fleet account `c79c…5345` on mainnet) and a genuinely pre-TUNA worker read identically, and the None-arm blamed the deployment ("pre-TUNA deployment") for the …
Commits: `9582bf8`.

## 2026-10-16 — Issue 164 CLOSED: the install-probe plain-copy hazard — installers now symlink-aware (file removed per the noise-reduction rule — this row is the durable record)

Hazard: `install.sh`/`install.ps1` (gist-rs/cargo-refine) replaced a developer's `~/.cargo/bin/cargo-refine` symlink with a plain release-cut copy; later local rebuilds propagated nothing (measured both boxes 2026-10-13).
Commits: `26e935e5`, `59bbcd0f`, `d9a75b3`.

## 2026-10-12 — Issue 160 CLOSED: CRLF line-ending contamination — all 7 legs normalized, workspace doc-surface census reads 0/7 (file removed per the noise-reduction rule — this row is the durable record)

Six legs landed 2026-10-11 (refine `7fbca3a7b` 82 · reflex `9e517d2` 2 · reflexer `68cdaae` 1 · ai `ff56c5e113` 26 · katgpt-rs `f2a4fd5a7` 23 · infer `e7b0e49` 6 …)
Commits: `afc0a249`.

## 2026-10-12 — Issue 162 CLOSED: formatting-invariant dense retrieval — T2 measured, T3 decided NOT ARMED (no transferable formatting subspace) (file removed per the noise-reduction rule — this row is the durable record)

T1 `cea4d679` (cycle-22): frozen pair dataset `assets/format_pairs_v1.jsonl` — 4,213 pairs / 37 families / 1.48 MB / sha256 `85dea25b…46e79e` (mined via the existing `--dump-trajectories` export; uninlined_format_args 72% dominance) …
Commits: `e6c02dae`.

## 2026-10-12 — Issue 161 CLOSED: module-applicable pool candidates — pool birth point 3 (the proposer member) + the `rewrite` merge strategy + the behav driver repairs; T1.6 re-computed PASS (file removed per the noise-reduction rule — this row is the durable record)

Landed `1afd5d15`: pool widened with proposer members (POOL-ONLY, `heal_with_pool.result` bit-identical to `heal` — the R6 seam contract; plain `heal` pays one branch, G4 untouched) + the `rewrite` whole-module merge (a file-preserving response merges WHOLE) + the behavioural driver's float/int-slice extension …

## 2026-10-11 — the 089–158 close-out audit: one missing record BACKFILLED (Issue 112), two index gaps named (137 → bench 103; 142 a legal burned number) — file:record agreement now total over every removed 089–158 file

Issue 112 BACKFILLED (false-claim repair, the Issue-798 class): removal `fcb4a15b` (2026-09-16) claimed a HISTORY row that was never written; 112 = the probe-identity WITNESS — primary records are its removal message + the 235-line `.issues/112_probe_identity_witness.md` in git history (this row is the index) …
Commits: `8e67ee16`, `2839c361`, `d25bb830`, `941e049e`.

## 2026-10-09 — Issue 156 CLOSED: the FlyBy state-level rescue mining filter (b0=0 ∧ bd≥3) — T1–T6 all landed, yield honest-EMPTY locally, live-fire owner-gated (file removed per the noise-reduction rule — this row is the durable record)

Code half 2026-10-08 `cf34f6c8` (T1/T2/T3/T5): ungated `src/rescue_mine.rs` (`rescue_keep`, `RescueTally`, BLAKE3 `keep_set_hash`) + arm-H per-state `b0`/`bd` tallies (`FLYBY_CONTINUATIONS_PER_ARM=4` documents the paper denominator) + five serde-default `TrajRowDoc` rescue fields (wire-safe) + the `--misses` …
Commits: `86fe38a`.

## 2026-10-08 — Issue 150 RESOLVED: the Homebrew cargo-refine shadow — option 3 (build-commit stamp) landed, option 2 (brew unlink, verdict-REVISEd to reversible) applied, the standing check fired twice in one day (file removed per the noise-reduction rule — this row is the durable record)

Found 2026-10-06 (dapps plan-045 verdict round 2, M3): the tap Cellar 0.2.1 binary shadowed `~/.cargo/bin` on PATH — bare `cargo refine` silently ran the RELEASED build.
Commits: `0a4c010c`, `3a9d1e96`, `6ee548ca`, `32d0ac34`.

## 2026-10-08 — Issue 133 CLOSED-NEGATIVE: Matryoshka-k supervision for `rule_embed` — the shipped fixed objective wins at every measurable depth (file removed per the noise-reduction rule — this row is the durable record)

Reopen fired on the count bar 2026-10-08 (1095 in-vocab span↔rule pairs = 4.1× the Bench 099 bar, tier 800 = 3.0×; doc_markdown 47% of pairs); Claude arbitration `9537e7f3` took B1 with three binding conditions. T1 randomized-k matrix (five arms × k ∈ {1,3,5,10,20} × both BLAKE3 splits): NEGATIVE (bench 109) …
Commits: `007435e5`, `3ca8ac4d`.

## 2026-10-08 — Issue 148 CLOSED: the traj-mining lane named + labeled + deployed — T-a/T-b/T-c all landed, no healer-side work remains (file removed per the noise-reduction rule — this row is the durable record)

T-a the training-source designation paragraph in `src/kat_sync_payload.rs` (landed 2026-10-05; katgpt-rs joined the lane same day via the T-c lever-1 verdict: 385 rows / 353 new).
Commits: `34d32063`.

## 2026-10-08 — Issue 153 CLOSED: CLI version alert + binary self-update + the stale/new corpus surface — T1–T5 all LANDED, zero open code items (file removed per the noise-reduction rule — this row is the durable record)

Owner ask 2026-10-08, verdict GO/GO/GO/GO + one deferred. T1 the alert (`src/update_check.rs`, `RIIR_REFINE_UPDATE_CHECK=0` opts out, `CI` skips); T2 `cargo refine upgrade` (verified download → SHA256SUMS → backup-swap, refuses dev builds + unknown triples; `RIIR_REFINE_AUTO_UPGRADE=1` opt-in) …
Commits: `bdc2bad0`, `fcd3f2db`.

## 2026-10-08 — Issue 155 FIXED: the 154 fix commit never backticked the allowlist cell — prose-green residue caught by the 172nd scoped boundary run (file removed per the noise-reduction rule — this row is the durable record)

`6135b0f3`'s message claimed "backtick the cell; C3 green" but its diff touched ONLY the drift-ledger prose — the `May depend on` row kept its bare column-1 cell, so `allowlist()` (family-regex or backticked tokens only) still read `reflexer-vessel` as UNDECLARED …

## 2026-10-08 — Issue 154 FIXED: the reflexer-vessel BOUNDARY.md allowlist cell backticked — the 170th boundary run's C3 shape finding (file removed per the noise-reduction rule — this row is the durable record)

The Plan-202-R4 row spelled column 1 bare (`| reflexer-vessel |`), and `ci_boundary_contract.sh`'s `allowlist()` recognises only family-regex names or BACKTICKED cells — the committed edge read as an undeclared C3 violation, workspace gate exit 1.
Commits: `7fdd7b08`.

## 2026-10-08 — Issue 152 FIXED: sync_export_cli green again — the seeded rows carry their src_path now, and the fail-closed law is pinned at the process boundary (file removed per the noise-reduction rule — this row is the durable record)

Root cause (as filed): `21f76593` (2026-10-03, riir-dapps 119 T2 — empty-path fail-closed) landed after the test file; the suite seeded legacy rows via `TrajStore::record` (no `src_path`), so the DEFAULT policy's non-empty `allow_paths` blocked them at `gate_row` → 2/4 red since then (pre-existing …)
Commits: `1759fd41`.

## 2026-10-08 — the RIIR_HEAL_* compat shim RETIRED + the live .heal path residue closed (owner call: "heal is retire for refine branding")

The owner adjudicated plan 192 P3.1's legacy-name honoring lazy: `install_env_rename_compat()` deleted from lib.rs + all three bin mains (`5aa91f82`) — legacy `RIIR_HEAL_*` no longer honored anywhere in this repo; AGENTS.md kill-switch rows → the `RIIR_REFINE_*` spellings the code reads …
Commits: `f71bf4a`, `21f76593`.

## 2026-10-08 — Issue 102 CLOSED: corpus lifecycle management (Library Drift adoption) — T1–T5 all LANDED, zero open items (file removed per the noise-reduction rule — this row is the durable record)

Landed: Research 167 `1cb35cce` (2026-09-16) · T1 the `--frontier-report` fade section `56f0b0fd` (report-first, live REFUSAL under the population floor …)
Commits: `d0457204`, `8e0d52f6`, `d9d69cfc`, `4233f7b9`.

## 2026-10-08 — Issue 148 T-b follow-up LANDED: the rustc_errors driver-lane strategy-menu capture (the second lane on the v4 label path)

Capture (`34d32063`): the `--fix-compile` driver computes the strategy menu at each apply decision — chosen-site candidate strategy ids MINUS the chosen one, sorted + deduped, capped at `REJECTED_CAP` …

## 2026-10-07 — Issue 148 T-b: payload v4 — the rejected-candidate label (the suite-mint training source rides the traj lane)

Capture: ONE `matcher.suggest_file` per edited file at `--fix --write`; each edit joins its OWN-PASS line (chunk-neighborhood, exact at pass 0) and carries span rules minus the applied rule (cap 16) into `record_applied` + the post-verify `record_traj`/`record_traj_fail` via `EditAtLine.rejected` …

## 2026-10-07 — Issue 151 CLOSED: the secret-blind surface shipped end to end — scan/warn/blind live, marketing card deployed, the --blind red-window closed (file removed per the noise-reduction rule — this row is the durable record)

Surface (this repo): `56d73162` (`src/secret_blind.rs` — `--secret-scan` report with blinded contexts + the quiet `[sec]` in-run warn + `--secret-scan --blind` shareable text; fingerprint never on stdout) · `675b2acf` (record) · `3d2c6208` (reef fixture) · `fd414fc9` (docs).
Commits: `eed88c6`, `e8ab39f`, `47057d3`, `4b4125a`.

## 2026-10-07 — the 9cfd0c33 corpus expansion's red window closed: the ncswap fixture E0422 + the gen4 re-freeze + the all-features lane unblocked

Three compounding pre-existing reds behind the recorded riir-infer-gpu E0308 (which blocked every all-features lane): (1) the sibling E0308 (riir-infer `d09d1ec`, the metal upload arm's `attn_wo` missed the `q4_refuse` wrapper); (2) ncswap ground-truth `Tkn` unqualified from the child `mod ground_truth` …
Commits: `fac3dc36`.

## 2026-10-06 — dapps plan 045 (issue 117): the refine-side lanes recorded (E1 sweep half) — A1/A2/A3, A8, the verdict follow-ups, B7

- A1/A2/A3 first-join env choice `8c4e67b0` (ships v0.2.1) via the existing config-set writer; A8 stranger drill `8b08ed43` PASS live on devnet; verdict follow-ups `e5a24918`. B7 `cargo refine topup [--pack N]` `c80a5794` — USDC→KAT checkout, composer canonical in riir-kat `26ea7f4` (the Issue-082 one-definition law); LIVE SMOKE PASS (dapps `.benchmarks/018` B7 addendum); global binary rebuilt v0.2.1.

## 2026-10-06 — Issue 149 RESOLVED: the v0.2.1 capture QA findings — pre-scan disclosure, cross-pass resplice dedup, and the measured 0.1.98 firing-surface correction

- T1 `scan root:` disclosure line before the first read; T2 `dedup_respliced_edits` with authority-follows-replacement + one loud `accounting:` line (file text + revert machinery unchanged); T3 probe on clippy 0.1.98: both disputed lints still EXIST — the coverage report's declared-lint axis cannot see firing-surface narrowing; both rules carry context_notes.

## 2026-10-05 — Issue 146 CLOSED (T0.6 executed): the profile-guided-healing REAL-workload arm — rethink ESC loop profiled end-to-end, alloc gate flat, the G4 pin held, the heal landed at rethink `4cd8dcf`

- First REAL-repo `[hot]` feed (rethink ESC decide loop, sst5, 1205 decides, pinned SHA `d01a8e5`): measured-path allocs are ownership-driven exact clones — no corpus surface; structural surface filed as leads to riir-instinct/riir-infer. 3 verified edits landed at rethink `4cd8dcf`; alloc gate +0.0% everywhere, `esc_g4_alloc` pin 190 held. En-route: `~/.cargo/bin/cargo-refine` was a plain FILE COPY, now the documented symlink → rebuilds propagate.

## 2026-10-05 — Issue 146 T0.2+T0.3+T0.4: the profile-guided-healing oracle lane LANDED end-to-end — the T0 POC gate PASSED on a real hotpath run (alloc −51.1%)

- hotpath JSON = second oracle beside `--clippy-json` (`src/hotpath_report.rs`); `[hot]` spans hoist first by time share (ranking-only), marker precedence `[oracle] > [hot] > [heuristic]`; fix lane declines edits overlapping hotpath's own instrumentation lines. E2e gate `scripts/hotpath_e2e_poc.sh` PASSED: alloc bytes −51.1% (4.7 GB → 2.3 GB, N=3), timing 2.1×, instrumentation survived byte-identical.

## 2026-10-05 — Issue 147 CLOSED (T0′ executed): the Decision-CPI escalation tier killed on the corpus axis — headroom GO, corpus 19× off + converged

- Headroom GO: 141 spans, θ=0.05 subset top-1 0.750, max recoverable +2.8pp banked. Corpus KILL: fleet contributed 7,513 / credited 533 = 19× off the 10⁴ target — the tier CLOSES, never-per-span law stands; re-open at the 10³–10⁴ clean-context class (riir-dapps Issue 148 T-c levers).

## 2026-10-05 — Issue 138 CLOSED (owner-gate pickup): E7 ruled free-tier-only — operative DENY until a cap lands; E8 C8/C9 draft ADOPTED (master riir-ai `.issues/1016`; plan 181 / issue 138)

- E7: the standing CF sign-off loop is free-tier-only; metered use DENIED until an enforced daily cap with auto-stop lands. E8 ADOPTED (delegated verdict): C8 audits each git-rev pin individually; a multi-rev split on one owner is C9; same-branch lag-pin splits read as C9 NOTES, branch-mixed splits stay loud C9.

## 2026-10-03 — Issue 145 CLOSED: first-run output reads like hand-written Rust (`d40f7b5e`)

- `needless_range_loop` binding = collection's singular else `item`; `DomainId::applies_to_path` display filter (a span lists only domains that can touch its file kind; `--fix` unchanged). T2 deferred as optional polish.

## 2026-10-02 — Issue 143 LANDED: the retrieval GOAT's G2 bar dual-pinned per host (the Issue-filed platform gap closed at root cause)

- `tests/latent_suggest_goat.rs` carries `G2_BAR_US`: `1000.0` under `#[cfg(target_os = "macos")]` (historical bar unchanged), `3000.0` elsewhere; reading always prints beside its bar + OS. G2 1505 µs/chunk PASS on this box; 5/5.

## 2026-10-02 — Issue 141 CLOSED: the four pre-existing integration-red classes (A fixture-era floor, B the two-consumer fixture, C a REAL v2 client regression in riir-kat, D the level-gate fixture)

- Full integration repro green: 69 targets / 3086 passed. A: wetrun fixture attests at the floor (3). B: eval-span spelling `b.count_ones()` — a fixture feeding BOTH the clippy oracle AND labeled eval spans must be verified against both in one landing. C: REAL riir-kat client regression — `seen_live` flag pins fully-down→queued vs live-then-quiet→bail. D: the e2e fixture now DECLARES the lint it teaches (`[lints.clippy] match_bool = "warn"`).

## 2026-10-01 — Issue 141: the `cargo refine` cargo-convention argv leak (the rename's one real regression, found from the owner's brew question)

- cargo passes the binary's own name as argv[1]; the strip now removes BOTH `refine` and `heal` spellings; `tests/cargo_convention_cli.rs` 4 arms at the process boundary. Brew answer (owner-gated T1.2f): the tap still serves `cargo-heal` until the owner-side dist rename flips.

## 2026-10-01 — `repo_posture_cli` red CLOSED + the mid-posture clippy red + three owed `[[test]]` rows (the rename's flagged remainder)

Root cause: the 3 applying arms ran `--fix` without `--no-verify` — red only under `--all-features` where `fix_verify` compiles in; fixed with `--no-verify`. Plus: `heal.rs` unreachable-`return` at the mid posture moved inside the `kat_transport` block …

## 2026-10-01 — The refine rename, Phase 1 landed (`ac4b3d16` + docs; Proposal 018 / Plan 192): binary `cargo heal` → `cargo refine`

- `[[bin]] cargo-refine`, all display strings + test pins in lockstep; riir-kat leaf swept too (18 files / 71 replacements). Internal vocabulary unchanged (`heal.rs`, `HealDomain`, `RIIR_HEAL_*`); dist URLs stay `cargo-heal` until the owner-side flip.

## 2026-09-28 — Owner-gate pickup E3/E4/E5/C7/E8 (master riir-ai `.issues/1016`; plan 181 / issue 138)

- E3 dead `gist-rs/riir-unity` checkout gone from `ops_dashboard.yml`; E4 stale-no-op (the 4 never-defined-feature targets never existed — verified); E5 one-line disambiguator in `.research/083_omlx_external_distill_batch71.md`; C7 `structural_admission` stays INERT until a priced first consumer; E8 draft recorded (ADOPTED 2026-10-05, see above).

## 2026-09-26 — Issue 135 CLOSED (`c1c6cf21`): `cargo heal --fix` gates allow-by-default lints on the target crate's effective level

- `LINT_GROUPS` from the pinned `clippy-driver -W help` (20 allow-by-default lints, not 13); `LevelResolver` over `[lints.clippy]`/workspace lints/crate+file attrs; `--groups pedantic,nursery,restriction,cargo|all` (requires `--fix`); `doc_markdown` skips shell-command doc lines. Measured 0 live instances of the undocumented skip-direction forms workspace-wide.

## 2026-09-25 — Batch 179 LANDED (Plan 172 / Research 210): the rsconstmap distill — the std-map-probe family's layout + MLP + map-selection cells

- lemire/rsconstmap @ `bf7b3341`: `paired-probe-layout-present-vs-absent` (1.68×/1.45×/1.80×), `block-hash-before-gather-mlp` (1.68×/1.30×/1.02×), `immutable-static-map-filter-selection` (2.09×/4.27×, `[dep: constmap]`) — all ParetoDominant; fixture lesson: derive index arithmetic from the source (`h * m` multiply-high), not habit. rust_perf 153→156.

## 2026-09-24 — Issue 134 CLOSED (T3 re-arm executed): seven-domain sweep, the ρ=0.536 artifact, and the degenerate-axis guard

- The sweep refused on a degenerate gain axis (Spearman against a constant vector renders a pseudo-value); final verdict REFUSED — `demonstrability_gate` stays default-off BY VERDICT; T1 standing instrumentation survives. Latent `HeadroomReport.per_domain` `[_; 3]` OOB fixed.

## 2026-09-24 — Issue 134 T4: the fanout controls — best-single-domain + homogeneous-at-budget

- `EvalReport.homogeneous` (equalized-budget pass) + best-single-domain ceiling row. First live read: homogeneous@budget = blended EXACTLY — blended top-1 is entirely per-domain selection, ZERO fan-out contribution. Rider: `print_report`'s `names` had 6 entries vs 7 — fixed.

## 2026-09-24 — Issue 134 T3: the ρ-prediction depth sweep — instrument landed, verdict REFUSED at the power floor

- `examples/demonstrability_t3_sweep.rs` (pool ladder 28→56→112, hand-rolled Spearman): every depth curve FLAT; n=3 qualifying domains < the ≥5 power floor — honest refusal, re-run after the T4 fixture re-arm. Kernel fixtures are corpus-derived (de-bias note).

## 2026-09-24 — Issue 134 T2: the pool-depth allocation gate (`demonstrability_gate`)

- `src/demonstrability_gate.rs` (ungated policy) + `cfg(demonstrability_gate)` matcher wiring scaling pool AND truncation K; kill-switch `RIIR_HEAL_DEMONSTRABILITY=0` guards the auto-arm loader only. Standing constants round INERT at pool 28/K 3 — correct at two nearly-equal constants. Landing's own `bool::then_some` inversion caught by its tests pre-commit.

## 2026-09-24 — Issue 134 T1: the standing demonstrability column (SAT / katgpt-rs Research 585)

- Per-domain demonstrability constant (formula corrected to `resolved / (resolved + persist)`); `src/rule_domains.rs` moved UNGATED from `kat_sync_payload` (re-exported at its historical path — goldens unchanged). First readings: clippy 0.935, rust_perf 0.962.

## 2026-09-24 — Batch 174: the cubecl/bevy merged-fix distill (host-lock + flush-hoist + the B56 rider)

- `host-lock-across-reentrant-blocking-call` (NotBenchable) + `deferred-command-flush-hoist-out-of-batch-loop` (ParetoDominant 21.3×/13.3×/16.5×, alloc flat; the bench-honesty arc took 3 iterations to an honest toy). rust_perf 151→153 + kernel_opt B56 rider (cubecl #1686 double-checked-lookup).

## 2026-09-23 — Issue 132: the role-perspective e2e flows — doc + four per-tab SVGs + the front-page embed (file removed per the noise-reduction rule — this row is the durable record)

- Four role e2e SVGs (`e884f0f5` here) + the riir-dapps front-page embed (`eefd8cd`, mermaid id-suffixing for 5 inline SVGs sharing one document, `svg_contract.rs` extracted). Deploy live-verified devnet `323d4ff6` + apex `375f95f2`.

## 2026-09-23 — Issue 131: the e2e self-evolve flywheel as a doc diagram + the KAT-pages static SVG hero (file removed per the noise-reduction rule — this row is the durable record)

- `.docs/10_self_evolve/self_evolve_flow.md` + static SVG (`ed7bf3aa` here) + riir-dapps mirror `82933de`; hero LIVE on devnet verified same day.

## 2026-09-23 — Batch 173 / Plan 167: the serde zero-copy family distill, rust_perf 149 → 151 — the corpus's first dedicated serde rules

- `serde-borrow-deserialize` (ParetoDominant 4/0/0; alloc axis EXACT 300016 → 16 at n=100k; escaped-payload regime witness printed in-bench) + `rawvalue-passthrough-defer-parse` (3/0/0; alloc 950000 → 100000 at n=50k). Both suggest-only → freeze tables structurally unmoved.

## 2026-09-23 — Issues 089+102+130 batch: active-set lifecycle (T2/T3/T4), the admission-gate REPORT half (T1+T3), the owed gen-3 sweep #161, and the switch_cost cross-fire adjudication

- `src/active_set.rs` landed gate-CLOSED (`--active-set-demote/readmit/clear/cap`; nothing demotes automatically); `src/gate_calibration.rs` report-only (δ=0 prints UNCALIBRATED, both stores STALLED); gen-3 sweep row #161 in a detached worktree; switch_cost cross-fire adjudicated TRUE_POSITIVE (clippy `map_clone` on the perf fixture idiom).

## 2026-09-23 — CI sibling provisioning: riir-infer joins every checkout (the carve's T2.3 riir-clippy half) + release.yml's pre-existing kat-plane gap fixed

- cargo resolves path deps even behind `optional = true` — `riir-infer` joined rust.yml's sibling loop; release.yml was BROADER and PRE-EXISTING broken since 2026-09-10 (riir-kat spin-out): both loops now clone `riir-ai riir-neuron-db riir-kat riir-auth riir-llm riir-infer`.

## 2026-09-23 — P36: the `[C2·documented-write-only]` downgrade (config-audit; the mmorpg-remake `FeatureFlags`/`SessionMeta`/`WasmLimits` idle-pass intake)

- `classify_self_referential` takes `field_docs` (one marker vocabulary home); the EVERY-field rule is load-bearing (one unmarked field keeps the strong verdict — negative arm pinned). mmorpg-remake re-audit live-verifies all three C2s render weak.

## 2026-09-23 — Batch 172 / Plan 166: the mezura rust_perf distill, rust_perf 145 → 149 — the dual-mask GOAT lead at 43×/18×

- `.raw/mezura` @ `2dbacb7`: `dual-mask-fused-block-scan` (ParetoDominant 4/0/0: 43.11×/43.95×/23.10×/18.29×; AVX2+NEON arms; exhaustive G1 caught the `\n`-in-needle-set contract subtlety), `mmap-settled-size-gated-read`, `steal-batch-not-per-item`, `nonblocking-open-for-head-probes` + 2 riders.

## 2026-09-21 — Issue 128 EXECUTED (T1-T7): the fixseq cascade-law + derailment-index report shipped, two mint corpora measured — the law is GENERATOR-CONDITIONAL, G4 fired live, HORIZON(prev) does not raise

- `src/fixseq_stats.rs` + `--fixseq-stats` + T6 transition arm in `horizon_report`; two mint configs committed (`.benchmarks/data/128_t5/`). Cascade law GENERATOR-CONDITIONAL; G4 fired live (first-wrong is a point mass at position 0); silent failure 100% on minted corpora; HORIZON(prev)=1 honest null. Reopen: organic multi-revert rings.

## 2026-09-21 — P35: the `format_collect` import goes to the INNERMOST enclosing mod — the cfg(test) unused-import class closed (queue item 14, Protocol C)

- Probe reproduced the incident live (import at file scope + usage under `#[cfg(test)]` → unused_imports warning; `--verify` blind by construction). Repair: mod-stack tracking lands the import at each innermost mod; any top-level site keeps one file-level import. 5 fixtures, module 19/19.

## 2026-09-21 — Plan 165: `--repo-posture` — the repo-lint-posture fix mode (the intake's OPEN product suggestion, closed)

- Clippy-lane edits apply only where the target repo's own clippy feed carries a same-lint diagnostic whose primary span overlaps (215 proposed vs 16 real in the motivating intake); `map_span_through_splices` + `posture_spans`/`posture_allows`. No feed → REFUSE exit 2; `tests/repo_posture_cli.rs` hermetic.

## 2026-09-21 — Plan 164 (queue item 14, Protocol C): the three 09-21 post-mining intake classes repaired at root cause (`eb4827ea`)

- Class 1: const-generic-arg-for-runtime-size refused via a file-wide binding pre-pass. Class 2: `unreadable_literal` consumes `excessive_precision::shortest_round_trip` (one decision, two consumers); the real shape was unsuffixed literals in `[f32; N]` fixtures — refusal CORRECT. Class 2b: `--all-targets` is the auto-oracle DEFAULT (`RIIR_HEAL_AUTO_ORACLE_NO_ALL_TARGETS=1` restores). Class 3: `[wire-const]` runs on non-test sites only (`in_test` bit).

## 2026-09-21 — Issue 089/102 verdict session: the frontier snapshot store discriminator (the x-axis was non-monotone on two unnamed stores) + Issue 102 T1's fade report (report-first, live state REFUSES)

- Every snapshot row now carries `store` = blake3(store root)[..8]; the 09-20 per-store readings were WITHDRAWN as unrecoverable. Issue 102 T1: fade keyed on DISTINCT FULL-CORPUS SWEEPS (≥25 rules attributed); FADED ≠ NEVER-CONTRIBUTED split; live state is a loud REFUSAL until 3 sweeps exist; the ≥3-future-generations clock started.

## 2026-09-20 — Batch 165 LANDED (Plan 156 / Research 193 → RECORD): `unchecked-wire-arithmetic` — the overflow sink beside the alloc sink, on the SHARED wire-taint walker; sec 15 → 16, InputValidation 3 → 4; the Kani property axis closes the loop (g2c/g2d run on the WSL2 lane, the pre-validation block returns to EMPTY)

- `proposers/wire_taint.rs` extracts the Batch-131 walk as a `WireSink`-parameterized substrate; arithmetic sink `7ab7c628`; sink-DISTINCT adjudication (no composition gate). Kani g2c FAILED as desired / g2d SUCCESSFUL on the 4090 WSL2 lane; probe found `arithmetic_side_effects` SILENT on literal/const operands — strengthens the rule's premise.

## 2026-09-20 — the auto-oracle's empty-project-root spawn failure FIXED (idle-sweep find): `detect_project_root` cwd-anchored — the documented `cargo heal --suggest src/` form works on every platform again

- Relative 1-component targets walked to the EMPTY path (os error 123 on Windows / ENOENT on Unix); cwd-anchored before the parent climb (`0f053d0a`), 3 regression tests. The never-generalised-repair shape: `compile_oracle::owning_package_root` fixed this exact class and the repair was never ported. The 9-repo sweep then ran clean.

## 2026-09-20 — Issue 126 COMPLETE (both lanes): the Lemma-4.2 likelihood-ratio tier guard gates trajectory certification — wrong-goal credit and lucky-keep overcertification are now excluded with a priced bound (`src/tier_guard.rs`)

- `success && verified` certifies only when the goal-side Elo model and the row's Laplace history agree within ε=0.5 (γ=0.9 prices the 2γε/(1−γ)=9 slack); counters always record, only the promotion gates; cold start behavior-identical; non-finite ratings fail closed at the input. Store arms in `tests/tier_guard_store_gates.rs`. T0 hindsight-label corpus committed at `.benchmarks/data/126_t0/` (172 runs / 242 rows, BLAKE3 manifest).

## 2026-09-20 — Issue 127 POC EXECUTED, verdict POSITIVE: Kani machine-checks the sec rules' property claims — witnesses exhibited both directions, cost floor sub-second per harness (WSL2 lane)

- Kani 0.68.0 (pinned nightly, WSL2-only — Windows-native unsupported): G1 NaN-unsafe comparator witness exhibited (`-inf, +NaN, +inf`); G2 wire-arithmetic two-sided verified. Harnesses at `.proofs/kani_sec_poc/` — never built by the workspace's stable rustc, never in CI. Owner pulled the staged lead → Batch 165.

## 2026-09-20 — Issue 123 RESOLVED: the TUNA client surfaces are complete + live on devnet — ack v4, the soft gate's second plane, the fuel-gauge tank, the plane-split tail, the depleted-run survey; only the owner's apex/mainnet light-up remains

- ack v4 (`tuna_balance_micro`), soft gate lifts on a positive TUNA balance (`None` never an invented zero), footer `TunaLine`, `plane_split_note()`, depleted-run survey (count-only), `--info` TUNA line. Sole remainder is the owner's apex/mainnet deploy + `/tuna/genesis`.

## 2026-09-20 — P34 CLOSED: the `needless_range_loop` LENGTH-MISMATCH class guarded at all three lanes (oracle door + proposer fixture-pins + the manual-conversion divergence row) — the riir-ai Issue 981 healer lesson

- The 981 rewrite was NOT healer output (hand-applied); all three lanes guarded: oracle door requires a LOCAL SYNTACTIC length proof (receiver-identity correction: the `.len()` must name the collection it indexes); proposer fixture-pins; SKILL divergence row. Residue: all 18 conversions in the known emitter commit audited — 17 sound, 1 already fixed.

## 2026-09-20 — Issue 125 RESOLVED (REFUTED): the CUA-S1 specialist option-scorer PoC loses to the modelless baseline at our corpus scale — harness + 719k tinyx land as the re-run lane ([Bench 098](.benchmarks/098_choice_scorer_poc.md))

- G1 27.7% vs baseline 88.0% in-dist, G1-OOD 5.6% vs 100%, G2 8868 µs/span; shuffled-context control PASSED, frozen control 7.2% — genuinely learned, genuinely starves on 101 gold contexts. `RerankMode::Structural` default stands; nothing wired into any heal path. Reopen: ~10⁴–10⁵ labeled contexts.

## 2026-09-20 — Issue 125's metric-taxonomy half: the CUA-S1 decision-outcome rows land in `retrieval_eval` (wrong-rule/wrong-span, acceptable-alternative gold, the three-way decline axis)

- `ChoiceTaxonomy` on `EvalReport` + `OwnedEvalSpan.acceptable` (zero sets authored by design — an acceptable set is a corpus claim) + covered/declined/proposer-blind axis. First live: coverage 50.5%, selective-accuracy 100% — every error lives in the declined half.

## 2026-09-19 — the two cross-repo hardening fixes (katgpt-rs Issues 832 T5 + 841): scratch-root read-before-write + verify's incomplete-check refusal

- `651728c0`: a killed/truncated recheck is now a REFUSAL, never a VERIFIED keep. `83f4cd89`: scratch-crate work roots get the read-before-write mtime guard (the riir-clippy 9 re-offers = deliberate scratch roots).

## 2026-09-19 — Batch 164 / Plan 155: the coverage-report re-arm — the frontier-lead mining pack X (the EIGHTH consecutive all-FIXABLE pack; corpus 84 → 86, clippy 65/16 → 67/16; TWO freeze bad-atom joins — a first for one batch)

- `f84037c2`: `match_like_matches_macro` + `excessive_precision` (record: `.research/191_batch164_coverage_report_rearm.md`). Bad sets 6→8 (v2) / 7→9 (v3); ladder 86 labeled. Score-bench #140/#141 96.36% FLAT; global binary rebuilt (was 6 batches stale).

## 2026-09-19 — Batch 163 / Plan 154: the frontier-lead mining pack IX (the SEVENTH consecutive all-FIXABLE pack; corpus 82 → 84, clippy 63/16 → 65/16; the recorded-spare queue EMPTIES)

- `6408ea44`: `manual_string_new` + `needless_late_init`; the syn finding: statement attributes fold into the statement span and syn RESPANS inner exprs over it. Freeze regen v2 90/11 + v3 89/16; score-bench #139 96.36% FLAT.

## 2026-09-19 — Batch 162 / Plan 153: the frontier-lead mining pack VIII (the SIXTH consecutive all-FIXABLE pack; corpus 80 → 82, clippy 61/16 → 63/16; THE FRONTIER IS EMPTY — all 17 leads graduated)

- `bytes_count_to_len` + `bool_comparison`; the e2e now records the `all_graduated` state explicitly. `pool_depth_rescue_guard` re-fired third time — RERANK_POOL 24 → 28 + the 32/40 rungs. Freeze regen refusal guard: non-id rows under an EXCLUDED header refused.

## 2026-09-18 — Batch 161 / Plan 152: the frontier-lead mining pack VII (the FIFTH consecutive all-FIXABLE pack; corpus 78 → 80, clippy 59/16 → 61/16)

- `unit_arg` (hoist the side-effect block, re-spell the arg as `()`; the heldout marker must be the in-parens BROKEN-only shape) + `string_lit_as_bytes` (`b"abc"`; refuses the `\u{` escape — clippy's own suggestion there is INVALID RUST). Freeze v2 84/13 + v3 85/16, both e2es PASS.

## 2026-09-18 — Batch 160 / Plan 151: the frontier-lead mining pack VI (the FOURTH consecutive all-FIXABLE pack; corpus 76 → 78, clippy 57/16 → 59/16)

- `from_str_radix_10` (construction identity: std's `FromStr` IS radix-10; no shadow guard) + `assign_op_pattern` (exactly-once binding derivation; swapped-operand arm commutative-only). RERANK_POOL 20 → 24 (the rescue guard re-fired); Batch 158's missing freeze record paragraph + stale `.research/.highwater` repaired.

## 2026-09-18 — Issue 103: sync payload v3 — the per-row `domain` (the corpus-view Phase-2 axis)

- `PayloadRow.domain` (v2→3) from the compiled `RuleDomains` table; receiver `verify_sync_payload` accepts {2,3}, monotone refresh merge; cap hardening — `other` can never be evicted; golden dual-pinned to v3 bytes (v2 preserved as `GOLDEN_PAYLOAD_V2`). En-route: the all-features lane had been red since `8fc52d22` (import at groq.rs top level, module lives in `mod router`); the Issue-088 redact pin was keying on a coincidence (now asserts floor == `REDACT_VERSION`).

## 2026-09-18 — Batch 159 / Plan 150: the frontier-lead mining pack V (the THIRD consecutive all-FIXABLE pack; corpus 74 → 76, clippy 55/16 → 57/16)

- `single_char_add_str` (mut_string_param_heads_over twin; `escape_default` emit) + `manual_clamp` (lattice-absorption; FLOATS refuse on NaN max/min-vs-clamp divergence, inverted bounds refuse on the release-mode assert — both in-rule). Archive step is LOAD-BEARING (archiving consumed rows breaks the family-done deadlock). Freeze v2 78/15 + v3 80/17.

## 2026-09-18 — Batch 158 / Plan 149: the frontier-lead mining pack IV (the second all-FIXABLE pack; corpus 72 → 74, clippy 53/16 → 55/16)

- `to_string_in_format_args` (perf/default-on, scalar-derivation provenance; bare-`{}` placeholder guard; composes with `uninlined_format_args` by design) + `manual_range_contains` (contains IS the two leg comparisons; literal-only bounds). Freeze v2 77/17 + v3 78/18; score-bench #133 96.36% byte-identical.

## 2026-09-18 — Batch 157 / Plan 148: the frontier-lead mining pack III (the first all-FIXABLE pack; corpus 70 → 72, clippy 51/16 → 53/16)

- `redundant_closure_for_method_calls` (construction-identity whitelist: String/Vec/HashMap/HashSet × len/is_empty/capacity; `helpers::slice_param_heads_over` substrate) + `iter_skip_next` (slice containers heal to `v.get(n)` — one step better than clippy's `.nth()`). `unnecessary_sort_by` joined the bad-atom set; 12 orphaned EXCLUDED rows pruned.

## 2026-09-18 — Batch 156 / Plan 147: the frontier-lead mining pack II (the re-armed 2 leads consumed; corpus 68 → 70, clippy 50/15 → 51/16)

- `io_other_error` (FIXABLE; identical payload bound) + `wrong_self_convention` (VERIFY; `into_*(&self)` → `into_*(self)`, NO-vis inherent only). Re-arm probe: `redundant_closure_for_method_calls` + `iter_skip_next`. Score-bench #131 96.36% FLAT.

## 2026-09-18 — Batch 155 / Plan 146: the frontier-lead mining pack (the miner's first 5 leads consumed; corpus 64 → 68, clippy 47/14 → 50/15)

- `let_and_return`, `redundant_slicing`, `map_flatten` (FIXABLE) + `ptr_arg` (VERIFY); `needless_borrow` receiver whitelist extended (str-inherent). `let_and_return` measured BROAD — 3 pre-existing atoms' fixtures fire it too (bad set 2→5). The e2e runs one loop per covered family.

## 2026-09-18 — Issue 122 / Plan 145: the PowerPlay frontier miner PoC (G1–G4 PASS, opt-in)

- `src/frontier_miner.rs` + `examples/frontier_miner.rs`: modelless, deterministic, zero-LLM generator; full invariant loop (unsolved-before / solved-after / regression-green / exactly-once BLAKE3) + per-family K-minimality; 16/16 seeds clean, 6 rows committed. Promotion NOT claimed — rides the Issue-089 band-predictivity clock.

## 2026-09-18 — Batch 154 / Plan 144: the tokio upstream-surface refresh (CHANGELOG 1.47–1.52.3 + "Actors with Tokio"), rust_perf 142 → 145

- `write-vectored-capability-flag`, `oneshot-response-send-unwrap-panics`, `actor-bounded-channel-cycle-deadlock` (all NotBenchable, domain reasons) + 4 annotation folds (spawn_blocking sharded-queue REVERT, LIFO-steal REVERT, coop public API, socket-option family). Process note: build corpus entries with the Python path for multi-line fixtures.

## 2026-09-18 — Plan 141: the devnet burn-process e2e, both machines live (Bench 097)

- `scripts/burn_e2e.sh` 9/9 hard assertions green twice (refuses off-devnet configs + fleet account ids). Headline server-read: 100 KAT grant burned to exactly 0 by 90 metered scans; depleted+never-contributed refused at run start; clamp held; contributed-lift ran clean; conservation held. Findings recorded in Bench 097 §4.

## 2026-09-18 — Plan 035 wave 2 (T3/T10/T6-client/T12): the client becomes a typed µ consumer + the ×1_000_000 grep gate

- `MicroKat` adoption (kat_footer is the unit-vocabulary module; `MICRO_PER_KAT as f64`, never bare 1e6); L4 value-level display pin; `tests/micro_literal_gate.rs` bans the ANONYMOUS million (TOKENS_PER_MTOK beside MICRO_PER_KAT — same value, different dimension). Latent: dead `wallet_lines`/`receipts_line` at kat sets without `kat_transport`.

## 2026-09-17 — Bench 094 wave 4: the third default-eco extension (501 → 663 clean crates, flip 110/442 → 129/442) + the dead cross-wave base-dedup found by audit

- The cross-wave base-dedup in `cmd_sample` was DEAD CODE (bare name vs versioned keys — never matched); fixed with the constructed-key law + a merge-time hard-refusal. Fresh multi-crate head: `io_other_error` 57/8, `unit_arg` 46/2, `wrong_self_convention` 19/6.

## 2026-09-17 — Bench 094 wave 3: the second default-eco extension (342 → 501 clean crates, flip 94/442 → 110/442) + the resume prefix-collision fix

- Resume prefix-match over-matched (`gsk4-sys-0.11.4` startswith `gsk4-`); caught by the reconstruction diff before any number was used; fixed to the exact constructed key. Head: `needless_borrow` 92/30, `redundant_field_names` 58/9.

## 2026-09-17 — the fresh-pass pedantic residue closes (34 + 6 findings, the stale-cache bite confirmed on the Batch-150 close-out itself)

- A fresh-target `cargo clippy --all-targets` at HEAD reported 34 findings the stale-cache close-out had read as 0 — a fresh worktree + empty target dir is the only clippy reading that means "0". The landed doc_markdown rule healed 38 edits (dogfood closing the loop). Fixed the one fresh lib-test failure (worktree cwd artifact in `downstream_hint::relative_target_fires`).

## 2026-09-17 — Issue 121 RESOLVED: the set_rerank consumer landed, promotion REFUTED, the all_rules canonical-order fix is the GOAT (`2aa53e1d5`, Bench 096)

- Bench 096: the canonical-merge control beat both admission arms (85.2% vs 70.4/74.1% top-1); every α-ablation lost to shipped on the OOD rig. The real yield: `all_rules` discarded the T3.5.4 instantiation re-rank across domains — canonical key restored on the DEFAULT path (+55.6pp top-1), regression test landed. Re-open trigger: `pool_depth_rescue_guard` firing again.

## 2026-09-17 — Plan 134 T2.1 COMPLETE: the frame-time budget tier ships (Bench 095)

- `src/frame_time_report.rs` (ungated) + `--frame-time-report` (`--frame-budget`/`--vs`/`--frame-delta-pct`); warmup-parity + pairing-uniqueness evidence guards; refuses exit 1 on empty/unparsable/zero-pairs. Walker matched `Path::extension()` (= `json`) — every real sweep dir read EMPTY; fixed to full suffix match.

## 2026-09-17 — Bench 094 wave 2: the default-eco histogram extension (184 → 342 clean crates, flip 74/448 → 94/442) + the T7.5 fold

- Sampler is tracked instrumentation (`scripts/sample_default_fired_histogram.py`). Two incidents caught before any number was used: cargo's JSON carries diagnostics under `message` not `msg` (the known-dirty control caught it); resume skip compared bare names against versioned keys (merge dedups keep-first). T7.5 fold: corpus-touching landings require the freeze-table regeneration in the SAME batch.

## 2026-09-18 — Batch 153: the async-blocking distill lands (rust_perf 139 → 142)

- `blocking-sleep-in-async`, `rayon-bridge-oneshot`, `tcp-nodelay-request-response-accepted-socket` (NotBenchable, domain reasons) + 5 annotation folds. All source quotes re-verified live at mine time. The stale "Not benchable 36/127" ledger line repaired to 50/142.

## 2026-09-18 — Batch 152: the dial9 tokio-principles distill lands (rust_perf 136 → 139)

- `batch-blocking-pool-segment`, `adaptive-yield-consecutive-ready`, `bounded-fanout-semaphore`. Honest corrections: the mini-redis p50/p99 figures are NOT on the live page — the rule carries only the verifiable ≈10× and the K=4.

## 2026-09-17 — Batch 151: the doc-line state-machine port lands (corpus 62 → 64, FIXABLE 45 → 47)

- `doc_lazy_continuation` + `doc_overindented_list_items` in ONE proposer module; measured: clippy's zero-width insert span sits at the CONTENT start (after the conventional space); +4-over still fires (pulldown reads it as paragraph text); `helpers::doc_lines` substrate extracted.

## 2026-09-17 — Batch 150: the staged default-level + pedantic probe pack lands (corpus 56 → 62)

- FIXABLE +4 (`print_with_newline`/`write_with_newline` one module two names; `unreadable_literal` digit-count ≥6; `legacy_numeric_constants` with a shadow guard); VERIFY +2 (`partialeq_to_none`, `cast_lossless` safe-let gate). DECLINED with evidence: `redundant_closure_for_method_calls` (typeck-resolved path). Rider: the Bench 094 dead test (missing `#[test]` attr — an uninvoked assertion is unknown, not passing).

## 2026-09-17 — the default-level fired histogram lands (Bench 094, Issue 119's T4 successor)

- Sibling-git-history REFUTED as the population (CI `-D warnings` since before the healer); Li et al. transcription REFUTED (Figure 2 carries no printed value labels); measured first-party: 184 clean crates / 761 warnings / 105 distinct default-firing lints. The join flips the cross-tab 0 → 74 of 448; the CONCENTRATION LAW: the nominal top-1 came from ONE crate — read the spread column.

## 2026-09-17 — the manual_range_patterns corpus rule lands (the intake MISS folded, P31)

- VERBATIM port of clippy's own coverage-walk algorithm (`53269d3a`) after probes refuted two naive models; order-free, duplicates absorb, range alternatives join the walk, boundary texts splice verbatim. `manual_is_multiple_of` adjudicated by-design-silence-plus-oracle-lane (E0689 class is check-INVISIBLE).

## 2026-09-17 — the doc_markdown bare-URL arm lands (the staged follow-up lead)

- Real clippy's URL branch is `Url::parse` + `!cannot_be_a_base` — any RFC scheme angle-wraps; `is_absolute_url` re-derived bounded (no new dep); autolink guard on the RAW token. Follow-up: the link-target guard moved to the raw token (`](` stripping made the trimmed word miss it) — `broken_intra_doc_links` is a rustdoc not rustc diagnostic.

## 2026-09-16 — Issue 120, the parallel session's side: the yield + the rust_perf debt closes (the allow lifted, 157 edits healed by the landed rule)

- The rust_perf module-level `#![allow(clippy::doc_markdown)]` LIFTED — 157 edits healed by the landed rule itself; 3 feature-gated residues fixed by hand. Score-bench rows #123/#124 independent derivations agreed.

## 2026-09-16 — Issue 120: `doc_markdown` lands — the every-landing manual backtick pass is the healer's now

- Clippy's word predicates ported VERBATIM; located as REAL `#[doc]` attributes (string literals unreachable by construction — the load-bearing FIXABLE property). Freeze tables regenerated + re-verified; router floor re-pinned 78→72 (−6 from the rule's PRESENCE, proven by a reword control); the rust_perf wholesale allow deliberately NOT lifted that day (paid 09-17).

## 2026-09-16 — Issue 114 resolved: the refusal-code client half (landed in riir-kat `a117163`)

- `kat_refusal.rs` (13-code table + `RetryVerdict`) + the code-aware burn stack; absent/unknown code = the prose-era default, never a guessed retry; monotone watermark makes replay-retention always safe.

## 2026-09-16 — Issue 116: the corpus-truth delta surface — `[no corpus rule]` carries TWO opposite messages

- `src/corpus_delta.rs` + `--corpus-delta`: "not leased YET" (the fix lane writes it today) vs "unsupported" (mining intake); the partition is asserted; FIXABLE/VERIFY tiers stay split (a VERIFY row only applies under `--fix --verify`). Freshness bucket is 0 BY CONSTRUCTION on a lease-less build — the exercise arm drives the REAL producer.

## 2026-09-16 — Issue 119: the corpus coverage-debt sweep — and the blind spot its first run found

- `cargo heal --coverage-report` (`300411ed`): population DERIVED from the installed driver; first measurement 822 derived / 54 covered / 768 UNCOVERED / 449 default-firing. The finding: 0 of the 449 carried ANY frequency evidence (the local histogram was captured pedantic-enabled — structurally blind to default-level debt). Fix-set-only = 0 (corpus-lockstep holds from the converse side); 0 cross-domain collisions.

## 2026-09-16 — Issue 119, the parallel session's side: the yield + the process-boundary delta (e2e arms + the never-bare row)

- Parallel implementation measured the identical first numbers (822/54/768/449 — a two-way cross-check); yielded; deltas re-landed: `tests/coverage_report_cli.rs` (exit contracts at the process boundary) + the `standalone_modes_are_never_bare` row.

## 2026-09-16 — Issue 118: the bench-target guard extended to the compile-repair surfaces (`--fix-compile` writes + the oracle lane)

- A compile repair can hoist a loop or delete the timed "dead" result — P30's "compile-shaped is safe" superseded. `bench_guard` promoted to crate top level (ungated); driver writes filtered before the pick; `user_path_forces` explicit override; P21 oracle lane rides the same door; `tests/fix_compile_bench_guard.rs` (real cargo).

## 2026-09-16 — Issue 117 completed (the delta half): the six remaining stubs + the three silent tails — and the dual-implementation yield behind it

- The staleness guard landed TWICE in one window; this session's duplicate YIELDED, additive delta re-landed: six stubs (`stake`/`unstake`/`vote`/`pay`/`faucet`/`wetrun`) route through `build_stamp::refuse`; the three auto-push tails print loud SKIPPED lines naming the rebuild.

## 2026-09-16 — Issue 115 resolved: the auto-oracle feature knob (`RIIR_HEAL_AUTO_ORACLE_FEATURES`) — gated diagnostics leave the `[heuristic]` blind spot

- `features_from` → `--features <csv>` injection, loud knob-active line, both failure arms name the knob; `RIIR_HEAL_AUTO_ORACLE=0` still wins; manual `--clippy-json` wins over both. E2E proven on a gated scratch crate (with the knob: `[oracle] needless_return` anchored).

## 2026-09-16 — Issue 113: the auto-oracle — `cargo heal` now runs the clippy oracle for you (the "agave 6951 rows → +1 credit" session)

- With no manual feed and a rust lane, a scan over a cargo project spawns `cargo clippy --workspace --no-deps --message-format=json --quiet` at DEFAULT features in the detected root; loud heuristic-only fallback; kill-switch `RIIR_HEAL_AUTO_ORACLE=0`. A gain path behind a discoverability wall is not a gain path.

## 2026-09-16 — Issues 110 + 111: two silent-wrong-verdict defects, both found by running this crate somewhere it had never been run

110: all three scratch-crate oracles BLAKE3-key the directory but wrote a FIXED package name — under a shared `CARGO_TARGET_DIR` two crates are one cargo unit and the second gets the first's cached answer (the more carefully somebody isolates, the more reliably the oracles lied) …

## 2026-09-16 — P30: the bench-target guard (rust_perf edits declined-and-flagged on measurement targets)

- `is_bench_target(path, src)` (path axis + harness-signature axis; `black_box` NOT a marker); `--fix` declines perf edits on bench targets with loud lines; `--suggest` stamps `⚠ bench-guard`. Residue counted: 0 measurement-altering heal edits landed in consumer bench files. Collision note: the wiring rode a sibling's commit; the module + docs commit completed the landing.

## 2026-09-16 — P33: use-row lexical scoping (platform-audit; the riir-chain `BrowserNodeState` intake)

- A module-PRIVATE use row reads only same-file mentions at its scope or descendants; pub re-exports keep name-global evidence. Measured: riir-chain CLEAN; the two `use anyhow::Context` rows mechanized away; full workspace re-sweep zero new rows.

## 2026-09-16 — P32: the `[C2·test-rig]` downgrade (config-audit; the riir-ai `Outcome`/`ProbeConfig` intake)

- A [C2] row renders `[C2·test-rig]` when the decl is tests-tree AND every read is under tests-path files (path axis kept separate from cfg(test) confinement; name-in-both-trees not eligible). riir-ai converts exactly the two predicted rows.

## 2026-09-16 — P29: the `[A·documented-write-only]` class-A extension (closes the P28 handoff)

- Class-A rows take the same marker arm class B uses (`is_deliberate_write_only_marker`); gpu-uniform keeps precedence. riir-ai `HlaKarcConfig.delay_k` renders weak; riir-engine field docs carry the marker wording (their repo).

## 2026-09-16 — P28: the `[gpu-uniform]` downgrade (config-audit × shader uniform blocks)

- `collect_gpu_uniform_structs` closes `#[uniform(…)]` blocks transitively; rows render `[gpu-uniform]` (downgrade-not-suppress — WGSL consumes the bytes, the detector cannot see it). mmorpg-editor 2 [A] → 0 [A] + 2 gpu-uniform; canaries hold.

## 2026-09-16 — Issue 102 T5: the corpus authoring meta-rule guide (Library Drift's meta-skill, formalized)

- `.docs/02_corpus/authoring_discipline.md`: route-before-propose, vocabulary-translation dedup, probe-first, decision-content, bounded fix-space, honest tiering, fixpoint safety, GOAT + count-pin walks, provenance/`.raw` discipline, distinct-from rows, meta-recursion. Nothing new is policy — every rule cites the practice it formalizes.

## Issue 107 CLOSED 2026-09-15 — NEGATIVE on evidence; T3–T6 closed UNBUILT (record; file removed per the noise-reduction rule)

- T1: horizon 1 < 2 on every corpus; where a readout AUC is 1.000 the history floor MATCHES it (sufficient-statistic verdict). T2: the span-embed column did NOT revive the lane on synthetic corpora either. No corpus on which outcomes are NOT strategy-determined → T3–T6 closed UNBUILT. Reopen: organic fixseq rings with ≥2-revert runs + the embed column; store densification; any corpus where the resolved rate moves between orderings.

## 2026-09-15 — Intake class P23: the `useless_format` escape guard on the oracle lane (clippy's own suggestion, refused where it is wrong)

- The oracle lane drops any `useless_format` diagnostic whose covered call text contains ANY brace (a brace in a compiling no-args `format!` literal is an escape; clippy's `.to_string()` suggestion reuses the ESCAPED literal and would freeze the doubled form).

## Issue 107 T2 — the span-shape embedding column lands (write-time capture) + the embed arm (`src/span_embed.rs`)

- Write-time capture at the one `push_attempt` chokepoint (span bytes DRIFT as fixes land); hashed unigram+bigram bag, signed feature-hashing, L2-normalized, ×127 i8. Measured: auc(embed) = 1.000 WITH floor 1.000 at k=1 — BELOW-FLOOR, the same sufficient-statistic verdict.

## Issue 107 T1 — the fixseq horizon report + the lane-viability verdict (`src/horizon_report.rs`)

- Strict-lead features at i-k, LORO-held-out ridge readout, base + history-aggregate floors, three refusal classes. Measured: horizon = 1 on every corpus; the unblock was riir-kat `4bc8672` (ungated transport-tier imports E0432 at default features).

## Plan 127 — P015 Phase 2: the `cargo heal replay` client landed (`4e1983ee`, byte movers riir-kat `a80ec7a`)

- Lease → local clippy-oracle replay → signed verdict; `blake3(rustc -vV)` fingerprint, step-0 canary hash check, the pinned single-item rate rule (determinism law making K=2 agreement possible); the measured rule change: REMOVED-set evidence (ambient lints cancel in the diff BY CONSTRUCTION). Kill-switch `RIIR_HEAL_REPLAY=0`; lane inert until Phase 3.

## Issue 106 — the infron free leg (groq → infron → CF ladder) landed (`859dc6de`)

- `GroqClient` → generic `OaiClient` over static `EndpointConf`; 3-leg `LlmRouter` with windowed disable; live probes: the free pool is account-gated (429 "requires Team balance > $4.99") — activation = top up; degradation is exactly right (first 429 disables infron for the window).

## Issue 105 — the journey-credit third axis (PC-ALM dual accumulator) landed (`e58ff9b9`)

- The strand-keep poison (a KEEP ending at a typeck-masked E0614 scored as full success): `JourneyCredit` over the fixseq ring + `journey_factor` discounts success evidence in tainted journeys; EXACTLY 1.0 with no journey data (pre-105 stores bit-identical). Gate `tests/journey_credit_gate` 3/3.

## The 09-14 evening queue-4 hygiene sweep — eleven more mmorpg-editor issues closed on code evidence, the numbering-collision defect measured and filed as issue 151 (2026-09-14)

- 11 issue files removed on landed-at-HEAD evidence (mmorpg-editor `2415427b`); issue 125 deliberately left OPEN (verified not fixed); issue 151 filed (TWELVE dual-allocated plan numbers measured).

## The 09-14 evening queue-1 unit — mmorpg-editor issues 088/099/100 closed on verified HEAD evidence, the 088 sqlite_store half fixed (2026-09-14)

- 099/100 verified fixed at HEAD (carrier FilterDropdown + relation-driven options); 088's remaining half (two orphaned doc blocks) deleted. mmorpg-editor `bbbeac56`.

## P21 post-mining intake — the oracle-suggestion-children consumption: the `--clippy-json` fix lane applies clippy's own MachineApplicable suggestions verbatim (the P15 Unknown-receiver residue closed) (2026-09-14)

- `FeedSuggestion` capture (MachineApplicable-only, single-child, primary file) + `oracle_edits` merge (gap text preserved; whole-file parse gate, all-or-nothing) + pass-0 wiring (proposer edits win on overlap). E2E: three Unknown receivers healed verbatim; stale-feed re-run drops loud, file byte-identical.

## P15 post-mining intake — `unnecessary_map_or` lands: the born-lint closure, the `receiver_kind` substrate extraction + the SAFE-LET extension, and the gen2/gen3 re-freeze (2026-09-14)

- Probe-first: the full firing envelope (Option+false→`is_some_and`, Option+true→`is_none_or`, Result+false→`is_ok_and`; Result+true SILENT — no `is_err_or` in std). `receiver_kind` substrate + SAFE-LET extension (exactly-once binding, never assigned, not a param) + the proposer (Unknown REFUSES). P-numbering note: the P-series is per-session and has dual-allocated before.

## The 09-14 production re-heal of mmorpg-editor — the P13 "owning lane's move" discharged same-day (2026-09-14)

- Oracle-fed `--fix --write --verify` at `d310c030`: 25 verified edits / 9 files, findings 49 → 19 (the remainder is exactly the documented divergence classes). The fresh feed caught 3 `unused_must_use` in the same session's own new tests (cfg(test) code needs `--all-targets`).

## The 09-14 morning re-arm pass — sweep blockers narrowed to ONE (riir-ai's stale checkout), healer HEAD binary staged clean-of-sibling-WIP, mmorpg-editor #147 closed as the queue-1 unit (2026-09-14)

- riir-viewbridge CLONED (16/20); every sweep re-arm gated on riir-ai advancing. Issue 104 RETRACTED (false alarm; lesson: `git ls-remote` lists ref TIPS not ancestry; `git merge-base --is-ancestor <sha> origin/<branch>` settles any "history loss" allegation). Junction farm at `C:\git2` (E: is exFAT — no junctions). mmorpg-editor #147 closed at `d310c030`.

## The 2026-09-14 Protocol B sweep — 10 repos screened, mmorpg-editor healed oracle-fed (the queue-3 unit; first large multi-crate `--clippy-json --fix --write --verify` run) (2026-09-14)

Dev-sweep network discipline: `RIIR_HEAL_KAT_METER=0 RIIR_HEAL_KAT_GATE=0 RIIR_HEAL_KAT_SERVICE_URL=http://127.0.0.1:9` neutralizes the lease context. Screen: 4 CLEAN, mmorpg-editor healed (`e2112bce`, 61→49), 4 blocked with named re-arm conditions, riir-shader recorded-not-touched.

## P13 post-mining intake — the `chunks_exact_to_as_chunks` CHAIN-ROOT extension lands (the sweep's own product consumed same-day) (2026-09-14)

- Real clippy fires on iterator-CHAIN roots; the ROOT is rewritten, downstream adapters compose unchanged; the `_mut` twin inserts `.0.iter_mut()` — a MEASURED safer-than-clippy divergence. LIVE-FIRE: 37 proposed / 24 kept, all oracle-Certified; new divergence class: MACRO-ARGUMENT chains (syn's visitor does not descend into macro token streams).

## P12 post-mining intake — `needless_pass_by_ref_mut` lands: the 2026-09-09 nursery-gap row closes, probe-corrected twice (2026-09-14)

- Probe corrections: `pub` methods SILENT, `pub(crate)` FIRES, trait-impls SILENT; the "must emit both halves" premise wrong (the gate is errors-only; clippy's own suggestion is definition-site-ONLY — the cascade emits as a narrow provable shape). VERIFY tier; the corpus LEASE gap signal was honest for that config (the rule reaches leased users at the next sync).

## P14 post-mining intake — the cross-repo consumer-surface hint landed: the FP-class #3 open candidate closes (2026-09-14)

- `src/downstream_hint.rs`: after `--config-audit`/`--orphan-report`, names every sibling repo ON DISK whose manifests path-dep into the scanned repo (measured-graph discovery from manifests, NOT BOUNDARY.md tables — prose drifts, manifests don't); root + member manifests only, ~50 ms.

## P13 post-mining intake — the FP-class #3 refinement (a) landed: trait-impl reads are external, and the probe surfaced the payload-Result class (2026-09-14)

- katgpt-rs 772 trio reproduced exactly; fix 1 trait-impl externality (3→0); the probe then corrected the intake's own attribution — `SchurSolver` is INHERENT payload-`Result` (fix 2: `Result<Payload, E>` = flow-out, `Result<(), E>` = confining). riir-train 1→0.

## P12 post-mining intake — `useless_conversion` shape 2 (the `.into_iter()` call-arg drop): the probe re-keyed the lint, the extension rode the existing type-blind tier (2026-09-14, `115a9185`)

- The probe inverted the intake's key: the fn-arg shape fires as `useless_conversion` (`useless_into_iter` is the for-loop shape, pedantic); direct call argument `<expr>.into_iter()` replaced by its receiver. Windows red fixed portable in `bbea191e`.

## The physician-heal-thyself self-audit — config-audit + orphan-report over riir-clippy itself at FULL scope (2026-09-14)

- config-audit clean both scopes; orphan-report 14 stillborn, ALL adjudicated benign (0 actionable TPs). The scope lesson: the src-only invocation's 15th row was a SCAN-SCOPE FP — shipped as `src/scope_hint.rs` (`d4e87f54`).

## `cargo heal --version` exit-2 regression — found by the global-binary rebuild, closed by merging the two hand-mirrored flag lists (2026-09-13, `ad31a04a`)

- The 09-12 fix completed `is_bare_posture` but the SECOND hand-mirrored paths-guard list kept its missing row; both now consume ONE shared `standalone_mode()` predicate — the mirror-drift class structurally closed.

## The `--corpus-json` lane retired (2026-09-13, riir-dapps Plan 026)

- `gen_dashboard.py`'s `--corpus-json` + `write_corpus_growth_json` deleted (the front-page corpus card went chain-native); only the consumer-facing export lane is gone. Phase-2 follow-up = Issue 103.

## P11 post-mining intake — `format_collect` (the first two-span clippy rule) + the `needless_borrow` receiver-shape extension (2026-09-13)

- `format_collect` two-span capability resolved BY MEASUREMENT (anonymous `as _` cannot collide; io::Write ambiguity impossible). `needless_borrow` receiver extension `(&x).m()` → `x.m()` for the whitelist. RERANK_POOL 16→20 (the rescue guard's first designed fire).

## P10 post-mining intake — the 089-T3 corpus-gap pair landed, and the probe inverted the intake's own description (2026-09-13)

- `filter_map_bool_then` fires on `bool::then` INSIDE `filter_map` (the split is the FIX), `vec_init_then_push` help-only in real clippy; both VERIFY-tier, corpus 49→51; attributed pushes refuse (a `vec![]` literal cannot carry cfg'd elements).

## Issue 101 resolved — the E0502 read-relocate: F3 cleared, interacting corpus 100%, the first ordering IMPROVEMENT (2026-09-13, `32b19a1b`+ / Bench 091; hashes post-rebase on `5042af31`)

- Design 1 (relocate-after-last-use) MEASURED DEAD before landing; the shipped hoist-to-first-use template cleared F3: interacting corpus 100%, driver 66.7% (unfixed 12→0), G1 172/172. T4 A/B: every arm 46/46, learned arms at 10 reverts vs static's 24 — the gain is WASTED ATTEMPTS, not resolved rate; Issue 093's negative verdict STANDS.

## Issue 089 T4 hardening — the bench-tail frontier snapshot: generation boundaries record themselves (2026-09-13, `11c1799d`; the 7 lane runs + snapshot row #2 recorded the pre-rebase build sha `b17c2dd8` — identical diff, the rebase only moved the base)

- `finish_score_bench` (the ONE tail every generation lane runs) appends the snapshot — a boundary nobody reports at is one the correlation never samples. T8 accumulation rode along (8 rows carry `rule_outcomes`).

## Issue 093 resolved — per-run strategy posterior: PoC win real, wired policy NO GAIN anywhere, ordering closed NEGATIVE on evidence (2026-09-13, `0fec5257`+`8993ec51`+`27e8ffcf`+`b08ef85d` / Benches 084+085+088+089+090)

- PoC WON on the toy (41.7% vs 35.2/36.7); wired green with honest gain-NULL (no real surface with revert dynamics); on the interacting corpus every learned ordering REGRESSED (10/34) — the keep signal was the defect. Final: static min-delta stays shipped; opt-in, out of the release set; never ship a long-lived `NonergodicOrdering` handle. Reopen triggers: store densification, organic rings, any corpus where the resolved rate moves.

## Issue 100 resolved — the unmasking trade: E0614 playbook + lexicographic keep rule, the T4 regression REPAIRED (2026-09-13, `65b9ff11`+ / Bench 090; hashes post-rebase on `ae9da3d6`)

- The playbook alone was inert; the load-bearing half is the lexicographic keep `(masking, count)` with `MASKING_STAGE_CODES = ["E0614"]`; F4 = the first legal equal-count keep; regression repaired to 34/46 parity for every arm. Floor: N 246→258, G1 160/160.

## Issue 099 resolved — the interacting-error corpus: gate 34/34, first non-zero reverts, learned orderings REGRESS clean 22→10 (2026-09-13, `a384acc1`+ / Bench 089)

- 34 shared-binding E0502×E0499 pairs in 3 families; first non-zero revert rate on the stock driver; the per-attempt keep signal is NOT a run-outcome signal on interacting corpora (clone-out strand-keeps score well in counters but strand the run at a masked E0614).

## Issue 91 resolved — fix-loop trap detector: T2 measured NEGATIVE (structural), T3 recorded, detector NOT built (2026-09-12, `e44e885f` / Bench 087)

- 0 flips on all three keys over 230 attempts — the shipped `--fix-compile` loop carries a well-founded measure making a within-run state revisit IMPOSSIBLE; a detector with no phenomenon is not built. Reopen triggers in Bench 087 §6.

## Issue 097 — linking↔confusion PoC: NO-GO, the fusion idea retired as measured-refuted; RESOLVED (2026-09-12)

- Both config classes refute (k=8 degenerates to 99.9% linked; k=3 shows ANTI-enrichment); the Spearman trap named (ρ moved with tie structure, not the confused-pair set). Mechanism: rename ORBITS, 1 exemplar/rule — the manifold assumption fails on this corpus. Reopen: a real-repo mined span set.

## Orphan-report serde boundary — the riir-ai Issue 934 follow-on repair (2026-09-12, `d2e39d1f`)

- The boundary is the ATTR, not the derive pair: `skip_serializing_if` fields excluded (conditionally-emitted OUTPUT schema), plain `#[serde(default)]` fields stay candidates (the canonical `BehaviorConfig` Ser+De case); `#[serde(skip)]` stays a candidate.

## Plan 126 — orphan-report: intake class C1, the config knob orphaned by optimization (2026-09-12)

- `--orphan-report`: two-leg report (zero-external-read + git-history pickaxe evidence of vanished readers); serde-literal candidate extension forced by the canonical case (no `impl Default`); the intake's "reader that vanished" narrative was syntactically FALSE — the knob was BORN unwired, fired honestly as `[stillborn]`. En-route: canonicalize scan paths before `strip_prefix` on macOS.

## Plan 125 — config-audit class C2: the self-referential config struct detector (2026-09-12)

- Whole struct whose every Default-impl field has zero EXTERNAL reads; the landing's own bug: syn 2 impl methods are `ImplItem::Fn` — `visit_item_fn` never fires inside impls (need `visit_impl_item_fn`). First-contact yield: 1 verified TP / 0 FP (riir-games `PetAiConfig`).

## Issue 91 T1.5 — the per-attempt ring: `--fix-compile` attempt sequences to `.heal/fixseq/` (2026-09-12)

- `AttemptRecord { seq, code, span_hash, strategy_id, outcome, errors }` at ALL five loop outcome sites; `span_hash` = blake3(`file:line`) 16-hex; one `run-<ts>.jsonl` per write-mode run. The instrumentation prerequisite for T2 (oscillation) + Issue 093 (per-run posterior).

## Issue 089 T4+T8 — the evidence-emission halves: band-mass snapshots + per-rule bench rows (2026-09-12)

- T4: `--frontier-report` appends band-mass snapshots to the committed `.benchmarks/frontier_snapshots.jsonl` (state-change dedup; `generation` = the FRONTIER, lanes interleave). T8: every bench row carries per-rule `rule_outcomes` (single-target attribution only). Both stay open on ACCUMULATION, emission now live.

## Issue 089 T7 — the shaped 0.5 verdict: generation 8 + the Elo-tie / Beta-half-count feeds (2026-09-12)

- "Target cleared ∧ new diags" = first-class: priced 0.5 in the bench, TIE in Elo, HALF-COUNT (+0.5/+0.5) in Beta; gen-8 admission is SHAPE non-vacuity (n_shaped ≥ 1), deliberately not the M5 heal_rate comparison. Freeze fences: INNOCENCE + SHAPE gates.

## Issue 089 T6 — the stratified score-bench read + the D-formula decline (2026-09-12)

- Every clippy-lane bench run splits heal rate by fixture provenance (repo/authored/construction/other) via the `ood` mining join; v1's 96.2% aggregate is authored-dominated (authored 98.0% vs repo 50.0%). D declined on the record. En-route: the score_bench BIN lane had been E0631-broken (a lane nobody compiles).

## Issue 089 T5 — provenance weighting: the priced pair namespace + the enforced rating fence (2026-09-12)

- `PROVENANCE_ORGANIC` / `SYNTHETIC_PAIR_WEIGHT = 0.05` / unknown fail-closed 0.0; `rate_pairs` ENFORCES the non-circularity fence (only construction rows feed the BT fit — observed wins are never rating evidence); the outcome-feed split measures band-mass PER FEED.

## Issue 088 resolved — the kat service-plane spin-out: every task + fleet follow-up landed, file removed at close (2026-09-10 → 2026-09-12)

- The KAT service plane (25 modules) → the private sibling `gist-rs/riir-kat`; riir-clippy is a consumer via non-optional path dep, root re-exports at historical paths; three healer-coupled keepers stayed root. Full guard GREEN after 8 latent rot classes fixed; fleet follow-ups closed 09-11 (katgpt-rs repo count 17→18; dapps/dao protocol-tier adoption).

## Issue 090 resolved — latent-only test lane: 17 domain-panic tests gated on the calibration state (2026-09-11, 23e051bc)

- The three draft test modules gate on `all(test, latent_retrieval, clippy_lints, rust_perf)` — the state the fixture set + floors are calibrated on; the issue's sketched `any(single-domain)` gate would have been WRONG (the tests assert Clippy rows).

## Issue 085 — the `dist` domain: the promotion-evidence narrative (2026-09-09 → 2026-09-10)

- Phase 1 `79dcf9b` (6th retrieval domain, no-syn Cargo.toml scanner, suggest-only); Bench 082: score-bench FLAT by construction, consumer scans true-positive on game-sdk/deployer; B1 (autodiscovered bin) + B2 (root profile knobs) closed `759e209d`; PROMOTED DEFAULT-ON 2026-09-13 (owner pull; all four GOAT conditions PASS; `--no-default-features` is the tested flag-OFF path).

## The domain swap — the client half + the config surface, post-flip state (2026-09-10, riir-dapps Plans 023+024)

- The apex IS mainnet now; `devnet.ai.gist.rs` hosts the MOVED fleet ledger; the fallback pair (default→devnet ONLY) is load-bearing in the other direction; `cargo heal config set --url <alias|url>` / `config get` (`cf236f1a`).

## Issue 081 resolved — burn wire unit mismatch: end-to-end closed, rescale STOOD DOWN (2026-09-10)

- Client sent micro book value in the whole-KAT wire field (clamp-wiped the grant, poisoned the watermark); fix `e9eca71d` + the cross-repo unit golden; the rescale STOOD DOWN — the watermark row was already WHOLE-SCALE (the CAS guard refused without touching it). Lesson: a money unit has ONE name per side.

## Issue 087 resolved — kat_burn_stack e2e: stale harness units, not the account plane (2026-09-10)

- The harness bills 11 µKAT/run; `wire_kat_total(11) = 0 ≤ ack 0` is a legitimate Skipped — the harness was the stale side; fixture now bills exactly 1 whole KAT with a self-assert. Lesson generalizes Issue 081's: a contract change must re-pin its e2e the same day.

## Issue 080 resolved — the sticky-grace marker retired, server truth only (2026-09-10)

- `kat_contribution.rs` deleted (the forgeable `contributed_once.json` is gone entirely); gate predicate `ack.contributed == Some(true)` (server truth ONLY); tests re-pinned both directions; dated removal landed once the fleet was v3 (`143c5a8`).

## Issues 077 + 082 resolved — margin-weighted mining + the OOD axis (2026-09-09)

- Issue 077: the e^{−2M} margin law, OOD axis always-on; T3 verdict DEMOTE (retrieval-similarity margins do not select lint-bearing spans). Issue 082: R1 CONVERGENT VALIDITY DEMONSTRATED (gap −0.7608 on BOTH fresh families — the composition attribution held); `regime_probe` stays opt-in.

## Issues 083 + 084 resolved — the green-zero class and the telemetry-key consumer (2026-09-09)

- Issue 083: all 16 `#![cfg]`-gated test targets got their `[[test]]` rows, verified in BOTH directions (13 exact feature-set builds; SILENT-NOW 16 → 0). Issue 084: filed as 082, RENUMBERED 084 before removal (the OOD issue had consumed 082 — the standing fix is renumber + citation rewrite); `parse_supply` reads `*_micro` first, falls back to `*_kat`.

## Plan 117 — `cargo heal --refill`, the dev/test faucet refill (2026-09-09)

- Composes shipped wire surfaces (`HttpPayreqTransport` + `HttpWetrunTransport`); the client adds no host gate deliberately (prod never distributes a crank token); server truth wins on the gate input; exit 0 iff the final synced balance is positive; crank leg fail-soft.

## Both shell gates could have reported a PASS on an abort (fixed 2026-09-07)

- macOS `/bin/bash` 3.2.57 enters the EXIT trap with `$?` already 0 on an unbound-expansion/eval abort — a trap whose last command succeeds makes the abort exit 0; only a completion sentinel catches it. Both `scripts/ci_feature_guard.sh` + `scripts/ops_nightly.sh` repaired and verified against their real preambles. shellcheck does NOT find this.

## Batch-mining batch records + Role/domain/pipeline full record (was AGENTS.md lines 23–3043)

- Compacted out of AGENTS.md 2026-09-06; the Role/domain records + corpus-build batch narratives live below and in git history. NOTHING was deleted.

## Role

Multi-domain modelless code healer behind the `HealDomain` trait (Plan 001) — developer tooling, NOT game/training/chain. L0 rule distillation → L1 ternary SIMD drafter → L2 syn validator (+ opt-in domain oracles) → L3 Pareto search (opt-in) → L4 LoRA seam (inert unless installed; NOT promoted …)
Commits: `e7b1f89`.

## CF ops surface + the `.env` contract — full record (was AGENTS.md lines 3044–3177; Issues 044/045/051/062/065 resolutions + dashboard-auth state + deploy hazard)

## CF ops surface + the `.env` contract (Issues 044/045 — read before touching ops)

LLM ops plane: `riir-kat-housekeeping` worker, `riir-ops-dashboard` worker, nightly generator (`scripts/ops_nightly.sh`); credentials in `.env` (gitignored; pipe into `wrangler secret put` via stdin, never echo). Issue 051 T8 defer preserved: `fixer_regate` arms stay CF-pinned BY DESIGN (model comparisons).

## The `riir-clippy` auto-continue skill — full description (was AGENTS.md lines 3178–3212)

## The `riir-clippy` skill (auto-continue idle loop)

`.agents/skills/riir-clippy/SKILL.md` (canonical home THIS repo, global is a symlink) encodes the idle-time workflow — 13 queue items (fix issues → finish plans → clippy sweeps → resolved-issue hygiene → batch mining + dry-run → boundary check → substrate-first → benchmark sweep → online unblock → defer-marking → …)

## Production adoption — full record (was AGENTS.md lines 3213–3525; verdict evidence + resolved issues 037/038/050/059/060/061/066/067/068/069/070/071)

## Production adoption — `cargo heal` as the dev-time default (2026-08-24)

Verdict GO (live trial): 12/12 planted fixes landed, 2/2 divergence classes correctly refused, compile gate 2 checks / 0 reverts, idempotent. Global binary + post-mining intake (mining improvement candidates from the healer's OWN usage artifacts; seed inventory 8 ranked classes …)

## Guard-landing protocol — full record incl. the measured story (was AGENTS.md lines 3526–3583)

## Guard-landing protocol — a guard is not landed until the residue is counted

Measured, not hypothetical: the `227637e` guards were correct yet 32 pre-guard residue sites landed the next day. The screen is the claim: `cargo clippy --workspace --all-features --all-targets --keep-going` (not `check` — the guarded classes are accepted by check's typeck and rejected by clippy's; not default features …)

## Plan 001 multi-domain architecture — full record (was AGENTS.md lines 3639–3665)

Plan 001 generalized the clippy-only healer into the multi-domain `HealDomain` framework; Proposal 012's GPU kernel optimizer absorbed as `kernel_opt` (user correction overrode the "new repo" recommendation); cross-domain `--domain auto` fans out with the router verdict as a per-span ANNOTATION, never a gate (the 8-D centroids mis-routed fixtures).

## `kernel_opt`-specific layers — full record (was AGENTS.md lines 3666–3685)

1. `KernelExpertRouter` wraps katgpt-core `pick_domain<15, 8>` (8-dim activity vector, 15 per-category centroids, 15/15 reachable; `build_activity()` the consumer constructor; modelless argmax, zero alloc).
2. `KernelThermalRouter` — Plasma→Hot→Warm→Cold→Freeze (`ThermalTier` `#[repr(u8)]`); the scaffold returns Plasma (modelless-first); Warm/Cold/Freeze require 4090 CUDA + LoRA (deferred to riir-train).

## Feature Flag Discipline — full record (was AGENTS.md lines 3760–3809; per-feature batch narratives + corpus-growth history)

## Feature Flag Discipline

`default` = `["clippy_lints"]`. Per-feature records: rust_perf promotion (Bench 013/015/016/017/020 GOAT; 37/40 benchable rules Pareto-dominant incl. `regex-hoist-lazylock` 5443–5675× …)
Commits: `4bfe3b30`.

## Full text of remaining sections compacted in AGENTS.md (operative boilerplate — archived so nothing removed is unpreserved)

## Boundary contract — read `BOUNDARY.md` first

Full text preserved in AGENTS.md (canonical). Domain test: developer tool, zero game-domain coupling in the default build; enforcement via `../riir-ai/scripts/ci_boundary_contract.sh`; violations file the issue FIRST, add the drift row, then fix.

## Why this is a separate repo (not in riir-ai)

Full text in AGENTS.md. Borrows the drafter+pruner+corpus pattern from `riir-games-quest/quest_grammar` with zero game-domain coupling; default build's only public dep is katgpt-core; opt-in arms consume `../riir-infer` (ternary) + riir-rag (latent_retrieval).

## Documentation Shape

Full text in AGENTS.md: 11-folder numbered `.docs/` book; files inside numbered folders have no number prefix; `README.md` is the build surface.

## Numbering Discipline

Full text in AGENTS.md: monotonic never-reused counters per directory, one counter per directory ENFORCED (Issue 069 T3); katgpt-rs `scripts/numbering_drift_sweep.py` covers this repo. Research-note shape: born-complete records with a `**Status:**` line (RECORD / DISTILLED / NEGATIVE).

## 2026-09-11 — Plan 124: `--config-audit` (post-mining intake classes A+B consumed)

- Class A (default-is-a-named-const-nobody-field-reads) + Class B (assert-only-against-own-Default); probe-verified clippy fires ZERO on the inert shape; riir-chain 1 verified TP / 0 FP. Class C stays an intake row (needs git history).

## 2026-09-12 — Issue 089 T3: `--misses` generalized to every domain + the 09-08 bare-default regression fixed

- Per-domain frontier-ordered authoring queues; en-route: `--misses` had been exit-2 broken since 09-08 (bare default under every standalone mode); the first loader was an undercounting `collect()`; two "clean" clippy `--bins` lanes were INERT (required-features silently skip the target).

## 2026-09-12 — Issue 092 T1: the GW corpus-alignment PoC, measured and closed (defend-wrong NEGATIVE)

- GW precision@60 = base rate 0.017; name/keyword 0.083 = 5× base. Mechanism: surface-trigram distance is not fix-shape structure. Reopen: a semantic fix-shape embedding or a disjoint-vocabulary corpus pair.

## 2026-09-12 — Issue 093 T1: the per-run strategy-posterior PoC, measured WIN (defend-wrong)

- `NonergodicFilter` 41.7% vs 35.2/36.7 (McNemar p<1e-4), misspec-robust, store-independent. Harness lesson: revive-on-posterior-flip fired 356 times, 0 helped (frozen-context retry is the same bytes); revive requires the suppression CONTEXT to have moved.

## 2026-09-12 — Issue 094: trajectory covariability-class mining PoC, measured and closed (defend-wrong NEGATIVE)

- AUC 0.497 = chance; the failure is the STORE SCHEMA's (cumulative counters, last-verdict timestamp — no session axis). Reopen: per-event trajectory rows or balanced per-rule labels.

## 2026-09-12 — Issue 093 T2: the nonergodic driver wiring LANDED (gain-null on no-surface) + the orphan-report Windows blind-leg fix

- Driver `with_observer`/`with_revive` seams + the policy; both arms first-try-perfect on every real scaffold; the family-error test moves to the reopen trigger. Windows fix: canonicalize the git root before pathspec comparison (`\\?\` verbatim form).

## 2026-09-12 — Issue 098: the rule-corpus cross-OOO axis, measured PASS + wired (absorption candidates found)

- TF-IDF cosine (plain TF-cosine REJECTED — generic scaffold swamped rare op signatures); 3 absorption candidates found incl. clippy's own split of one lint detected unprompted (the calibration anchor); `score_history.jsonl` rows gain `cross_ooo`.

## 2026-09-14 — Plan 195 executed (mmorpg-editor issue 150): the UNIQUE carrier index, its reconcile twin, and the clash report that opens the file

- Landed on mmorpg-editor develop `e25f98a4`: UNIQUE index + `working_schema::reconcile_indexes` + the clash row; five plan amendments recorded (EDITOR_SCHEMA mirror + version bump; `drift_split`; duplicates counted before drop). editor-data 876/876 + 10/10.

## 2026-09-15 — Issue 108 T1+T2: the component-necessity flip-rate harness (CVRR at the dispatch seam)

`ComponentOverride` + `heal_fixpoint_cfg` (empty = byte-identical, PINNED) + `--necessity-bench`; smoke e2e's first real finding: `needless_return` solo_resolved=1 but Δdisabled=−17 — solo rate massively understates composed importance.

## 2026-09-15 — Intake class P22: `--platform-audit`, the platform-dead_code decl-vs-use cfg lattice

Items declared ungated whose every use sits inside a platform-gated context — invisible to any single-platform CI matrix. Validated against katgpt-pruners @ `ea4c2873^` (exactly NEON_U8; 1 TP / 0 FP over 5950 decls). First workspace sweep 14 rows → 3 TP / 11 FP …

## 2026-09-15 — Issue 109: the orphan-report FP specimens repaired (foreign-literal attribution + generic serde bridges)

- (a) per-file foreign-literal attribution with the workspace-sibling rescue (`scan_local_crate_roots`); (b) generic serde bridges harvested at turbofish call sites (stillborn → `bridge-cleared`, orphaned → `wire-dto` weak). Lesson: raw-string terminators `}"#` swallow following tests silently — when tests vanish from `--list`, suspect the terminators first.

## 2026-09-16 — the Issue-109 re-sight closed: scan-global struct field sets (the foreign-glob + local-glob shape)

- The bevy migration re-entered 4 rows through the documented undecidable shape; closed by the compile argument (`literal_is_field_mismatch` — a literal naming a field no local same-named decl has provably cannot be any of them); canaries byte-identical.

## 2026-09-16 — P31: the fn-A/fn-B inter-procedural wire-clearance (orphan-report; the riir-kat queue-writer intake)

- `serialized_concrete_param_types` (a fn serde-serializing its own concrete param contributes that type) + macro token-stream scanning (serde calls inside `writeln!`); riir-kat 16 stillborn → 4; remaining conservative gaps on record (turbofish `to_string::<T>`, method-shaped serializers, Deserialize-side classes).

## 2026-09-18 — Issue 124: the ops-plane ladder re-pointed at the riir-llm leaf

- The leaf owns WIRE MECHANICS (URLs, body builders, parsers, `OaiError` = alias of `riir_llm::LlmFailure`, timeouts, bearer hygiene); riir-clippy keeps POLICY (windowed-disable router, stats, pricing, cap). Behavior changes: free-leg 401/403 is STOP-class (was silently shifting the window onto the PAID leg); empty-content falls through; `groq_first` no longer names `dep:ureq`.

## 2026-09-22 — Issue 129: the cargo-heal scoop-bucket 0.1.4 manifest 404 (URL pointed at the v0.1.3 tag)

- One-line URL tag fix, verified end-to-end (sha256 byte-identical). Prevention: prefer the release.yml bucket-PR lane; when hand-editing, copy BOTH `url` and `hash` from the fresh release and curl once before pushing.

## 2026-09-26 — Issue 130: RRSI admission-generalization gate — closed report-only, both unblock paths measured shut

- T1: repo stratum δ = 0.000 (the oracle axis is deterministic per pinned toolchain — a zero-δ floor admits everything). T2 repeats: refuted BY CONSTRUCTION (no timeout/parallelism in the bench path). T2-OOD: the δ=0.247 window spread is corpus-state drift, NOT repeat noise (within-state repeats bit-identical). Live verdict wired into `--gate-calibration`.

## 2026-09-27 — Issue 136: the structural self-mutation lane landed (reef P1+P3+P5, Plan 175)

- `src/structural_admission.rs` (ungated pure: per-kind shape gates, kind-keyed review classes — 4 of 5 `AlwaysReviewed`, the reef P2 secret-shape scan, the `ChainState` CAS machine) + the gated content-addressed store (`.heal/structural/`; every touch re-verifies the hash; `CasRace` on moved state). NOTHING auto-mutates — activation is a separate owner call.

## 2026-10-06 — Issue 144: the dist README + CLI-help audit — T1–T5 landed; T6 dispositioned on the owner's re-arm posture

- T1 dist README rewrite + CHANGELOG (incl. three corrections beyond the audit's evidence table); T2 repo rename; T3 `--help`/`--help-all` split with internal plan/issue ids banned from the user page; T4 `--domain` choices derived from the compiled feature set; T5 EULA/LICENSE + the private-crate leak fixed at the `about.toml` level. T6 dispositioned NOT done: the testnet alias stays pinned (the recorded re-arm posture wins over a cosmetic help-text win).

## 2026-10-10 — Issue 159 CLOSED: the net-pin conflict posture refuses every run at startup — fixed `2e54d205`, verified

Found during the kat_ua (riir-kat 003 T15) landing's guard run; pre-existing and reproducible since `492381b2`. Root cause: under `--all-features` both net pins are on, so the `command_service_url()` conflict refusal fired at STARTUP (via the Issue-153 update check's URL resolution) …

## 2026-10-11 — Issue 089 CLOSED: the frontier-band curriculum delivered report-first; the admission gate stays declined on the record

Landed 2026-09-11→09-12 (`11c1799d` the self-winding tail): T1 `--frontier-report` (per-rule `r/f/n/p̂/LCB₅` + band-mass; snapshots append to `.benchmarks/frontier_snapshots.jsonl` with the `store` discriminator), T2 saturation candidates (report-only), T3 `--misses` generalized to all domains, T5 provenance weighting …

## 2026-10-11 — Issue 139 CLOSED: noise-weighted evidence consumed report-only (T3); T1/T2/T4 terminal-deferred behind the qualified tripwire

T3 LANDED 2026-10-01 behind `noise_weighted_evidence` (report-only `--frontier-report` censoring decomposition; live store 28 rules / 0 unseen — armed but vacuous on this data). T1/T2/T4 DEFERRED 2026-10-01 as measured VACUOUS (10 of 657 n≥2 groups mixed = 1.5%; prior-epoch σ̂ is 0 for 99.75% of groups) …
Commits: `9537e7f3`, `9ad5e21ce`.

## 2026-10-11 — Issue 140 CLOSED: insight-conditioned retry landed with its measured verdict; T4/T5 have an empty input population

T1 (distiller `src/insight.rs`), T2 (admission predicate), T3 (`InsightConditioning` at the `with_ordering`+`with_observer` seams; eval lane `--only insight`) LANDED 2026-10-01 …
Commits: `977ff1e4651c`, `cd756252`, `9cfd0c33`, `b72bb62f`.

## 2026-10-11 — Issue 157 CLOSED: span-conditional contrastive negatives DECLINED-for-now on volume; the tripwire lives in bench 111

Owner triage RESOLVED 2026-10-10 (verdict session `2b8a1316`, rounds 1–3 AGREE): the retrieval-negative consumer is NOT wanted today — ~12 negative pairs over ONE span (the v4 `rejected` label landed 2026-10-08), kill criterion 1 (volume-vacuous); NOT a mechanism negative …
Commits: `b41e1403`.

## 2026-10-11 — Issue 158 CLOSED: the Matryoshka-k re-test tripwire absorbed into its record (bench 109 + AGENTS.md)

The file was a tripwire by its own text; none of T-A/T-B/T-C has fired (corpus still at the Bench-109 generation; no k-subvector consumer shipped). The 133 negative's boundary stands: the shipped FIXED objective wins shallow-k everywhere (rig 134 vs ≤ 130); deep-k corpus-limited at 1.16 labels/span …
Commits: `007435e5`.

## 2026-10-14 — Issue 163 CLOSED: the conflict posture keeps its loopback lane (the --all-features hermetic tier green again)

Verdict AGREE (reviewer session `6bb9b19a`, 2026-10-14): option 1 — reorder the seam in riir-kat — landed `riir-kat 9a36759`: `ensure_net_allowed` checks the loopback/`allow-local` branch BEFORE the empty-overlap refusal (EMPTY check stays ahead of the allowed-set match …)
Commits: `2682d7a0`, `492381b2`.

## 2026-10-24 — Issue 170 CLOSED: the retrieval gate was RED at every latent_retrieval posture (router 60.3% < 72.3%) and no standing lane could see it

Found by Issue 169 T0's paired-baseline cross-check (Bench 120), verified pre-existing at plain `latent_retrieval`. **T1 attributed, NOT a defect:** growth competition at the SHARED 128-slot GlobalFreq vocab …
Commits: `4c02b8f8`, `80fb8920`, `013d5c04`, `746421f5`.

## 2026-10-26 — Issue 171 CLOSED: T0b package-scoped re-checks promoted (the RA pre-filter deferred on measurement, verdict AGREE)

Landed `1f77c585`: `fix_verify` implies `scoped_recheck` (GOAT PASS) — every verify round re-checks only packages the round's writes/reverts (own or dependency) actually touched; clean untouched packages skip the subprocess spawn + JSON parse. Kill-switch `RIIR_REFINE_SCOPED_RECHECK=0` …

## 2026-10-26 — Issue 172 CLOSED: all 16 pre-existing all-features failures accounted (14 fixed, one filed as 173, one closed via riir-dapps 138)

T0 verdict: `ci_feature_guard.sh` Layer 5c runs every test target at `--all-features`, so the 16 reds were a live red CI lane, not a dormant configuration — all 16 re-verified pre-existing at `8d731fd5^` (comm of FAILED sets empty both ways).
Commits: `fd4be603`, `e067e1b`, `6f52f25f`, `4085aa24`.

## 2026-10-26 — Issue 173 CLOSED: `latent_suggest_goat` G2 latency regression fixed at the source (1587 → ~680 µs/chunk), bar made posture-aware

T1 profile (macOS `sample`, line-tables release): the per-query hot path was riir-neuron-db's `Bm25Index::search` score accumulator, not riir-refine — std SipHash on a `HashMap<&[u8], f32>` outweighed the search body.
Commits: `ef8599a`, `12b1af4`.

## 2026-10-26 — Issue 174 CLOSED: CLI tests no longer adopt the box's real `~/.ssh/id_ed25519`; Issue 172's out-of-lane rows green

riir-auth `account_key` adopts `$HOME/.ssh/id_ed25519` IN PLACE as the account key when one exists, so every CLI test that ran `login` with only the account dirs isolated signed with the developer's real SSH identity on a box that had one and a minted key elsewhere — two code paths chosen by the box.
Commits: `7f076057`, `b543c256`, `3b89cba1`.

## 2026-10-27 — Issue 179 CLOSED: kat_account adopts the provider-identity substrate — all six items landed the same day

Landed `95bc8c18` (amo-auth-followup): `kat account` + `--info` render the
Commits: `eae0f05`, `1258eef`, `c130df9c`, `f22a5ec5`.

## 2026-10-27 — INCIDENT: a bare `git commit` in the shared worktree swept a sibling's staged work under the wrong message (`7f965bc3`)

Folded from `.issues/180_incident_commit_sweep.md` (removed per the noise

## 2026-10-27 — INCIDENT: a Protocol-H worktree sweep removed a staging worktree holding an unlanded commit; the misfired follow-up command then wiped a sibling's WIP in the shared tree

Three-fault chain, all measured in the reflogs (session: zed-amo fmt-census
Commits: `a2389e6`, `3a5acfc`, `d58afb51`, `c9923d2f`.

## 2026-10-28 — Issue 187 CLOSED: the migration proposal issue is FILER-authored; no GitHub write credential exists anywhere in the worker

Folded from `.issues/187_migration_proposal_filer_authored_no_worker_write_token.md`
Commits: `c12d9cb`, `0b143d5`, `7dec777c`, `9d35593`.

## 2026-10-28 — Issues 183 + 184 CLOSED: the migrate release law landed (owner-👍 authorization + rule-C weighted voting + the autonomous cron closer), rehearsed live on devnet; the live half superseded by the filer-authored flow

Folded from `.issues/183_migration_release_requires_owner_endorsement.md` +
Commits: `a7a1c13`, `86a1622`, `e968b3e`, `921d2739`.

## 2026-11-03 — Issue 195 LANDED + REMOVED: the escalation-chain placebo arm (the JevAct Table-3 falsification shape) — plus the FROZEN E0432 under-gate fix found while landing it

The three-arm measurement shape for the escalation chain: baseline (no
escalation) / real (seat rerank) / placebo (SAME trigger rate, BLAKE3-seeded
random pick over the pool the seat saw, no judgment). "Seat gain over
placebo" (paired LB95 > 0) is the only gain figure attributable to the seat's
judgment; "gain over baseline" is the harness's. Landing: `--arm PLACEBO`
(seatless, no verifier, frozen-gold scoring, manifest-alone posture — the
arm that LEGITIMATELY occupies the posture where FROZEN previously failed to
compile) + `--arm FROZEN --placebo` (the three arms in ONE pass, trigger-
matched by construction, the ATTRIBUTION verdict with the issue's
refutation language; the pre-registered T4.2 A1-vs-A0 read byte-unchanged
when `--placebo` is absent). The pick formula is auditable:
`blake3(case_id)` first 8 bytes LE, modulo the PRESENTATION_CAP-truncated
pool length. Policy home: `src/escalation_placebo.rs` (+ PRESENTATION_CAP
moved to `escalation_manifest` with a dispatch re-export). The standing
shape + claim-language law: `.docs/08_benchmarks/placebo_arm.md`.

**The defect found en route** (`70d5e072`, the cfg_row_implication class):
`--arm FROZEN` was gated `escalation_manifest` ALONE but imports
`escalation_dispatch` (manifest + a transport) — E0432/E0433 at
`--features escalation_manifest,cf_workers_ai --bin fixer_regate` (verified
before the fix). Now gated `all(manifest, any(seat_rerank, hosted_expert))`
with a loud runtime refusal naming the missing features (exit 2, verified).
Also en route: the INVALID-ledger flush before `exit(1)` in both frozen
arms — `std::process::exit` skips destructors and the BufWriter ledger was
silently lost on an invalidated read (the Bench-119 INVALID_WIRING ledger
precedent says an adjudicated invalid read keeps evidence; verified by
fixture: the wall fires at 20% drops and the ledger now survives).

Fixture e2e evidence (synthetic frozen set, /tmp, instrument proof not a
measurement): determinism bit-identical across runs; every pick verified
against blake3 by hand (c1=1 c2=1 c3=3 c4=1 c5=0); SKIP exit 3 with no row;
lib tests 5/5 at escalation_manifest; clippy 0-warnings at all touched
postures + default --all-targets.

**Owner-gated residue:** adopting the three-arm shape as the STANDING
convention for every future gate-shaped feature (the doc's Generalization
section records the template; the mandate is the owner's call).

Folded from `.issues/195_escalation_chain_placebo_arm.md` (removed per the
noise-reduction rule; claim lease zed-riir-refine-195 honored — claimed and
pushed `5c2851d4` before authoring, closed by this removal).
Commits: `5c2851d4` (claim), `70d5e072` (the arm + the fix), `41613d2c`
(this record).

## 2026-11-04 — Issue 206 corpus half: live-telemetry diagnose + the arm-A writer + the first templated note + the referee's UNDECIDED (support 4 < 30)

The re-open trigger fired (Batch 329 landed `f53555e04`; the sibling's
Batch-330 WIP `entries_57.rs` untouched — disjoint write sets). Harvested
the REAL telemetry both sources: blueprint strata (11 repos, 37 campaigns,
23 rules — 0 candidates) + the four trajectory stores (riir-refine 376 /
katgpt-rs 397 / riir-infer 8 / mmorpg-editor 315 rows; riir-chain's
store decodes EMPTY — 0 rows), aggregated per rule with the W/C component
split. The pinned predicate (attempts ≥ 8 ∧ share ≥ 0.5) flags exactly
ONE rule all-time: `hashmap-with-capacity` — 9/18, ALL W-class, last seen
15 d ago (~5 batches back; vintage disclosed in the note). Recent-14 d:
ZERO candidates. Watch (below the bar, not flagged): `redundant_closure`
0.48, consec 3, 6 d fresh. **Arm B population: zero C-class candidates —
there is nothing to demote** (deferred with that concrete reason, not
contention).

Arm A landed: `FailureClass` (W/C tags shared with
`component::ComponentClass`), `degenerate_context_note` (probe-derivable
values only — class, stage word, counts, share, epoch label; NO fix
content per the scope restriction), `CorpusBinding::compose_context_note`
(the composition gate: stale-epoch refusal + rule-present + diagnosis-
identity → the rendered note; the note never carries the binding digest —
the digest binds the pre-edit epoch, a landed note would falsify it by
construction). 16/16 module tests, clippy-clean, default lib 2835/0. The
corpus edit: `entries_03.rs` hashmap-with-capacity `context_notes: None →
Some(note)` (epoch `ac280021`), counts unchanged; the three annotation
count pins re-pinned 243→244 / 53→52 ×2 with the issue-206 lead clause.

The referee leg MEASURED, verdict **UNDECIDED by the pinned support
floor** (gen-5 admits exactly 4 fixtures containing the rule — 4 < 30,
structural for single-rule arms; no generation can exceed it). The A/B
itself (baseline ac280021 vs note-spliced corpus, one-off dev probe):
atom tables BYTE-IDENTICAL (14 atoms, 0 diffs — atoms are a pure function
of `buggy_code`), healed output of `gen5-k1-hashmap-with-capacity`
BYTE-IDENTICAL — gen-5 heal dispatch is compile-time, corpus entry text
is not an input: the bench axis is structurally identity. The note's real
effect surface (consumer-facing advisory + the latent index's corpus
text) is not bench-measurable. Kill criteria NOT fired (UNDECIDED ≠
miss); the NOTE rides as an annotated rule (normal corpus practice), the
WRITER LANE stays inert until a recent-window candidate exists — no
zombie machinery: 3 small functions over the landed module. Follow-up
recorded in the issue: the n≥30 bar may need re-pricing for single-rule
edits (a per-rule stratum cannot reach 30 on a finite fixture set) — a
referee-design decision, never a silent bend.

Commits: this one (writer + corpus edit + pins + issue + record).
Full diagnose table + honest-scope notes: `.issues/206` (kept open — the
harvest→bind→note CLI verb + arm B re-open on their recorded triggers).

## 2026-11-04 — Issue 203 CLOSED LANDED: the corpus lease migrates to the points read (the shipped `update`/`corpus` dead-end ends)

Filed from the first live-mainnet e2e of the shipped v0.4.0: `corpus`
printed an unsatisfiable rebuild hint and `update` refused naming
`kat_transport` — the plane the pivot deliberately compiles out. Root
cause: the corpus-lease refresh wire stayed on the KAT transport while
the release set moved to the points plane.

**riir-kat `2bc6020`** (the substrate half): the lease READ half moved to
the client tier — `LeaseReadTransport` (get_lease/get_segment) +
`HttpResponse` + `LeaseReadStatus`/`LeaseReadOutcome` +
`run_lease_read_phase` (the contract chain verbatim: decode+verify →
compat → diff fetch → stage → atomic install; no charge, no stamps); the
new `lease_http` feature carries the GET-only `HttpLeaseTransport` half +
the failover machinery (NO `/sync`, NO `/claim`, NO signing, NO QR — the
money surface stays kat_transport-only by construction); `LeaseTransport`
keeps the write half + money stamps as the kat_transport supertrait;
`run_update_phase` delegates the read chain and keeps the out-of-KAT
pause + the charge judge + the charge book; `kat_ua::apply` rides
`any(kat_transport, lease_http)` with the `X-Kat-Totp` factor arm
extracted kat_transport-keyed (the header literal must never ride the
charitable binary — measured bar-3 hard-zero hit, fixed by extraction).
4 new read-phase tests; 538-544 passed at the kat_transport postures,
444 at default+lease_http; clippy -D clean at five postures. COMPLETES
`fad9e1d`'s net-mainnet lib-test compile fix: the devnet const's test
sites now ride the const's own posture gate (the devnet rows are COMPILED
OUT of the pair table + the refill classifier under the pin — gating the
arms, not re-literalizing).

**riir-refine (this commit)** (the consumer half): `points` gains
`riir-kat/lease_http`; `kat_lease_client` re-exported under
`all(points, not(kat_service))`; `points_lease.rs` (`run_points_update_at`
— the offline law, the points dial law, the net pin, the gain renderer;
`resolved_lease_url` shared with the run-context partition);
`run_points_corpus`'s dead-end fork → the working offer; the Update
dispatch points arm (kat_transport keeps the kat lane + its charge book);
the run-context gates `any(kat_service, points)` with generation wording
(scan-surface clean of the bar-1 classes) and the points partition
resolved through the SAME points dial law (an install and the runs that
read it name one partition); `maybe_auto_corpus`'s points arm (the
hands-free refresh works in shipped builds, NotModified silent).
charitable_gate: bar-2 names `lease_http` (GET-only read transport,
explicitly not the money plane); R2 records the standing rule that
`RIIR_REFINE_KAT_SERVICE_URL` can NEVER ride (its name contains the
KAT_SERVICE hard-zero substring — measured: pulling the KAT dial seam in
tripped bar 3, so the points posture resolves through the points plane's
own env).

**Gates + e2e**: CHARITABLE_GATE PASS (hard-zero zero · mainnet 2/12 ·
R2 4/4 · bar-1 zero · --mine typed refusal · leak-scan PASS); refine lib
2852 (points) / 2836 (default) / 2876 (kat_transport) · g10 battery 13/13;
clippy -D clean at default / points / kat_transport / the release set.
LIVE (release-set binary, net mainnet): `update` fetched + installed
epoch 2971 (74 rules) — `never billed`; the second call 304'd; offline
typed refusal; the next scan printed `corpus: running the refreshed rule
set (generation 2971, domains: clippy)` — the installed epoch feeds the
run overlay end to end. Residue (owner acts, recorded in the issue's
sister findings): the tuna.riir.ai custom-domain DNS row; the join
Device-Flow dashboard act.

## 2026-11-04 — Issue 204 CLOSED LANDED: the contribution feed — join arms the auto-send (the owner's UX law), the points plane grows /points/contribute

The fix run-end's "unfixed" evidence now flows to the network when the
user is joined: consent `Answer::Joined` (join writes it, leave
unwrites — the state machine already carried the law) auto-sends
per-rule written/declined counts over the new `POST /points/contribute`
(the joined-identity lane; anonymous stays the `--stats` plane).
Three halves: riir-ledger `a1ee0fb` (the wire DTOs — counts only, the
privacy floor by shape, goldens + the privacy census; the machine label
deliberately dropped — T16.1), riir-dapps `21b461e` (the plane + route:
the run tombstone FIRST-WRITE-WINS, per-rule counters on the points:
family inside the settle anchor's chunked_root fold, the join signature
family + the canonical-order law, the ACTIVE-binding gate with the
typed not_joined refusal; 3 contract tests, 16/16), riir-refine (the
client fold+sign method, the run-end tail — one 📡 line, ~5 s, never an
exit-code change; the join CTA suppressed while the feed is armed;
`tests/points_contribute_feed_law.rs` both directions + the shape
floor). CHARITABLE_GATE PASS. Live-probed: Joined → the tail dials and
surfaces the deployed worker's typed not_found until the route deploys
(the deploy + the bench-018 ledger row are the owner lane); Never/Unset
→ zero data sent. Found + fixed while landing: the points_client env
race (the service-url env test vs parallel client-construction tests —
a static lock serializes; the contribute tests exposed it). The v1
payload carries the outcome strata the run already computes; the
shape-hash miss axis is the v2 wire field when a client-side aggregator
exists — deliberately not invented sloppy.

## 2026-11-05 — Issue 206 CLOSED per delegated-owner verdict: the c′ referee filed as issue 209 (probe-authored corpus repair, full arc)

The corpus half LANDED in three steps: the module (`src/corpus_binding.rs`,
2026-11-04 — diagnose → BLAKE3 epoch-keyed binding record → stale-refusing
compose gate), arm A (the templated `context_notes` writer + the first live
edit on `hashmap-with-capacity` @ epoch ac280021, pins-manifest same-commit),
and the harvest→bind→note CLI verb (`src/bin/corpus_diagnose.rs`,
`289cab470` — 15 stores / 1,539 rows folded, the one candidate mechanically
reproduced, `--bind` proof through the live-epoch compose gate, REPORT-ONLY,
blind-walk exit 2). Arm B deferred with a concrete reason (zero C-class
candidates at the pinned predicate — reopen trigger moved to issue 209 T4).
The referee leg measured UNDECIDED-BY-STRUCTURE: gen-5 admits exactly 4
fixtures carrying the rule's atom (4 < the pre-registered n ≥ 30 support
floor — a per-rule stratum cannot reach 30 on a finite fixture set), and the
bench axis is compile-time dispatch (atom tables + healed output
byte-identical baseline vs note-spliced), so the fixture A/B cannot decide
single-rule note edits in either direction. Delegated-owner verdict (Claude,
round 1, REVISE → **c′**): (a) keep-n≥30 leaves the referee permanently
unable to judge its own input; (b) the zero-flip floor cannot fail when the
edit provably misses the bench axis; (c′) replaces the EVIDENCE SOURCE —
structural-identity certificate (BLAKE3 atom+healed digests in the binding
record) where the axis is provably untouched + a telemetry before/after
referee on the rule's own live failure rate (one-sided Beta-LCB95 on the
failure-rate drop, split at the edit epoch, n ≥ 30 post-edit attempts,
co-epoch difference-in-differences control vs un-noted W-class rules,
8-batch starvation kill window, PENDING never folded into a pass). The
11-04 note re-enrolls as case #1 (post-edit window starts at ac280021).
Batch/multi-rule arms unchanged (fixture A/B + paired LCB95 > 0 + n ≥ 30).
The pre-registration is `.issues/209_cprime_referee_telemetry_before_after.md`
(highwater bumped 208 → 209) — pinned BEFORE any data was read, so no silent
bar-bend. The stale-epoch observation (the 11-04 note's epoch label vs the
live corpus epoch) is EXPECTED: the compose gate's stale-epoch refusal is
the policing working as designed. The note itself stays landed as normal
advisory corpus annotation (annotations carry no GOAT gate). Issue file
removed per the noise-reduction rule — full arc in git history
(`git log --follow -- .issues/206_probe_authored_corpus_repair.md`).

## 2026-11-06 — the scan perf lane LANDED: parallel precompute (3.4×) + byte-weighted ranges + the ⏳/⏱ run-cost lines (owner UX ask, no issue file)

The serial per-file scan was the run's floor. `374394d0f`: read + secret + suggest
hoisted into a scoped-thread PARALLEL phase, default-on
(`RIIR_REFINE_SCAN_PARALLEL=0` demotes byte-identically) — `suggest_file(&mut)`
stays single-threaded by the G4-scratch discipline, so each thread rebuilds its
OWN matcher at the identical posture (lease overlay + active-set + standing
depth policy); the armed escalation seat keeps serial (the hosted
deadline/rate-latch contract); matcher-build failure exits loud pre-thread;
thread panics propagate via `resume_unwind`. Measured A/B same binary on
mmorpg-editor (770 files, 63 MB, ~7 ms/span): 53.3 s → 15.7 s wall (3.4×,
8 threads), stdout byte-identical vs the serial arm, the roll-up (770 files ·
7048 spans · 159 findings) matches. `2986c4a92`: file-count chunks let the
1.5 MB monster file pin one thread — greedy BYTE-PREFIX ranges keep slices
contiguous (order preserved, results byte-identical) while balancing
bytes/thread; re-measured 17.8 s parallel vs 55.5 s serial (3.1× same build).
The same commit adds the two UX lines the owner asked for: the
`⏳ this is CARGO CLIPPY compiling the workspace — cargo refine is waiting, not
working` notice at oracle spawn (an oracle-on 4-file run is 97% cargo clippy:
31.8 s of 32.8 s), and the end-of-run `⏱ clippy | scan | refine` phase-blame
split (only the legs that ran; the oracle-off run's scan leg is the line that
moves). `86324551` (follow-up): dropped a dead `scan_started` shadow in the
parallel arm — an unused-variable red that broke clippy -D warnings (Layer 5a)
for every lane on develop; the outer binding already covers both arms. Both
lines are in the AGENTS.md CLI UX contract (same commit). Direct owner-ask perf
work — no issue file; the full measurements live in the two commit messages.

## 2026-11-06 — Issue 209 T1–T5 LANDED: the c′ referee — telemetry before/after + the structural-identity certificate (verdicts PENDING, case #1 enrolled)

`a6eb6be0` + `a7307895` (zed-ceeedd52@m3, the issue 206 delegated-owner
follow-up): new ungated module `src/corpus_referee.rs` — a store-free state
machine over the dependency-inverted `AttemptRow` view (the state machine + LCB
math + verdict table test at DEFAULT features; the `TrajRowDoc` mapping is the
one `latent_retrieval`-gated seam). T1: `BenchIdentity` — domain-separated
BLAKE3 over the gen-N atom tables + healed output —+
`CorpusBinding::with/verify_bench_identity`; the binding digest domain bumps
v1 → v2 (safe: nothing persisted in the wild; the certificate folds the record
identity; an ABSENT cert field is not an axis move — the pre-209 binding shape
passes through). T2: `split_windows` partitions per-row `last_seen_at` vs the
edit epoch (untouched rows = pure pre-edit evidence); controls = rules with
evidence on BOTH sides; the control drift is a deterministic sorted median
(`f64::midpoint` at even n). T3: the pre-registered bar =
`best_belief_score(f_pre, s_pre, 0.025) − best_belief_score(f_post, s_post,
0.975)` — the Bonferroni split of LCB95 across the two windows (joint ≥95% by
the union bound; the katgpt-core `best_belief` LUT/closed form, zero new
deps); PASS = lcb_drop > 0 ∧ drop > control drift (the DiD gate — the
false-attribution pin); verdict states PASS / FAIL / PENDING /
UNDECIDED-by-starvation (8-batch kill window), PENDING never folded into a
pass; 16 tests incl. the four-state table, the DiD bind, vintage, starvation,
and the enrollment-file round-trip + unknown-version refusal. T4:
`corpus_diagnose --referee [<rule>]` (REPORT-ONLY; the read BUMPS the batch
counter and persists it — a report that forgets its own observations would
re-count the same epoch forever) + `--enroll` (atomic machine-local ledger
`.refine/corpus_referee_enrollments.json`, unknown-version refusal). T5: case
#1 `hashmap-with-capacity` @ ac280021 enrolled (pre snapshot 9 fails / 18
attempts, compile bucket, edit_ts 1793793600); the live read (15 stores /
1,557 rows): PENDING (BelowSupport) — 2/30 post-edit attempts, 6 controls; the
snapshot-over-3-stores population bias disclosed in the enrollment record
(conservative against PASS). Gates: 16/16 referee tests, default lib 2873/0,
clippy −D clean at both postures (default + latent_retrieval --all-targets),
rulewright-first mechanical fixes (6 edits via `cargo refine --verify`) +
manual semantic fixes (`manual_midpoint`, `assert_is_empty`). The referee is
now the STANDING read — verdicts accrue passively as the stores grow; the next
meaningful event is a read at n ≥ 30. The issue stays OPEN until then.

## 2026-11-10 — Issue 220 CLOSED: the adoption-gate REAL-store G3 cell executed (Bench 148)

The G3 cell (katgpt-rs plan 633 T3) ran under lease `zed-m3-i220-g3cell`
(epoch 1794335612, claim `ad0711680`, bars pre-registered BEFORE the run;
instrument `4038536c6`; record `.benchmarks/148_issue220_g3_real_store_cell.md`).
Verdict: honest split — G3-b (5 α-flips, all the zero-rejection tie class at
the α=1 endpoint) and G3-c (3/5 dominant refusals below the 0.90 noise bar;
1-row-evidence refusals flip at ≈p) FAIL as pre-registered; G3-d PASS; G3-a
PASS as NOT-VACUOUS (16/17 destructive consults refused; the one divergence
from the keep-incumbent default is the exact-tie PROCEED at the DEFAULT α —
routed to katgpt-rs issue 994 with the tie-rule widening). `adoption_gate`
stays opt-in; consult quotability is per-consult measured stability ≥ 0.90
(today 2/34: instinct-vwc, auth-unngc); T4 deferred by the delegated owner
(Claude REVISE verdict, session `3e68878e-6d79-42e1-88ad-71167e81eccf`, all
four revisions applied); seat leg unmeasured (0 seat rows). The issue file is
removed per the noise-reduction rule; its full life is `git log --follow --
.issues/220_adoption_gate_consumer_intake.md`. Re-run triggers: the noise leg
when dao/deployer/grams windows grow, the seat leg on armed seat traffic, the
full cell after the issue-994 tie-rule decision lands.

## 2026-11-10 — Issue 219 REMOVED (done): the gist-rs → riir-ai org migration closes

The issue file is removed per the noise-reduction rule; every residue it
tracked is landed or owner-confirmed. A2 (prod redeploys: kat-service gen-2
net-leg at `49a59d0`, reflex-site `84730a68`, rethink `2108dbd0`) CLOSED
2026-11-08 with all five live surfaces probing 0 gist-rs org refs; A3 (the
4090 disk-full incident) RESOLVED 2026-11-08 with the gitsync lane verified
end-to-end over the flipped remotes; and A1 (the Actions PAT/secret rescoping)
is recorded DONE by the later 221 session (issue 221 P4's deprecation
sequencing: "issue 219's A1 PAT rescope already done"). The drift-ledger
observations (amo's 2026-11-10 remote flip, the ENOSPC misdiagnosis lesson,
the 308 redirect confirmation, the game `.git` lock sweep) live on in git
history (`git log -- .issues/219_gist_rs_org_migration_owner_residue.md`);
the cross-repo landing records stay in dapps bench 018 (`c0fa14f`). Removed
at HEAD `22666bfa8` lineage; the `.highwater` (223) is untouched — numbers
are never reused.

## 2026-11-14 — Issue 236 LANDED/REMOVED: the shrink-to-fit exact-fill guard (G5c)

The live wrong-heal from riir-infer's int_ref lane (six dead
`shrink_to_fit()` heals on exact-fill builders, hand-reverted at riir-infer
`7340300`) is closed at the root: the proposer's new G5c refuses the fire
when the hint is a pure product (`m * n`) AND the push structure PROVES the
exact fill — a single unconditional chain (`for 0..m { for 0..n { push } }`
shape: every non-leaf level pushes only through its unique top-level child,
leaf = exactly one unconditional top-level push, no `break`/`continue`/
`return`/`?`, no shadow re-let, no other len-mutator in or beside the chain,
every bound derivable) whose bounds multiset equals the factors multiset.
Anything unprovable keeps the incumbent fire (`n * 2` + one loop is the
shipped over-provisioned arm; a guessed hint still fires) — the miss costs
nothing, the wrong heal costs a revert. Two bound-extraction fixes came with
it (same admission logic): inclusive ranges (`0..=n` iterates n+1) and
non-zero-literal starts (`2..n`) are now UNRESOLVABLE bounds instead of
matching the end text. 13 new tests (the I236 class silent; sibling loops,
conditional leaf/child, outer direct push, straight-line push after the
chain, break, inclusive inner, shadow, mismatched factors all still fire);
3890 lib tests green; clippy `-D warnings` ×3 postures; real-lane screens
post-guard: riir-infer int_ref ops+tensor 0 emitted, riir-games (230 files,
2102 spans) 0 emitted. Score-bench run 254 appended (no floor movement).
Binary rebuilt + installed at the release set before push (bin-age law).
Residue: the full workspace compile screen was NOT run (cycle budget — the
tier-1 grep counts ~30 hand-authored `shrink_to_fit` sites in riir-games,
none healer-emitted; the rule's suggest screen over that lane is 0, so the
emitted-class residue is 0 in both dense lanes). Issue file removed per the
noise-reduction rule; full life: `git log --follow --
.issues/236_shrink_to_fit_wrong_heal_exact_fill_builders.md`.

## 2026-11-14 — Issue 232 T1 LANDED: the consumed-window ledger (the T³
holdout-epistemology extraction's strongest item, report-only first)

Feature `consumed_window_ledger` (opt-in, default-OFF, no implies) ships
`src/consumed_window.rs`: the ledger of WHICH outcome windows each selection
consumed (BLAKE3 digest over the canonical traj-row encoding, store key
order) + the per-window REUSE counter + the per-selection index + the
per-event log; versioned JSON persistence (atomic tmp+rename, cold-start on
missing, loud refusal on unknown format_version). The verdict law is
report-only end to end: `WindowRead::Consumed{reuse}` names the re-judgment
UNDECIDABLE, the report line pins the word, and NOTHING refuses — the
replay runs byte-identical to the ungated call. The traj-store hook
(`consumed_window_digest` + `recompute_elo_with_ledger`) composes with
`latent_retrieval`; the CLI lane (`--recompute-elo`) consults the persisted
`.refine/window_ledger.json` and prints the line (smoke-verified: FRESH →
reuse=1 UNDECIDABLE → ledger persisted, replay idempotent both runs).
G1 fixture `tests/consumed_window_g1.rs` ([[test]] required-features row:
consumed_window_ledger + latent_retrieval — the green-zero trap fenced):
own-window flags, disjoint-window proceeds, the k-th-reuse probe pinned at
k=2, and the synthetic-truth degradation over an 8-round self-confirming
append loop (truth = the PL conversion of the seeded win probabilities;
deterministic integer-arithmetic sampling — no RNG, the global-rng-gate
discipline). Class honesty: reusable-holdout / adaptive data analysis
(Dwork et al., Science 2015) + Bai et al. arXiv:2010.05843 are the known
classes; the delta is the surface ledger, never a novel mechanism; NO T³
constant imported (the knee, if a cell ever arms one, is measured here
first). Posture gates: clippy ×4 postures (lib + bin), lib tests 3890
default / 4035 feature+latent / 3895 lone-feature, fmt, feature-off
byte-identical by construction. Landing commit: the T1 row in `.issues/232`
names it; the issue stays OPEN with T2–T5 unchecked (the correlation cell
is the next gate per the proof-path ledger; no promotion talk before it).

## 2026-11-14 — Issue 232 T2 LANDED: the half-split agreement readout (the
T³ ⟨∇L_A,∇L_Q⟩ gradient-free analog, report-only first)

Feature `half_split_agreement` (opt-in, default-OFF, no implies — std +
blake3 only) ships `src/half_split.rs`. The reading was adjudicated at
design time: an entry-level random rule split was REFUSED (two scorers
over disjoint rule sets cannot agree on a rule id by construction — a
dead readout), so the corpus's A/Q split is realized as the corpus's two
text surfaces — the A half = each rule's trigger exemplar (`buggy_code`),
the Q half = the resolution exemplar (`fixed_code`); pick-agreement =
both views name the same rule over a shared neutral probe set. T³'s L2
lesson is encoded: a probe confirmed only by the surface that produced it
is self-confirming — agreement requires BOTH views. Class honesty:
query-by-committee / ensemble disagreement is the cousin; the delta is
ONE predictor class over two corpus views (disagreement localizes the
PROBE — view-ambiguity — never predictor diversity). The scorer is
exact-integer cosine over the `span_embed` i8 vectors (Issue-940 family:
canonical rule-id walk, sequential folds, one strict tie rule = equal
score → lexicographically smaller id; BLAKE3 digest over the canonical
encoding with f32 scores as exact bit patterns). Calibration by
construction (both views share the embedder + scale — no transform, no
softmax); no T³ constant imported; no decision threshold exists (rates +
mean gap only) — T3's multiplicity predicate owns any arming. The CLI
lane `--half-split-report [PATHS…]` probes fixed 12-line windows (window
= stride), refuses BLIND reads exit 1 (no compiled domain / zero probe
spans — never a green zero) and refuses feature-less builds exit 2 (the
corpus-gap shape; the positive dispatch is feature-gated WITH the flag
refusal so the bin compiles at every posture). Real-tree smoke: 1574
rules, 34807 windows over src/, pick-agreement 9.7%, mean |top1 gap|
0.0293 — the lane runs; what the signal predicts is the correlation
cell's question. G1 `tests/half_split_g1.rs`: the digest pin (df6ea53e…,
re-pin only with a recorded reason), view-mapping self-match pins
(integer-exact 1.0 on the owning view — engagement proof), the agree
axis (both-surfaces concat → both views name the rule), the flip axis
(crossed concat → A=iterator_push, Q=read_exact — the close call being
priced is read_exact's one-token-different buggy/fixed cousin), the
honest tie row (zero vector → 0.0 everywhere, reported never declined),
input-order independence, refusal-vocabulary absence, and the CLI lane
end to end (window partition, content sensitivity, same tree → same
digest, blindness refusals). Posture gates: clippy `-D warnings` lib ×4
+ bin ×3 postures, lib tests 3890 default / 4037 feature+latent / 3897
lone feature, fixture 5/5, fmt clean, pins_manifest PASS, numbering gate
PASSED, bin mode-flag pins pass. Pre-existing disclosure: at HEAD
e9934610, `corpus_stats_needle_tests` FAILS (kernel_opt needle 1097 vs
runtime 1081 — Batch-357/360 kernel corpus growth vs the needle; the
zed-m3-b357-moeshift lane's accounting, plan 367 lease live — yielded,
not fixed here) and `cf_workers_ai.rs` cannot parse under edition-2024
rustfmt (`gen` as an identifier — the gate's skip_children invocation
still reads lib.rs clean; noted, not fixed). The issue stays OPEN with
T3–T5 unchecked (the correlation cell is the next gate; no promotion
talk before it).

## 2026-11-14 — Issue 232 T3 LANDED: the multiplicity-gated arming
predicate (L1's ordering law)

Feature `multiplicity_gate` (opt-in, default-OFF, no implies — std
only) + `src/multiplicity_gate.rs` + `--multiplicity-report`. The
fence: a surface failing reuse-dominance (`total < 2·units`, exact
integer) refuses `OnePassSurface` — 1-pass surfaces (the chain/quorum
shape) never arm at any multiplicity, and the refusal is structural
(no bypass constructor). The knee = the encounter-mass median (largest
m with `2·mass_above(m) ≥ total`; exact-half ties arm LATE) — measured
per surface from the histogram, nothing imported (T³'s 4-pass knee is
training-surface). The gate = `σ(1.0·(m − knee))` over the unit's OWN
counter — sigmoid never softmax (the fixture's same-knee
different-shape bit-identity row is the discriminator);
`armed ⟺ gate ≥ 0.5 ⟺ m ≥ knee`, `gate(knee)` bit-exactly 0.5, no
second threshold anywhere. Issue-940 reclassification recorded at the
site: the knee integer-exact, the gate VALUE an f64 exp render — local
report-only, never a sync crossing. The real surface (the fixer's
per-rule outcome encounters in `.refine/trajectories.kv`, folded per
`lint_key`) measures on this box: 18 units / 229 encounters / repeat
share 92.1% → REUSE_DOMINANT, **knee 51**. The real-surface finding:
the store legitimately carries zero-outcome rows (seed/pending tier-1
rows — 21 of 144 here); the feeder excludes them with a named count
(`excluded_zero_outcome_rows` + one stderr disclosure line) and
measures encounters (verdicts, not row existence), while the module
`MalformedZero` law stays for true histogram input. Blind/corrupt
refuse exit 1; ONE_PASS is a measured verdict (exit 0). G1
`tests/multiplicity_gate_g1.rs` 7/7 (truth table with byte-identical
unarmed vocabulary, per-surface knee measurement + order independence,
the [2,2,4]→4 tie row, the fence incl. the exact `total == 2·units`
boundary pass, never-softmax bits, blind/malformed discrimination, the
store e2e seeded [6,2,1,1] → knee 6). Posture gates: clippy `-D
warnings` lib ×4 + bin ×3, lib tests 3890 default (byte-identical to
the T2-era baseline) / 4038 feature+latent / 3897 lone feature, mode
pins pass, pins_manifest PASS, numbering gate PASSED, lease lint
clean. Pre-existing disclosures (not mine, routed): the fmt gate reds
on unpinned `.plans/b360_g1_preflight.rs` (committed unformatted by
the Batch-360 lane at `2276a6c2`) and `cf_workers_ai.rs` still
unparseable under edition-2024 rustfmt (the `gen` issue). The issue
stays OPEN with T4–T5 unchecked; the correlation cell stays the
standing gate.

## 2026-11-14 — Issue 232 T4 LANDED + CLOSED MEASURED-NEGATIVE: the
source-case-first gate (L3's law)

Feature `source_case_gate` (opt-in, default-OFF, std only) +
`src/source_case.rs` + `--source-case-report`. Two mechanical decline
classes only: NoOp (fix byte-equals the trigger or is empty) and
Uphill (cos(fix,buggy) > cos(fix,fixed), SIGNED + EXACT integer —
sign quadrant first, then the squared cross-multiplication, i64 with
~67× headroom; strict > so ties pass and the near-identical-exemplar
cousin resolves epsilon-free). No distance floor — the random axis is
a continuous reported metric (mean max-cosine), never a decline class.
The confusion readout weighs verdicts by the rows' outcome counts;
no-rule and zero-outcome rows disclosed; the T1 hygiene line consults
the ledger READ-ONLY (never saves). The G2 bar was PREREGISTERED in
the claim commit `709a521d` before any measurement: recall ≥ 50% AND
false-decline ≤ 10%, else the gate closes with the numbers.
**The lived-store readout on amo (126 rows, win 182 / fail 15):
recall 20.0% (3/15), false-decline 23.6% (43/182) — MISS on BOTH
legs; the wiring cell does NOT open; the gate closes
measured-negative.** The structural confound (the finding): a winning
fix is typically a minimal edit of its trigger text, so it embeds
closer to the rule's buggy exemplar than to the fixed exemplar — the
Uphill class mis-declines ~93% of the time on lived data. The
comparator itself is fixture-proven correct (role inversion flips the
verdict); what failed is the signal's lived alignment, not the
arithmetic. Re-open condition: a store that durably splits verified
from compile-only wins could re-read the false-decline axis against
pure lint-resolution truth — a NEW pre-registration, never a silent
retry. G1 `tests/source_case_g1.rs` 7/7 + module tests 7/7 (the bar's
MISS and PASS shapes both demonstrated on fixtures). The feat+latent
counts now RECONCILE: each session's number is feature-set-relative
(shared baseline 4030; T2's 7 + T3's 8 + T4's 7 gated module tests
each measured with their own feature + latent) — the T3-era "−7
discrepancy" was the T2-vs-T3 test-count difference, no stale-target
artifact. The issue stays OPEN with T5 unchecked; T5's premise (a lone
held-out signal never reverses an armed lane alone) is unchanged — its
composition reads T3's arming + T1's window verdict, not T4's declined
signal.

## 2026-11-14 — Issue 232 T5 LANDED: the two-signal composition (L5's law)

Feature `two_signal_composition` (opt-in, default-OFF, no implies — std
only) + `src/two_signal.rs` + `--composition-report` (+
`--propose-reversal`). The law: a lone held-out window must never
single-handedly reverse an armed lane (L5: the holdout signal ALONE was
+0.021 WORSE than nothing). A reversal COMMITS only when BOTH landed
signals agree — the window half is FRESH (T1's ledger; a consumed
window's signal is UNDECIDABLE and corroborates nothing, independent of
the arming side) AND the arming half corroborates (T3's OWN consult says
the premise failed below the knee, or the surface refused on the
`OnePass` fence — no new threshold, no new constant: the composition
only ANDs two landed predicates). Blind and malformed surfaces yield NO
composition at all (exit 1 — a blind readout composes nothing, never a
verdict). The truth table is 2×2×2 (consult × freshness × proposal) and
exactly ONE row commits — the fixture pins the whole table. The
committed decision is ONE artifact carrying every fact that produced it
(versioned render, v1); candidate probes evaluate on side state
(`SideState::fork` — T³'s φ is throwaway) and the serving artifact
mutates ONLY through `commit`, which applies its closure ONLY for a
Commit verdict — no bypass constructor, the discipline is structural.
Report vocabulary only: UPHOLD/COMMIT/UNDECIDABLE are verdicts, never
phrased refusals (the banned word family greps clean). T4's closure is
respected: the composition reads T3's arming + T1's window verdict, not
T4's declined signal. **Real-store smoke on amo:** the live traj store
(24 zero-outcome rows excluded, disclosed) measures reuse-dominant →
consult at the knee HOLDS; the canonical digest `3691a6472d82` reads
FRESH in the ledger (reuse=0, READ-ONLY — the report never records);
no proposal → UPHOLD/no-proposal (the standing state); the hypothetical
proposal → UPHOLD/lone-window — the L5 law demonstrated on lived data.
Refusals: the charitable posture (latent only) refuses `--composition-
report` exit 2 naming the rebuild; `--propose-reversal` alone refuses
exit 2 (a modifier guard in BOTH parse_args and the pinned
validate_mode_flags matrix, BEFORE the no-mode error — the ordering
law; the mode is standalone, the modifier alone is not, and the mode's
dispatch arm returns before validate — the valid pair's remaining
validate verdict is the scan-mode no-mode error, pinned as the
discharge proof). **G1** `tests/two_signal_g1.rs` 6/6 (required-
features the full composition set): the lone-window refusal row (write
path shut, serving byte-identical), the corroborated commit row (the
one write path fires), the side-state probe seam (fork mutations never
touch the serving artifact), the consumed-window UNDECIDABLE on the
real ledger (poison independent of the arming side), the store-surface
e2e (measured knee 6; the ledger read stays read-only — the file never
appears), and the pure-function + one-committing-row truth-table pin.
Module tests 8 pure + 1 producer-gated. Gates: clippy `-D warnings` lib
×6 postures (default / no-default / lone / +latent / +ledger / the
full composition set) + bin ×3 (default trio / full / no-default), lib
tests 3890 default (byte-identical) / 3898 lone (+8 pure) / 4038
(+latent) / 4052 full posture, fixture 6/6, bin tests 37 passed + the
PRE-EXISTING `corpus_stats_needle_tests` failure (kernel_opt needle
1097 vs runtime 1081 — the disclosed zed-m3-b357-moeshift lane's
accounting, plan 367 lease live, yielded), mode-flag pins pass (the
standalone table row + the modifier guard row), fmt clean on touched
files (the pre-existing b360 + cf_workers_ai disclosures unchanged),
pins_manifest PASS, numbering gate PASSED, lease lint clean. En-route
repair (disclosed): `tests/consumed_window_g1.rs:157` — a PRE-EXISTING
unused `digest` warning from T1's landing (the test target was outside
that cycle's lib+bin clippy gate) silenced; `src/two_signal.rs` took
the rulewright's 5 mechanical edits (doc backticks, the writeln
newline law) + 1 manual residual (a backtick site the fixer missed).
The issue stays OPEN with nothing checked remaining — T1–T5 all
landed; the correlation/utility cell (each signal vs later measured
holdout deltas) is the standing gate before any promotion talk.

## 2026-11-15 — Issue 237 CLOSED-NEGATIVE + removed (the noise-reduction rule); issue 238's blind-class claim line made canonical

**237 — selection → composition descent** (bench 151 `4a35b11b`, zed-07a26ed5@amo, lease folded with the verdict): **NO-GO** — arm-a compose-all 0.9643 = arm-b order-only 0.9643 byte-identical (the ordering axis is a measured NO-OP); arm-c fitted-level subset 0.3929 (Δ−32 resolutions to save one created lint); falsification HOLDS; the damage concentrates in the 24 multi-target fixtures — composition breadth is the fixpoint's fuel, not over-composition; `K_ij` = 0 disclosed. Re-open ONLY on a pair-effect-pricing consumer. Instrumentation stays report-only (`--composition-ab`, bench-only behind `score_bench`; default heal path byte-identical). Full text: git history of `.issues/237_rating_energy_composition_descent.md`.

**238 — claim-line format repair** (the 1176 blind class, found by this sweep): the live lease (zed-m3-ane-domain, the Plan 377 session) sat embedded in the Status line, invisible to `claim_lease_check --item 238` ("no claim line on any file numbered 238"); the lint passes such lines as clean because it only validates CANONICAL lines. Reformatted to canonical — holder/epoch/expiry verbatim (1794670478 → 2026-11-16T15:34:38Z).

## 2026-11-17 — Issue 238 CLOSED + removed (the noise-reduction rule): the wide-posture lib suite wall 990 s → 217 s (T4 pool-size derivation)

**238 — wide-posture lib suite 23 min** (T1/T4/T5 by zed-amo lanes, T2/T3 refuted; leases folded in-file; removed `876fbdd7` + `44ca8bdf`): **T1** — per-test timing at the wide posture (nightly `--report-time`): the wall was ONE test, `span_source_defaults_delegate` at 1140 s (6 fixture evals; ~94% of all test-time in the top-12); H3 (matcher rebuilds) REFUTED (58.6 s total), H2 not binding; nextest REFUTED (no scheduler beats a single-test floor), T2 refuted-prerequisite. **T4 — the pool-size derivation (`src/draft/headroom_probe.rs`):** the lever was INSIDE the eval, not across tests — `suggest_all_domains` retrieves `max(top_k, RERANK_POOL)`, so all 8 depths ≤ RERANK_POOL share one identical retrieval+mark+rerank pool and the depth only truncates; the probe now issues ONE query per pool size (10 queries/span → 3) and derives each shallow depth by `canonical_rank` over the truncated prefix — byte-exact by construction (canonicalization stays AFTER truncation, never over one deep ranked list; the module law survives where it bites: recall@37 is not automatically ≥ recall@33). Cross-test eval sharing REJECTED on guard grounds (the T0.0a delegation + determinism tests compare independent computations; a cache vacates them). `demonstrability_gate` keeps the per-depth loop (its per-domain depth scaling makes the truncation count a scaled quantity). **Measured (amo, AC, load ~6–8 with sibling i1186 quantize cores busy — both arms same box same window):** wall test 1011.6 s → 210.6 s; full wide suite 982–990 s → 217.05 s (4570/0, +1 passed = the new guard, +1 ignored = the one-off — counts consistent); per-eval 169 s → 38.5 s (linear 231/6, 115/3, 77/2). G1: one-off full fixture-set derived-vs-per-depth equality PASS; standing ~2 s guard `span_source_depth_derivation_matches_per_depth_queries` pins the law at every posture; clippy −D ×4 postures. **T5** — the wide posture rides `agent-mail rig run --shared --est` off m3 (AGENTS.md Build Commands). Standing residue: the suite floor is now the parallel `span_source_defaults` (6 evals, 210 s) / `retrieval_sweep_report` (210 s, retrieval_eval) pair — retrieval_eval's sweep is the NEXT fixture-economics lever (same class, unexamined; does NOT move the wall alone, the co-floor is guard-protected). Full record: git history of `.issues/238_wide_posture_lib_suite_23min_parallel.md`.

## 2026-11-16 — Issue 240 CLOSED + removed (the noise-reduction rule): the 8b06a45 sweep's three non-compiling classes repaired + guarded

**240 — wrong heal: contains_key on `LocalKvStore` + closure-move filter + guard-collapse** (filed + closed same day by the plan-378 figure-render lane's repair arc, `02c665665`; lease closed in-file): dapps' 2026-11-11 `8b06a45` mechanical sweep (76 edits) landed THREE non-compiling classes — (1) E0599 `contains_key` on `LocalKvStore` (~30 sites) repaired UPSTREAM riir-neuron-db `ef2e249` (the zero-alloc `contains_key(&[u8]) -> bool` probe; call sites keep clippy's spelling); (2) E0382 closure-move (`.filter(f)` where `f: impl Fn(&T) -> bool` re-moved per iteration, `pay.rs`/`deposit.rs`) repaired dapps `2dde9e9` (`.filter(&f)`); (3) E0004 guard-collapse (the sweep folded a `Dispose::Zero` return into a match guard, uncovering the all-zero fall-through, `migrate_sweep.rs`) repaired dapps `2dde9e9` (pre-image nested-if). Root cause of the false green: the sweep's verify ran DEFAULT features while dapps' whole kat plane is opt-in (`#[cfg(feature = "kat_ledger")]` et al.) — the edited modules compiled OUT (the P20/P43 class one layer out: lib modules gated on non-default features, which no fix-lane audit reaches); standing lesson recorded: a sweep touching feature-gated files owes an `--all-features`-or-documented-posture check. Rulewright guards: `unnecessary_get_then_check` already declines foreign receivers post-235 (fixture-pinned), NEW `redundant_closure` fnval loop-depth/multi-use guard (`02c665665`, 4 fixtures), `collapsible_match` already guarded `fa6f64f8b` (fixture extended) — divergence table updated. Wave residue screened repo-by-repo (the 6 repos the katgpt-rs-33@amo wave touched): repaired (dapps, rethink 11-13) or verified sound (neuron-db, reflexer, viewbridge) — no unmeasured residue. **Owed at the next rig window (amo/bmo offline at close): the full `consumer_residue_sweep.sh unnecessary_get_then_check` general-population walk.** dapps green at the kat-service posture (670/0, the plan-378 role_flows lane unblocked). Full record: git history of `.issues/240_wrong_heal_contains_key_on_localkvstore.md`.

## 2026-11-16 — Issue 233 T3 COMPLETE: the calibrated-dispatch G2 + value cell (Bench 156) — NOT-PROMOTED

**Bench 156** (zed-m3-i233-g2@m3, m3 quiet window, preflight PASS both ends, powermode=2(high) disclosed): the G2 cost + real-scan value cell for `calibrated_dispatch` — instrument `examples/calibrated_dispatch_g2.rs` (one process = one arm; 6 interleaved invocations A,B,A,B,A,B over 1,371 files of riir-refine/src + katgpt-core/src; top_k 8; warmup + 3 timed passes). **Verdict NOT-PROMOTED — the feature stays opt-in, out of the release set**: recall half PASS (census re-run at the current corpus: 46/46, 0 losses; perf FnDecl 49/49 LCB 0.927 + HotLoop 24/24 LCB 0.862 hold); G2 added p50 PASS (pooled +0.055 ms, clean pairs −0.6..+0.4 ms); G2 p95 UNDECIDABLE at the noise floor (a 5 ms bar = 6.6% of the ~76 ms per-file base; round b3 inflated 24% by a cross-run event — disclosed in the record) and mechanism-bounded (the feature's entire added work is a 3-row consult per chunk); **value leg FAIL — armed drops 24 of 251,697 real-pool rules (0.0095%) vs the full fan-out and retains +451 rules vs the incumbent dispatch (refuses 6,343 of 7,077 non-ALL Perf chunks)**. The incumbent hand-registered dispatch itself cuts only 475 slots (0.19%) on the real lane — the landing caveat now measured there. The gate's worth is the REGISTRATION BAR (a widening consults `verdict_of` before its row ships); re-open triggers recorded. Instrument note: the first cell's emitted `drops_shared` field carried the retained count (mislabel fixed in the same landing; the verdict arithmetic read the correct pool/retain sums). Record: `.benchmarks/156_issue233_t3_g2_cost_value_cell.md`; the lease folded in-issue. Expired-lease folds same session: `.issues/224` (zed-amo-b352-lone, holder offline, T5 stays release-gated) + `.issues/233` (zed-amo-i233-t3, re-claimed then folded).

## 2026-11-24 — Issue 255 CLOSED (fixer decline-guards classes 4–5, all tasks + the post-clear corpus half same-day); issue file kept as the record

**255** (zed-896d73d6@amo, lease folded into the issue's `**Lease closed:**` row): T0 reproducer recovered via the new `corpus_diagnose --dump-shapes` raw-row probe (`926d1608`) — the class-4 defect was NEVER a rust_perf deletion rule: `let_unit_value`'s `is_provably_unit` claimed `Expr::Loop` is `()` while `loop { break now; }` carries the break VALUE (the riir-ai shop_seek binding, success=1/fix-EMPTY store row); the guard `loop_breaks_with_value` refuses wholesale (nested value-breaks refuse conservatively; while/for stay unconditional — break-value illegal there) + T1's class-5 guards in `vec_with_capacity` (`file_const_int_types` in-file const census + `cast_as_usize_if_known_non_usize` verify-cast + the `usize_text` separator strip closing the `6_` emit) landed `a666ddfd`; T4 residue measured ZERO (the two never-compiling shapes cannot land by construction; the compilable `6_` greps zero fleet-wide). The Batch-407 sibling landed `f484ef82` mid-session and cleared the shared worktree hours before the scheduled wake — the post-clear T3 half executed SAME-DAY: context notes on the `vec-with-capacity` (entries_01) + `let_unit_value` (clippy corpus) rows, the `issue255_class5_with_capacity_census_gates` corpus gate, count pins annotated 341→342 ×3 + unannotated 52→51 ×2 + the verdict-class alternation's new `class-5 guard record` token (the issue-206 new-class precedent), score-bench at the landed tip (`aded959a`, gen-1 FLAT — heal 0.9643/created 0.0179/edits 70/vocab 97 identical — the no-regression record; the v1 set carries no let_unit_value fixtures, the exercising surface is the gen2 k-ladder, first-append admission-gated, not run), pins_manifest NOT owed (note-only), `--dump-shapes` CLI row in corpus_referee.md (`e8290753`). 3976/3976 lib GREEN; clippy `-D` GREEN. EN-ROUTE: the first score run of the session appended a MISLABELED row (binary = bdbab798 code, run-time cwd sha = f484ef82 — the row's sha reads the CWD's HEAD at run time, the binary's stamp the build-time worktree HEAD; they diverged because the sibling landed mid-build) — truncated pre-commit (JSONL 255→254 + the frontier snapshot's twin row) and re-run at the aligned tip; the lesson: run score-bench from the tree whose sha you intend to stamp, or verify binary stamp == cwd HEAD before reading the row. Also en-route: the boundary-guard sweep caught riir-ai C6 RED — `ega_lora.rs` grew 523→525 in the rulewright sweep `67ccc867b` (chunks_exact→as_chunks, +2 mechanical lines, diff-verified zero training semantics) without its re-pin; repaired UP with the reason in riir-ai `b7cb65ca6` (the honest-up-pin class), contract clean (34 repos, 521 dep edges).

## 2026-11-16 — Batch 365 LANDED: the hydradb SECOND storage tranche (Plan 379 T3 / Research 411)

**Batch 365** (zed-m3-i379-tranche2@m3, claim `58cfa55a6`, m3 quiet): rust_perf 347 → 353 (`entries_81`, +6) — `existential-witness-early-exit-scan` (io, the BENCHABLE GOAT lead: MEASURED ParetoDominant 3/0/0 two-run stable 5.98x/5.70x/3.78x then 6.17x/5.85x/3.76x at [1K,16K,256K] candidates, allocs 0→0; predicate ARITY dispatches the scan shape — an ∃ check (isolation: does one edge survive?) runs the prefixes sequentially and stops at the first witness while a ∀ enumeration (detach: needs every survivor) keeps the full reads, never an arity-blind scan, never an early exit on a predicate that needs the last prefix; write.rs:3157-3166) + `wal-watermark-pinned-before-snapshot` (io, NotBenchable-by-domain — capture the durable WAL id BEFORE pinning the snapshot; a base with last_wal_id=0 forces every tail walk over the whole WAL history which GC may have partially collected; index_store.rs:114-125) + `tail-walk-cost-cap-declines-to-rebuild` (io, NotBenchable-by-domain — a hard input cap on a walk whose cost grows with write ACTIVITY not with output, refusal = the typed Unavailable decline to the full rebuild; the regime TWO-SIDED in-source: the xlog delta path deliberately has no gate, "There is no cost-based decline: the xlog scan is O(delta) by construction"; config.rs:113-121 + index_store.rs:219-226) + `frozen-artifact-plus-delta-tail-overlay` (caching, NotBenchable-by-domain — base epoch + bounded tail overlay + the every-call pointer re-read; an older base serves when the newest is past the read epoch; query.rs:7571-7657) + `pending-claim-registry-take-consumes-drop-clears` (concurrency, NotBenchable-by-model — the CITE-CORRECTION of the staged catalog-memo row: the verified site is the pending write-back sweep registry's take/Drop pair, consume-on-read + Drop clears untaken, no TTL/sweep/GC; the bloom clause NOT verifiable at the cite and dropped, the correction recorded in Research 411; write.rs:74-103) + `one-shared-disk-cache-not-even-split` (caching, #6, NotBenchable-by-domain — the even 48 GiB/64-scope split starves the skewed tenant; ONE pool, ONE eviction order, tenancy prefix-keyed; the QUALITY ordering fixture-pinned). T0 re-verified at the pin `9166374`; T1 dedup re-verified at authoring HEAD (filter-count-to-any owns the iterator-shape fix — the arity dispatch is kin-compose; the rest unowned). Fixtures b365 12/12 standalone pre-entry (FOUR fixture defects caught: an ∃-arity OOB index, two F4 model errors — the serve logic never compiled a newer published generation when an older one was cached — and an Rc/RefCell borrow-shape mismatch, restructured to the shared-registry shape). Gates: clippy -D ×3 postures 0, lib 3916/0 + 3947/0 bench, retrieval floors HELD, pins_manifest (353/15/138) + prose agree incl. the kernel-side witness 347→353 + 5 count pins + 3 annotated pins + health_views. GOAT record: `.benchmarks/155_batch365_goat_cells.md` (highwater 155, dual-allocation clean). The plan's numbered-file scope DISCHARGED (T3 the last open task; the deferred remainders are `- [-]` watch rows). ELv2 transcription-only; `.raw/hydradb` removed at close. Plan 375 (InferenceForge) stays its holder's — lands as the next batch after its lease resumes; 380/381 staged behind.

## 2026-11-16 — Batch 364 LANDED: the hydradb object-store-graph-db distill first tranche (Plan 379 / Research 411)

**Batch 364** (zed-m3-i379-hydradb@m3, claim `a2b0e83c8`, m3 quiet, amo offline): rust_perf 342 → 347 (`entries_80`, +5) — `degree-gated-probe-with-doubling-retry` (io, the BENCHABLE GOAT lead: MEASURED ParetoDominant 3/0/0 two-run stable 1.05–1.09× at [1K,16K,256K], allocs 0→0; the probe admission's degree-64 gate + the doubling watermark retry, query.rs:8628-8646) + `bfs-depth-epoch-marker-dedup` (complexity, FAILED the pre-registered bar — TIE at every size, the per-level fill is ~1% of a saturated walk — DEMOTED to NotBenchable-by-measurement same-commit per the ungoat law; the memset-BYTES axis stays fixture-censused, the wall-clock claim WITHDRAWN) + `spawn-blocking-queue-wait-split-from-compute` + `latency-histogram-split-on-structural-populations` (the measurement-honesty pair; the latter carries the histogram family's folded faces) + `derived-index-write-touches-only-changed-keys` (io, NotBenchable-by-model). T0 re-verified every quote at the pin `9166374` (5 path/line corrections in Research 411 — the 'graph-slate/*' cites resolve to src/shard/write.rs + crates/graph-slate/*, content byte-exact); candidate 14 adjudicated as the `consume_budget` rider on `adaptive-yield-consecutive-ready`; #6 adjudicated distinct both directions and deferred; `count-before-fault-injection` an honest T0 DROP (fault_store.rs does not exist at the pin); the align-64 SECOND INSTANCE rode `align-64-false-sharing` count-neutral. Fixtures b364 16/16 standalone pre-entry (FOUR model defects caught pre-landing). Gates: clippy -D ×3 postures 0, lib 3915/0 + 3946/0 bench, retrieval floors HELD 29/0 no re-pin, pins_manifest --write (347/137/210) + prose agree incl. the kernel-side witness 342→347. GOAT record: `.benchmarks/154_batch364_goat_cells.md`. Deferred: the SECOND storage tranche (candidates 9/10/11/3/5 + #6) — the 4-6-rule size discipline. ELv2 transcription-only throughout. The batch NUMBER derives from landing order (Plan 379 staged as 'nominal 365'; Plan 375's InferenceForge slot honored, lands next).

## 2026-11-15 — Issue 234 CLOSED-NEGATIVE (T3 arm S live cell, Bench 153); removed under the noise-reduction rule

**234 — SteerDistill escalation steering loop** (Bench 153, zed-53534b91@m3, lease folded with the verdict): **NO-GO per the pre-registered decline law, both legs** — EM 0/32 on all three arms, 0 parses on unguided+steered (128 calls, all ServedParsing), steered cost-dominated (16,502.7 s gen vs 14.2 s oracle; 4 gens/case for the modelless arm's output), no arm-H ledger for the takeover join. The mechanism confound is pinned IN the record: the daemon's 1024-position cache truncated every long-prompt generation (64/128 calls) — the cell separates neither "truncated" from "cannot do the task", so a widened-cache daemon run is a NEW pre-registered cell, never a re-tune. steer_retry stays opt-in, no manifest knob. Setup trail (the three rig lessons — cmd.exe runner, runner-temp worktrees break sibling path deps → self-managed mirror worktree, rustc AV at 24-way parallel cold build → CARGO_BUILD_JOBS=8) lives in the issue's git history. Evidence: `.benchmarks/153_issue234_t3_arm_s_live_cell_negative.md` + `.benchmarks/234_arm_s_4090_ledger.jsonl`.

## 2026-11-18 — Issue 245 CLOSED NEGATIVE-sparse (PoC-0 kill, Bench 161); removed under the noise-reduction rule

**245 — Rule co-fire community audit PoC (Research 420)** (shikuwa-4090-i245-poc0, lease folded with the verdict): the PoC-0 census fired its own pre-registered kill — under the pinned ok-only + per-crate pair-union convention the population reads **78 crates ≥ 40 PASS but 57 weight-≥3 edges < 60 FAIL**; the PoC chain stopped at its census gate, PoC-1–4 never run. The census fully attributed the filing's two disagreeing parses (1579 = per-wave edge instances with multiplicity; 1318/124 = all-rows distinct pairs; the per-wave viability reading was the 122-repeated-row double-counting artifact) — the instrument reproduces both prior parses exactly. Sensitivity disclosed, not bar-shopped: all-rows reads 68 ≥ 60, but the ok-only pin predates the census (compile_error = truncated scans). Re-open = a wave-1 per-crate re-run (new data), never a re-parse. Record: Research 420 §7 + `.benchmarks/161_i245_poc0_cofire_census.md` + `scripts/i245_poc0_cofire_census.py` + `data/094_cofire_census/`.

## 2026-11-19 — Issue 248 CLOSED DONE-NEGATIVE (novelty-gated `ema_step` rate, katgpt-rs Plan 639 T3.4); removed under the noise-reduction rule

**248 — `evolve_novelty`** (p639-t34@amo, lease folded with the verdict; pre-registration `b2e88a09`, code + full tables `7daea191`): opt-in `ema_step_gated` / `LatentSkillEvolution::arm_novelty` over katgpt-core's `NoveltyChannel` (katgpt-rs `f907edece`) — observation = outcome-signed agreement `(±1)·cos(dir, fix_dir)`, explicit `rate = 1 − step(cfg, x, 1 − base_rate)`, k = 1. **G1 PASS** (unarmed bit-identical, armed reproducible + non-vacuous; learn rows untouched) · **G4 PASS** (0 allocs / 1 000 armed calls) · **G2 FAIL 0/32** (no cell inside the 0.7×/1.1× matched-point margins of one fixed point; the gate slides along the curve to the fast end — best cell 0.153 below the line, i.e. ≈ 13 % less noise at matched lag, between points) · **G3 FAIL** (bmo ×3, preflight PASS launch+end: Δ 28.854 / 28.923 / 28.888 ns, median 28.888 > 10.0; incumbent ~8.2 ns, ratio ≈ 4.5×). Durable-format decision kept: `LearnRowDoc` unchanged, the durable path is NOT armed (session-local channel state re-seeds per heal-run; persisting it needs a katgpt-rs `NoveltyChannel` accessor — moot after the FAIL). Feature stays OPT-IN as the re-runnable instrument (`tests/evolve_novelty_gates.rs`).

## 2026-11-19 — Issue 249 CLOSED (ci_feature_guard Layer 5c green at HEAD); removed under the noise-reduction rule

**249 — Layer 5c red** (filed at `73379e6d`, 28 failing tests in 14 binaries). **A1** (katgpt-rs-96@amo): Layer 5c runs every feature minus `net-mainnet`/`net-devnet`, derived from `cargo metadata`. **B1–B6** (katgpt-rs-ec@amo, `64cbf670`, lease `1795100000` folded here). B1: one reasoned allowlist row covering `/corpus/fixtures/`. B2: the corpus needle walk counts `entries*.rs` only (+16 was goat plumbing). B3: the doc-lint-clean `question_mark`/`needless_match` spans. B4: `KAPPA` 8.5→12 (D_worst −1.61). B5: the generator-derived ops-verb exemption. B6: `sec_boundary_gate` had been a **vacuous green** (14 non-standalone fixtures broke the whole probe); it now drops those by name, pins them by membership and measures 63/77. Also in B6: the tier replay fixture strengthened under `elo_k_eff`, HOME split from the account dir, the one-line secrets disclosure re-pin, the posture-honest `l4_savings`, the t32 set re-measured at v6, and the redact floor pin moved via riir-kat `0d37b61`. Verified: `cargo test --features <all minus net pins> --tests --no-fail-fast`, rc=0 over 132 binaries; clippy clean. Sibling residue fixed too: riir-kat's two `kat_refill` reds were NOT the net-pin conflict (they persist with both pins excluded) but tests left on pre-`52d7571` prose — re-pinned in riir-kat `a8bb741`.

## Lessons

A fresh worktree + empty target dir is the only clippy reading that means "0" — a stale-cache close-out claimed 0 and 34 findings were live.

## 2026-10-24 — AGENTS.md compaction: per-batch corpus histories moved verbatim

The batch-by-batch narratives below (rust_perf + kernel_opt Role bullets, their Feature-Flag
Commits: `fa63d97`, `88d0e57`, `81ae003`, `4d17995`.
## 2026-11-20 — Batch 375 LANDED (plan 391): the laya round-2 — rust_perf 373→378 + sec 79→80, all suggestion-only

The staged unread-sweep pool from Batch 374's T0 (Research 425 round 2, NandhaKishorM/laya @ `416dd9ed` — re-verified STILL the remote tip, no re-pin; T0 two fresh reader subagents re-derived every staged quote at the pin, the prior session's transcripts dead — the snapshot's re-derivation note honored; corrections: candidate-1's binning code is calibrate.py:548-551, candidate-2's mechanism spans round4 + decimal_quotient_to_f64 with its true birth at fix commit 28adc552, candidate-3's range extends to serve.py:1071). Batch commit `d8b57ef98` (pushed via the detached-worktree path after the sibling 28aa5a9a9 docs landing raced develop mid-batch): R1 `gate-cut-fitted-on-serving-representation` (entries_88, measurement-honesty, the staged A−) + R2 `reference-round-replicated-in-integer-arithmetic` (arithmetic, the reference-runtime-parity family seed; the staged benchability question resolved NOT-BENCHABLE-BY-MODEL — the deciding metric is bit-identity with CPython, the honest wall expectation TIE-to-slower; landed correctness-first with the GENERATED 151-row CPython oracle in the fixture (gen_oracle.py seed 375) + the reporting-round face folded in-notes, the pinned-width-consumer complement of the Issue-940 law) + R3 `deepcopy-snapshot-before-untrusted-mutation` (allocation; adjudicated vs clone-before-mutating-loop-borrow-appeasement — opposite polarity, same genus) + R4 `artifact-load-replaces-whole-state` (caching) + R5 `lower-bound-precheck-understates-never-fabricates` (measurement-honesty; COMPOSES with B374 R8 request-amplification-guard) + S1 `per-item-bound-not-batch-max` (sec InputValidation; the ONNX collate twin verified to carry NO target column — the honest negative second-instance read in-rule). All suggestion-only `bench_spec: None`, benchable 142 unchanged; the GOAT cell NOT owed (zero benchable landings, asserted); score-bench + freeze NOT owed (zero clippy_lints surface, asserted). Fixtures b375 F1–F5 (8 tests) + F7 (1 test) standalone-compiled AND executed pre-entry (the gate caught four fixture defects: the same-bin cohort, the aliasing read modeled as a pre-hook size, the merge-face flag on the wrong arm, the F5 true-length arithmetic). Gates: 4432/3936/4432/1080 across postures, clippy -D clean, fmt PASS, pins_manifest --write in-landing + AGREE, count web one-landing (health_views 1718→1724, the kernel-side witness 373→378, the annotated pins 321→326, the new batch375 presence test), numbering + dual-allocation clean. Drops/stagings: stride-pair-leniency DROPPED; A1 calibration-apply-covers-its-fit + A2 bool-impostor + per-char-regex-classification STAGED to the queue. Lease folded with plan 391: zed-m3-b375@m3, 1795176927, closed in-session. EN-ROUTE DISCLOSURE: this lane's `git reset --hard` at the post-push sync discarded the zed-m3-i190close lane's UNCOMMITTED HISTORY.md reorder from the working tree (their half-finished repositioning of the 188/190/374 rows — captured as +4/-7 in this session's diff reads; the entries' full text is intact in the committed file, only the uncommitted repositioning is gone — that lane can re-apply its reorder against the current file, which now also carries this 375 row at the end).

## 2026-11-30 - housekeeping: rust_perf corpus tests split into range chunks

`src/domains/rust_perf/corpus/tests.rs` (14.4k lines, 231 test fns) split into a tool-owned thin root + `corpus/tests/tests_NN.rs` range chunks (40 fns each, max 2707 lines post-rustfmt; the 3200 abs-max is the script hard cap --size 100 would have produced ~6k-line chunks) via `scripts/split_corpus_tests.py --write`. The script reuses the quote-aware scanner from split_rust_perf_corpus.py (the col-0 raw-string bench fixtures inside test bodies are the trap it exists for), is re-runnable/append-safe (new tests append to the LAST chunk; root strays rescued on re-run; earlier chunks byte-stable under appends), and asserts on every run: item tiling, count+name parity, verbatim bodies, post-rustfmt line caps, and that every include_str! path resolves from its chunk dir. Three seams needed compensation, each owned by the script not a hand edit: (1) non-glob root imports re-exported `pub(super) use` (E0364: the division bench_spec is pub(super); plain `pub use` fails the bench posture), (2) chunk files glob `use super::*;` + `use crate::domains::rust_perf::corpus::*;`, (3) include_str! paths re-anchored +1 `../`, existence-anchored not shape-based (a shape rule cannot tell a generator-added ../ from a legitimate one). --self-test covers classification, the raw-string trap, pool transform, embed round trip, determinism. One doc-path fix rode along (proposers/mod.rs: the not_benchable_fixable_pin reference names its chunk). Gates: name parity 231/231 vs HEAD (script-asserted + independent git-show parse), filtered corpus lane 210/0 default + 213/0/17i bench, clippy -D clean both postures, pins_manifest AGREE, fmt. Not owed: score-bench/freeze (zero corpus delta, tests moved only), release-set rebuild (cfg(test)-only change). kernel_opt/corpus/tests.rs (27.6k lines, the same shape) is the candidate for the same lane later.

## 2026-12-01 — Issue 264 CLOSED (the parallel guard port): v1 groups KEPT by the balance read; 5c cost → issue 267

The port landed 2026-11-29 (`scripts/guard_parallel.sh` + guard `--layers` + the AGENTS.md routing row). The balance row took four amo attempts: 1 = `rig run --worktree` broke sibling path deps; 2 = poisoned + the dirname false-red (issue 265 → riir-deployer `560ae4f`); 3 = reds 5t (`3ba520d0`), 6 (plan 429's fake prod token names → `ff17ca65`), 5a (clippy, `b30a45d4`), 5c (the unregistered entries_gpu_175 scaffold → `4faa2387`); 4 (`294ed56e`) = two new develop reds fixed `557dec7e` (layer 9 unused_mut on heal.rs's oq_* counters; 5c micro_literal on b424_sec_fixtures.rs) and the first usable ⏱ table: lane1 5c+5d ≥ 2985 s vs lane2 346 · lane3 329 · lane4 104 · lane5 64 s. Verdict: 5c alone is the critical path — no layer move shortens the wall, so `DEFAULT_GROUPS` stays; the lever is 5c's own cost (issue 267, with the per-test timings and the debug-overhead sample).

## 2026-12-01 — Issue 267 CLOSED: layer 5c's cost cut, guard_parallel wall ≥ 2985 s → 389 s, lanes balanced

5c (one `cargo test --features <all minus net pins> --tests`) was the whole wall. Three cuts, each measured: (1) `8ece648b` — the headroom T1 tests read ONE concurrently-computed probe set per test binary (14 full probes for 5 distinct inputs → 5, `decompose_from` extracted; module 1264 s worst test → 244 s) and `differential_anchor_ab`'s λ sweep is `#[ignore]`d as a measurement (1393 s → 49 s); (2) `90feb94e` — the unmasked develop red: `sec_boundary_gate`'s EXPECTED_DROPPED lacked ten rules the 2026-11-23..28 corpus batches landed; (3) this commit — 5c runs at opt-level 1 via cargo's env profile override, THIS layer only (`LAYER_5C_OPT_LEVEL`, default 1; debug-assertions + overflow-checks untouched): lib 291 s → 24 s, t049_t023_stop_verdict 314 s → 23 s, modelability_sweep 134 s → 10 s, cold compile 125 s vs ~80 s — the cost had been debug-build overhead in the retrieval probes (`sample`: ub_checks, unfused iterator chains, retriever cosine), not the work. Verify run amo `630977e9`: ALL LAYERS GREEN, wall 389 s (5c 389 · lane2 330 · lane3 317 · lane4 89 · lane5 100 s). Serial-guard note: 5c's opt-1 artifacts coexist with the dev ones in a shared target dir (one extra ~125 s compile there).

## 2026-12-02 — Issue 261 CLOSED: the deref→unsize divergence adjudication + both consumer repairs verified landed; the standing watch lives in-source

All actionable halves landed by 2026-11-28; this fold removes the record file (git history keeps the full text). The load-bearing residue stays in-source: `explicit_auto_deref.rs`'s divergence table carries the trait-object-callee SILENT class (i261, lines 46-57), the posture-hole disclosure, and both measured-shape fixtures (`smart_pointer_field_projection_at_trait_object_param_refuses_i261` + `trait_object_param_value_break_loop_let_refuses_i261`); P20's module-decl audit is the next-posture disclosure layer (its own tests pin the one-hop-`#[cfg]` reach). Landed halves: consumer repairs riir-chain `45cce96a`; the refusing guards `6401ef1a` (i258 owned-binding) + `926d1608` (255's value-break) — both POSTDATE the 11-24 batch, which is why the casualties shipped; the riir-train damage repaired `b87b4f17` (4 aad54860 sites + the pre-existing rot rows attributed honestly). Standing watch (unchanged): a cfg-gated edit verified at a compile-to-nothing posture needs the consumer repo's own `--all-features` layer — no refine-side change owed; the silent class re-opens only on a SECOND measured instance whose operand is an owned let. Routing note: routed to this lane 2026-12-02 by zed-def312e7@amo (filing-is-not-routing mail), folded same session after re-verification. Session: zed-batch430@amo, epoch 1796142200.

## 2026-12-10 — Issue 273 CLOSED: the generations freeze-table re-freeze (the solo-lane atom + two months of unre-freezed growth) — both loudness gates green

The 2026-12-05 solo lane added `needless_option_as_deref` to the clippy corpus without the generations re-freeze half — two unlabeled specs kept `freeze_status_holes_are_loud{,_v3}` red at develop (all-features lib) for five days. Issue 273 claimed + fixed same session (this lane, found while gating plan 453 Phase 3). The regeneration also caught the BIGGER finding: two months of corpus growth since the P51a/346-era tables re-frozen in one pass — the bad-atom set moved 2→10 (the batch-155 broad-rule mechanism at scale: vocabulary growth makes pre-existing fixtures fire two vocabulary lints — approx_constant + unreadable_literal, deref_addrof/legacy_numeric_constants via let_and_return, the standing needless_match/uninlined_format_args double-fires, new_without_default/redundant_pattern_matching/unnecessary_sort_by/excessive_precision), 13 pinned labels re-classified to exclusions. Tables pasted verbatim from the freeze e2es under the pinned toolchain's oracle: **126 v2 labels / 46 v2 exclusions, 127 v3 labels / 47 v3 exclusions**; the new atom fires exactly its own lint (labeled, not excluded). Verified: both freeze e2es re-run GREEN (zero drift vs the pasted tables), both loudness gates GREEN, 135 score_bench lib green, 4125 default lib green, clippy clean (fix commit `d67ee8e29`). **Gate blind spot disclosed (not fixed):** the freeze e2e's drift check runs AFTER the union-identity continue — a pinned label whose spec now union-fails silently re-classifies as a fresh exclusion instead of panicking as drift; the record row in `generations.rs` names the remedy shape (hoist the drift check above the continue) for a future lane. The all-features lib suite's one remaining failure (`batch470_simd_div255_goat_cells`) is PRE-EXISTING at HEAD (verified stash-clean) — the batch-470 lane's load-sensitive timing cell, untouched. Issue file removed (resolved-issue law); this row + the `generations.rs` record are the receipt. Session: zed-453-compose@m3, epoch 1797051840.

## 2026-12-11 — Issue 274 CLOSED: the subagent rebuild arm ran end to end, adjudicated INCONCLUSIVE — report-only stands, the 242 descriptions freeze holds

T1 (the prompt manifest, `ae28d6b26`) was landed 2026-12-10 by zed-39e31568@m3. T2 executed 2026-12-11 by zed-847d9f5a@m3 (claim epoch 1796946759) with its overflow-succession continuation: 60/60 fresh zero-tool-instructed `spawn_agent` cells over the committed manifest pairing, RAW replies persisted verbatim to `/tmp/i274-redraft/{description,control}/<idx:02>.reply`, per-cell session ids + wall times + blake3 reply digests in the run ledger (60/60 after the succession rows were restored with truncated ids — disclosed). T3 executed on m3 (`rule_rebuild_audit,latent_retrieval` release build 2m28s; the files-writer read): scoreable 30/30, desc 0/30 MATCH, ctrl 10/30 MATCH, Δ −33.3, UNDECIDED-shape 20/12, UNDECIDED-signature 5/3, fence-refusals 1/0. T4 adjudication per the pre-registered bars: **INCONCLUSIVE** (UNDECIDED >20% both arms — desc 86.7% / ctrl 50.0% — the gate that types the run per the issue's own precedence text), with the pooled KILL line (Δ −33.3 < 10; discordant 0/10, sign-test p=0.0010 the wrong way) recorded beneath it and the diagnosis: the alpha/strict seam measures structural convergence to the authored fixture's shape — a description-only writer cannot produce that by design (d01 wrote three helpers vs one `fn f`; d11 an enum `Health` vs a counters struct; d13 a hash-lattice vs the clamp-multiply loop), and the behavioral witness was vacuous for 29/30 rules. No corpus mutation; the 242 descriptions freeze law holds; the amo pre-queue (job bb49f278) was refused at worktree setup and superseded by the m3 run. Records: `.benchmarks/183` (the succession's T2 record) + `.benchmarks/184` (run provenance, `_reply_digests.json`, `_t3_report.txt`, §T4 adjudication). Commits: `16a89e61` (claim) · `5112d55c` (T2 checkpoint) · `f6b557b2` (bench 184) · `f08995ff` (succession attribution) · `45ee6e25` (T3+T4 close). Re-open bar: a NEW pre-registration naming the metric change (compile+behavioral-only or shape-free scoring), never a retune.

## 2026-12-10 — Plan 453 Phase 3 LANDED: assembled fixture evidence + compose-mass + mining feed — G4 FAILED (30/40, falsifier fired, prediction legs demoted to observational); release-posture compile break found + closed

Phase 3 of the compose screen (plan 453; guide 488). Landed `compose_screen::evidence` + the `compose-evidence` verb (opt-in under the same feature; same demote switch): T3.1 the composition arm per fixture pair (the cheap legs measured first — standing `syn` parse gate, face marker window, joint-posture FM leg, region ride — then ONE compile of the owner's assembled fixed material, ~70 ms median, 2.7 s over 40 arms, from-scratch delta ≈ 2.5×; the face is a prose record riding the owner's material, named per pair), T3.2 the per-pair evidence record (`.refine/compose_evidence.json`, schema compose_evidence_v1; coverage typed Covered/Uncovered{why} — 4 uncovered named: 1 parse-fail kernel snippet with a module-level `let`, 3 inner-attribute heads), T3.3 the compose-mass line (`compose-mass: evidence-backed 44 pairs (40 assembly-covered, 4 gate-only) over 40 rules — ratio 1.10`; the score-bench tail re-prints it from the record and carries it + the G4 verdict on the HistoryRecord as the additive `ComposeMassRow` — the SVG/saturation readers and the Warm-tier mirror ignore/drop it), T3.4 the mining feed (rule-rule UNDECIDABLE candidates with ≥ 2 shared territory tokens via the inverted-token prefilter over the 1937-signature registry, Issue-940 tie order, capped 12 — 12 content-addressed rows queued under `.refine/misses/compose-screen/`, the `--misses` section live, idempotent per content digest; report-only, no actuation). **G4 (the pre-registered zero-disagreement bar) FAILED: 30/40 — 10 named disagreements** (every one the same mechanism: the parse-gate proxy over-promises for fragment-class snippet material — external-crate refs `rayon`/`rustc_hash`/`memchr`, unresolved symbols, missing type-parameter/lifetime contexts; full table in bench 180) → per the ungoat discipline the prediction legs DEMOTE to observational in the same landing (they report, never predict; the arm verdicts stay the measured truth — the evidence remains an adjudication AID; the compile-gate `fix_verify` lane stays ground truth at apply time); re-open needs a NEW pre-registered bar over compile-eligible material selection, never a re-pin. **Release-posture compile break found + CLOSED in the same landing:** Phase 2's ungated `--compose-report` dispatch broke the bin build at any `latent_retrieval`-on-`compose_screen`-off posture (the bin's required-features admit it; the default gates never saw it — the bin target is silently skipped there, the P43 class; measured 2 E0433 at the release feature set at HEAD); both dispatches now cfg-gated, the release set compiles clean, the bin-without-feature posture refuses exit 2 by name. Tests: 37 lib + 18 gates green at the gate posture; 4125 default lib green; clippy clean for every touched file at gate/default/all-features. Pre-existing residues disclosed not fixed (they pre-date this lane): the batch-480 clippy warning (`kernel_opt/corpus/tests.rs` 133/100, fires at default) + the generations freeze-table failures (`freeze_status_holes_are_loud{,_v3}`, all-features lib only — the solo lane's corpus addition without the freeze-table update). Grade line of record: katgpt-rs 705 carries the sibling grade-line commit citing this landing (the Issue-798 law). Session: zed-453-compose@m3, epoch 1797051840.

## 2026-12-10 — Plan 453 Phase 2 LANDED: the compose screen (typed signatures + joint feasibility + the fixture gates) — G1 PASS, G2 PASS 3.61 ≤ 7.34, G3 projection NOT MET (lane stays report-only)

Phase 2 of the compose screen (the FormalGen distill; method katgpt-rs 705, guide 488, plan 453). Landed `compose_screen` (opt-in, report-only): `signature.rs` (typed interface per rule from EXISTING metadata; fixed 38-row alias + stop tables; the additive `SpanShapeSet::bits()` accessor), `screen.rs` (five-way verdict; shape machine-derived, posture/region from the six declared rows with basis, Undecidable-omitted for unrecorded pairs — 1226 of the fixture space named in the report), `feasibility.rs` (exact integer Fourier-Motzkin; implicit 0/1 box rows make the projection indicator-domain-exact — `x ≥ 2` refuses; typed four-way verdict; MAX_VARS 64/MAX_ROWS 256 budget refusals; witness recovery; projection-only class for the ranking path), `constraints.rs` (the declared pair table — in-source, never fixture-read), `report.rs` + `--compose-report` (flag + bare verb; exit-2 feature refusal; demote `RIIR_REFINE_COMPOSE_SCREEN=0`; gates DEFER loud at minimal postures; window misses NAMED). Gates at the fixture space (bench 179, m3, release, AC/powermode 2/load 3.95): **G1 PASS** (44/44 positives + 9/9 negatives, 3/3/3 per class), **G2 PASS — mean recovery rank 3.61 ≤ 7.34** (p50 2 support 23/44, max 29; baseline same-read 14.45 vs the pinned 22.0 derivation — the absolute bar governed), **G3 projection NOT MET** (registry-only 55.6 ms median vs the ≤1.0 bar — the registry build dominates; the FM leg is µs-class) → the lane stays report-only (no actuation attempted, nothing shipped changes); Phase-3 run-path wiring BLOCKED until a cost pass (lazy signatures / matcher amortization / census-off-run-path). **Fixture v1.1 correction (same landing):** the T1.1 v1 extractor's file-order owner heuristic mis-attributed the `let notes = "…";` local-variable pattern (4 rows named the preceding literal); the surface-based v2 extractor re-derived all 44 rows — 4 owners corrected (441→reactive-memory-gate-needs-hard-backstop, 478→body-limit-before-decompression, 452→group-flush-barrier-latch, 452→checkpoint-coalesce-rewrite-units), count/subjects/compose_true unchanged, the G2 bar NOT re-pinned (T1.3 stands; the eval set became surface-true; dev-run 5.00-with-4-misses under v1 → 3.61-clean under v1.1, both under bar). Tests: 23 lib + 11 gates green at the gate posture (`compose_screen,rust_perf,kernel_opt,span_shape_dispatch`); clippy `-D` clean for the new code (one PRE-EXISTING red at develop HEAD stands in `kernel_opt/corpus/tests.rs` `batch480_rules_landed_and_parse` 133/100 lines — the batch-480 lane's residue, fires at the DEFAULT posture too, not this landing's). Grade line of record: katgpt-rs `.research/705` carries the sibling grade-line commit citing this landing (the Issue-798 law). Session: zed-453-compose@m3, epoch 1797051840.

## 2026-12-10 — Issue 272 CLOSED: Windows `open_browser` via rundll32 — OAuth URLs no longer truncate at the first `&`

The defect: `open_browser`'s Windows arm ran `cmd /C start "" <url>` — cmd splits `&`, so every OAuth authorize URL truncated at its first ampersand (both callers: the Google login `heal.rs:2073` and `render_normal_filing_outcome`'s draft URL; the device/passkey flows only print). Fix `f3b70fa0e4c7`: the Windows arm goes through `rundll32 url.dll,FileProtocolHandler` (no shell metacharacter interpretation at all); argv construction extracted into one pure per-platform `open_browser_argv`, pinned by `open_browser_argv_pins` (URL always ONE argv element; Windows arm asserts rundll32 + `url.dll,FileProtocolHandler` + no `/C`/`start`; each arm executes on its own platform — count 1 everywhere, never a green zero; the module is `kat_transport`-gated so the default posture compiles the test to nothing). Verify at `37a80843e3f2`: clippy `--all-targets --features kat_transport -D warnings` + pin test GREEN on amo (cell ece3be9e) and the Windows-arm pin GREEN on the 4090 (cell 6f197348, real Windows build through the full junction mirror). EN-ROUTE heal: the batch-480 develop-tip red the 453 rows disclosed (`kernel_opt/corpus/tests.rs` `batch480_rules_landed_and_parse` 133/100) got the `#[allow(clippy::too_many_lines)]` its 7+ sibling batch tests carry — `--all-targets` clippy is clean at develop's tip again. Lesson of record: plain `cargo clippy` never compiles `#[cfg(test)]` corpus fixtures — a batch landing's local clippy gate must run `--all-targets` (or `--tests`); this red shipped through a lib-only local run and was caught only by the workspace all-targets sweep (the same blind spot is why the batch-landing discipline pins the gate form, never "clippy passed locally"). The address-bar eyeball (`login --provider google` shows full `client_id`/`redirect_uri`/`code_challenge`) stays owner-adjacent — the machine half (the argv shape) is pinned on-platform. 4090 lane note: a FOREIGN katgpt-rs virtual-workspace skeleton sat at `C:\Users\katop\AppData\Local\Temp\Cargo.toml` (Temp root; hijacked cargo's resolution from any Temp cwd with 345 missing-target parse errors) — MOVED ASIDE to `Cargo.toml.stale-i272` (+ `Cargo.lock.stale-i272`), not deleted; the leaving lane can reclaim or delete. Global-binary rebuild not owed (the macOS arm is behavior-identical; the next release build carries the Windows fix). Lease folded: zed-3087aff6@m3, 1796846603, was expires 2026-12-11T20:03Z. Session: zed-3087aff6@m3.

## 2026-12-11 — Issue 275 CLOSED: the isolated AMX-generation GEMM cell — bar PASSED 4/4 both postures, entries_148's both-generations bar fully discharged

The last open leg of Plan 465 T1 (the pixel-port measured-GOAT distill): the SME leg had passed on bmo (`01a262f5` + the worst-guard re-run `bb57c68d`), leaving the AMX (M1–M3) leg owner-box-gated on m3. Verdict session `5ace8e48` (round 1 REVISE → round 2 AGREE, conditions discharged by the launcher landings `442b96795`/`46d5775cd`) authorized the cell as a ONE-off measurement ONLY through a real detector: `scripts/i275_amx_cell_launcher.sh` (condition 1 the launch gate: macOS arm64, AC, load ceiling 6.0, owner-heavy-process, live lease presence; condition 2 the `perl alarm` 2400 s/posture deadline; condition 3 the 30 s owner-return watcher — AC/load-spike/owner-process trips kill the cell POISONED exit 3, never a verdict; condition 4 bounded std-only harness; conditions 5/6 the lane's — claim before run, record + teardown after). Claim `ee54cc376` (zed-c55ef8d7@m3, 1797027840, exp 2026-12-14T22:40Z) filed+pushed first; executed 2026-12-12 06:00Z after the batch-492 sibling's landing (`81f8bd4df`) cleared the box. **RESULT — BAR PASSED, 4/4 pixel shapes on BOTH knob postures:** VECLIB=1 nt 2.757×/2.125×/2.177× + nn 9.222×; default threads 2.267×/2.283×/2.154× + nn 8.773×; probes 256³ 4.94–4.95×, 1024³ 8.66× pinned vs 12.23× default (the knob load-bearing at scale: cblas 2.236 → 1.577 ms), GEMV n=1 8.2–9.3× cblas (the anti-regime throughput premise dead here too), SHARD2 0.066/0.073 ms; G1 1.0e-7..2.02e-7 both arms, worst-element guard 0.072–0.103 both postures. PROVENANCE `cpu=Apple M3 Max loadavg={2.70 4.50 4.81}`/`{2.64 4.46 4.80}`, AC Power 100%, launcher gate `ac=ok load=2.70 ceiling=6.0`, default knobs only per the recording rule. Cross-generation corroboration of the rule's thesis: the same Accelerate entry point serves AMX (M3 Max) and SME (M5 Ultra) at the same ratio class. Records landed in `.plans/465` T1 (both-generations discharge, T1-fold NOT fired) + `entries_148` context_notes (the NOT-MET-PENDING-on-AMX bar flipped to both-generations-discharged). EN-ROUTE launcher hardening (this commit): the owner-proc detector's bare path-substring match refused every launch on the PERMANENT fleet daemons (`fleet-web`/`agent-mail` live under `~/.cargo/bin/`, 0.0% CPU) — the "heavy" qualifier the header already names is now enforced (a match counts only at ≥ 0.5% CPU); the self-test's forced owner arm stays demonstrable, the idle-daemon false-positive class is named in-source. Self-test 6/6 green on the amended launcher (5 in-place + the binary-missing arm proven exit 2 unpiped after the release build existed — the piped-`$?`-reads-tail lesson re-proven en route). Out-dir `~/riir-bench/i275_amx` torn down per condition 6 (logs quoted above survive in this record). The 2.07× Bench-1313 m3 datapoint stays the end-to-end corroboration beside the now-isolated AMX numbers. Lease folded with the removal (git history carries the file). Session: zed-c55ef8d7@m3, epoch 1797030091.

## 2026-12-12 — Issue 279 CLOSED: the B499 Metal-cell tracked unblock measured — R2 MIXED, R3 tie + small-k wins, R1 hardware-absent; grades unchanged (NotBenchable-by-platform stands)

The verdict (session `8865c67d`, round 1, AGREE) required the two NotBenchable-by-platform grades in `entries_gpu_192` (`wide-load-weight-only-projection`, `topk-merge-bitonic-replaces-quadratic-ranking`) to carry a tracked unblock — the die (amo/bmo M5-class Metal) could in principle run the deciding metric even though the corpus validator prices only CPU ns/iter. The pre-registered ladder bound at the results; either outcome was a valid close. Close commit `76a433ab` (zed-873ae37f@amo, lease epoch 1797066125; artifacts `/tmp/i279-metal/` torn down at close, every quoted number reproduced in the closed record git carries).

- **R2 `wide-load-weight-only-projection`** — tensorfold's own `tf-qwen4-projection-bench` on amo M5 Ultra (zig 0.17.0 pin, main @ `04a581c9`, rule pins ancestor-verified): **MIXED** — wide-load wins 1.2–2.6× at small-n decode shapes, loses 20–84% at large-n (worst 4.06× slower at n=248320 rows=4); `outputs_equal=true` everywhere; the upstream default flip (`ab441877`) measured shape-blind (second regime axis = n). PROVENANCE load=2.04 PASSED quiet window + three stability sweeps at load 5.5.
- **R3 `topk-merge-bitonic-replaces-quadratic-ranking`** — landed harness `examples/i279_topk_merge_metal.rs` (feature `metal_cell_i279`: opt-in `wgpu 30` dep, zero new lock packages, P43 required-features row; BOUNDARY.md precedent — third-party crates are not boundary-gated; dev-facing instrument only): both merge arms in WGSL, wgpu pass-timestamp deltas (period 1.000 ns/tick on Apple Silicon), interleaved A/B with alternating pass order, per-instance CPU twins bit-identical at every config incl. tie-heavy. **TIE at the rule's fixture posture** (TG=128 k=64 batch 8: ratio 1.00–1.01); bitonic wins small-k (1.2× @ k=32, 1.3–1.5× @ k=16); TG sizing a wash. The upstream 3× number attributed to uzu's hybrid exchange + pipeline context this isolated cell does not replicate. Corpus-construction lesson pinned by the harness: the law's key-distinctness holds WITHIN one merge instance, not across a flattened batch (the first draft's flattened twins broke winners-ahead + sorted-rank identity — the exactness gate caught it).
- **R1 `cooperative-topk-cluster-occupancy-admission`** — hardware-absent, no cell possible in this fleet: the deciding metric needs SM90+ thread-block clusters; the fleet CUDA die is Ada sm_89 (4090) and Metal has no cluster launch. Re-opens only if a Hopper-class rig joins the fleet.

Grades unchanged (NotBenchable-by-platform stands); both rule notes gain their cells via the issue file (git history carries the closed record at `76a433ab`). Issue file removed per the noise-reduction rule — this row is the record. Teardown session: zed-777a1a3f@amo, epoch 1797083506.

## 2026-12-13 — i282 CLOSED: the 13 G1-failing fixture arm strings repaired (F-route); the G1 gate back to full green (342/0)

The kernel_opt G1 gate had been red since the B481-era store emits on 13 rules (entries_gpu_183/184/185/186/188/189). Corrected class (the issue's toolchain-drift hypothesis REFUTED): the entries-file arm strings were born uncompilable — the landing gates verified the bN_fixtures.rs FILES (helpers in scope), never the arm strings themselves, and the pin has been rustc 1.99.0 since 2026-10-29 (ff91fb5fa), BEFORE all 13 landed; issue-193-era full G1 ran 248 green / 0 FAIL on the same 1.99.0. The `f16::to_f32` stubs are the half-crate API resolving to std's unstable f16 primitive (E0658/#116909) — how the missing-shim error presents, not the cause.

Landing: fix `72c269aa2` (all 13 arm strings made self-contained + law-preserving: inline modeled-RNE helper, const-generic gauged_step, let-else refusals, source-faithful slab sizes, inline b490 helpers, divergent planted control, self-contained stage kernels, Pair/Placement derives, hex-float → const, clamp-semantics expectation, near-tie tuple/mask fixes; no assertion weakened without justification; counts/census/floors unmoved). Verdict: amo job 131fa00060a1 — lib 4183/0, G1 full **342 green / 0 FAIL / 872 parse-only, PASS**, store refreshed + pushed `2b6521469` (all 13 rows green with fresh digests, I282-STORE-PUSHED). Freeze/score-bench not owed (clippy corpus untouched). Issue file removed per the noise-reduction rule — this row is the record. Session: zed-dd04bc6a@m3, epoch 1797142403.

## 2026-12-14 — Issue 256 CLOSED + file removed (hygiene fold): fix-trajectory early-read CLOSED-NEGATIVE — T0c + T1 executed (benches 165/168/169), T1 `Undecidable{WeakSupport}` on every arm; T2/T3 stay trigger-gated with the re-open bar recorded (zed-16b75719@amo doc-sync lane)

The verdict stands as landed: T0c's deliberate-capture legs (bench 168 composed mints: 172 rings/574 attempts, ends-bad 3.0% < the ≥10% bar; bench 169 the production CLI on real code: 19 rings, 0 ends-bad) found the negative class UNREACHABLE by deliberate capture — the ladder-exhaustion endings the census's positive class needs arise only in ORGANIC rings. T1 served `Undecidable{WeakSupport}` 169×/173× across both corpora. T2 (pre-registration) and T3 (wiring) stay GATED; re-open = ORGANIC ring accumulation (the census instrument `examples/fix_trajectory_census` + `src/fix_trajectory_census.rs` behind `fix_trajectory_census` re-runs itself on any new corpus — zero-cost, auto-dumping) or playbook-growth landings that exhaust ladders on real shapes (the miss queue's own authoring loop is the intake). Records: `.benchmarks/165`, `.benchmarks/168_i256_t0c_deliberate_capture.md`, `.benchmarks/169_i256_cli_realcode_capture.md`; substrate katgpt-rs `.research/692` + `.issues/1244`. Whole file life: `git log --follow -- .issues/256_fix_trajectory_early_read.md`. Session: zed-16b75719@amo, epoch 1797231591.

## 2026-12-17 — Issue 290 CLOSED + file removed: the freeze-table re-freeze — v2/v3 (two solo-lane atoms + stride reshuffles) and v4 (the i270 corpus strata's stride-40 re-pick) — the all-features lib red cleared (5705/0)

The Batch-552 wide lane's red was the T7.5-class debt in triplicate, all regen'd in one pass (`7cd94535`): (1) the clippy-side tables were stale TWICE over — solo lane II's `needless_raw_string_hashes` corpus entry (2026-12-12) and solo lane III's `bool_assert_comparison` entry (2026-12-17) both postdated the i273 (12-10) regen, each atom's sorted insert reshuffled every stride window (n changed → the mod-n picks moved everywhere); v2 re-froze 104 labels / 32 exclusions over 136 specs, v3 104 / 36 over 140. The v2 lane LABELED `gen2-k1-bool_assert_comparison` while v3's pass-1 cascade EXCLUDED it — the first clean-direction instrument divergence: the oracle probe proved the top-level wrap fires `missing_panics_doc`+`must_use_candidate` (the fixture's pub fn is a reachable API surface) while the ladder's private `mod gen_0` structurally silences both, so v2's pass-2 union-identity holds on the k1 AND every window containing it; each lane is internally consistent with its own instrument, disclosed in the generations.rs record (not fought). (2) v4's tables were stale against the i270 rustc_errors corpus strata (45 cases, 2026-12-11): `generate_corpus()` length changed → the stride-40 atom slice re-picked → 69 of 76 landed label ids dissolved; the v4 e2e's own gate (landed id must be a current spec) refused until the tables were pruned to the 7 survivors first — the strict-panic shape forced the honest two-phase regen. v4 re-froze 76/76 verified, zero exclusions, zero drift, family + territory gates PASS. e2es converged 0-newly-excluded / 0-drift; M4 PASS branch (A); stratification PASS; `cargo test --release --lib --all-features` 5705 passed / 0 failed (was 3 failed). En-route: 3 pre-existing `doc_markdown` backticks in headroom_probe.rs (solo lane III's file) fixed via the rulewright dogfood (compile-gated); a hand-transcribed 104-row table dropped its tail once (78/104) — the splice moved to mechanically parsed e2e records with count validation (temp scripts deleted, never landed). The i270 and solo-lane corpus landings all skipped their T7.5 freeze halves — the AGENTS.md law's resonance class; this pass discharges the accumulated residue. Whole file life: `git log --follow -- .issues/290_bool_assert_freeze_labels_followup.md`. **Lease closed:** zed-d8935968@amo, epoch 1797530415, expiry 2026-12-19T18:00:15+00:00 (claimed `2a6b84c8`, landed `7cd94535`). Session: zed-d8935968@amo.
## 2026-12-21 — Issue 296 CLOSED + file removed: the exact-tie parsimony layer landed

LANDED 2026-12-19 `79c4330e6` (`feat: exact-tie parsimony layer in select_best_candidate`): `with_parsimony_tiebreak()` install-time like the GP σ² layer (payoff → σ² → parsimony → first-index; default pipeline bit-identical), per-run `parsimony_tiebreaks` strata count riding the collapse report under PROMOTE-ONLY `RIIR_REFINE_PARSIMONY_TIEBREAK`, falsifier first cell 36 tiebreaks over the real 611-row store × 48 spans double-run deterministic (NEGATIVE branch refuted for the window; NO-GP caveat disclosed). Verdict round 1 session `9c45da3d-1c1c-4fc7-9517-8306543f3007` scoped EXACT-ties-only (the ε-near-tie form REFUSED per the Issue-048-T3 design law). Lease closed at landing (zed-321475ed@m3, epoch 1797692604). File removed 2026-12-21 (m3 housekeeping continuation `zed-cdd9f7cc@m3`) per the noise rule — git history + this row are the record; the promotion call stays verdict-gated after a GP-armed post-σ² window exists (the standing opt-in posture).

## 2026-12-21 — Issue 301 CLOSED + file removed: vec-with-capacity under-reserve on nested pushes

Fixed `5694aa61`: `PushScan` tracks repetition depth, so a push inside an inner loop or closure declines, and a declined repetition that still pushes stops the nested-block descent. Specimen: katgpt-rs `graft.rs`, 12 pushes reserved as `with_capacity(2)`, from a 66-file katgpt-rs dirt dated 2026-12-21 08:36 +07. The dirt was healed to HEAD, and the backup is at katgpt-rs `refs/backup/dirty-20261221` (amo-local). Classes B (upper-bound reserve for conditional pushes) and C (`usize` suffix kept) are by design and pinned by tests. D is the deliberate array temp-binding rewrite, now behind the same guard. E (`shrink_to_fit` inserted) is already refused by `--repo-posture` (NotBenchable, P39 in `tests/repo_posture_cli.rs`), so the writer ran without the posture. Provenance can't be recovered: no `.refine` store in any repo was written between 08:20 and 09:00. The doc half reverted HEAD's Research 721 and Issue-1280 records, so the dirt was a whole-tree overlay from an older copy, not a fix-lane run inside katgpt-rs. The release `cargo-refine` binary picks up the fix at its next rebuild.


## 2026-12-26 — the points posture's `sync` + the post-join backlog offer (the first-contributor gap)

LANDED (m3, this commit): `cargo refine sync` now exists in the points posture — the push half only, over the SAME worker `POST /sync` route and payload-v4 wire as the kat lane (`kat_sync_payload` + `kat_pending_estimator` gates widened `kat_service` → `any(kat_service, points)`; the policy/payload/export helpers in heal.rs widened the same). Gated on `first_run_consent.send_allowed()` + the legacy `kat_mining_consent` opt-out (the sync law); no charge book / burn drain / lease pull (the shipped posture charges nothing; `update` owns the pull). `join` closes the first-contributor gap: fix runs that ended BEFORE the join had their feed counts consent-gated away, so join counts the repo's gate-passed trajectory rows and offers ONCE — `sync them now? [Y/n]` (default Y on empty; `--yes`/`RIIR_REFINE_YES=1` = Auto; non-TTY prints the hint, never sends). Points arms are `not(kat_service)`-gated — kat builds keep the full `run_kat_sync` unshadowed. Tests: `join_backlog_tests` (3, the decision grammar) + `sync_export_tests` widened to the points posture (the default-policy shape pins now run at the release set). Gates: clippy -D ×3 postures clean (default / release set / all-features), 44/44 bin tests at the release posture, fmt gate PASS. Pre-existing posture-gap repair riding the same commit: `index_cache.rs` test's `_idx_dir` underscore rename (Batch 454-era blind mechanical fix) broke every `--all-targets` compile at the release feature set (index_cache without kernel_route_narrow) — the binding now rides the not-narrow cfg, both postures green.

## 2026-12-26 — the sync policy's two legal homes (the root-clutter call)

The owner flagged 38 root-level `.refine-sync-policy` files as clutter. `discover()` now reads BOTH spellings at every walk-up level — `<dir>/.refine-sync-policy` (the incumbent, root wins when both exist) and `<dir>/.refine/.refine-sync-policy` (the tidy home inside the tool's own dotdir). The workspace's 38 policies migrated same day; this repo's own lives in `.refine/` now. `print_no_policy_remedy` names both homes; `g4_shipped_policy_file_loads_at_the_current_gate_version` admits either spelling (the REDACT_VERSION migration pin can't be silently retired by a placement change). New test file `tests/kat_redact_discover_homes.rs` (4, ungated — katplane is always compiled): root discovers, dotdir discovers, root wins on both, neither = deny-all/no-path. Gates: clippy -D at the points posture clean, 22/22 kat_redact_g4, 4/4 discover homes, live re-export proof byte-identical (301 rows / batch f8c385ef1b24 pre- and post-migration).

## 2026-12-27 — Issues 232 + 311 CLOSED (UNREACHABLE-BY-PREMISE, option 2): the blueprint dual-arm census's armed arm has no producer

CLOSED by zed-70ea92ba@m3 (the riir-refine idle housekeeping sweep continuation, lease epoch 1798382980), executing issue 311's pre-registered option 2 — the fallback its route clause names when the producer seam is unrunnable — because the producer seam is measured ABSENT from the code: the campaign row's only construction site (`src/bin/heal.rs` blueprint append) hard-codes `arm: "incumbent"`, and no `meta_blueprint` Phase-B feature, arm selector, or armed-plan producer ever landed (Proposal 024 Phase A shipped the instrument only, by design — blueprint.rs module docs). Evidence stack: (a) the 12-27 all-repo census (31 stores, 260 campaigns, epoch range 1794165914→1798382062): armed-arm = 0, incumbent = 260 — four re-reads (12-09→12-27) all below the preregistered confirmation floor, the newest blocker structural; (b) the per-rule volume half ALSO structurally starved — the fresh-window pool peaked at 5 rules ≥20 outcomes (12-24 read: 411 outcomes on 38 rules, concentrated doc_markdown 130 / unnecessary_cast 106 / double_parens 39 / needless_raw_string_hashes 24 / vec-with-capacity 21) vs the floor's ≥10 armed + ≥10 unarmed = 20 rules × ≥20 outcomes each; the fix workload concentrates on a handful of doc-lint classes and cannot diversify by waiting. Deliberately NOT re-tuning the floor (the preregistration stands; the deficit is in the producer, not the bar). The census stays available as the incumbent-only accrual surface (`--blueprint-report` prints `arm: incumbent=<n>` honestly); the T1–T5 report lanes stay landed and opt-in. RE-OPEN triggers: a lane lands the Proposal-024 Phase-B armed-arm producer (a `meta_blueprint`-gated arm selector writing non-`incumbent` rows) and real armed rows start accruing — then a NEW preregistration names the fresh window, never a silent retry of the old bar. Both issue files removed same commit; this row is the receipt. AGENTS.md's Issue-232 standing-gate line updated to the closed verdict. Session: zed-70ea92ba@m3, 2026-12-27T14:5xZ.
