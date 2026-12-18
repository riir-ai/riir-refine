# Research 563 — thinmatmul on Metal — NOT TRANSFERABLE (regime math on record)

**Status:** NEGATIVE — no plan, no issue, no corpus batch, no lane moves. The durable artifact is the regime analysis: the fleet's Metal GEMM lanes cannot take a wall-clock win from any construction in this paper, and the note exists so no future session re-derives it.

**Source:** "Thin Matrix Multiplication in O(N²) Time" — Przemysław Uznański (Pathway), 16 Dec 2026, github.com/izulin/thinmatmul (PDF + LaTeX + Lean 4 formalization; no executable algorithm code, no benchmarks, no kernels; no arXiv ID found). Inspected 2026-12-18 over the wire (PDF → pdftotext full read + GitHub tree listing + README live fetch); no clone needed — there is nothing to clone but proofs. Provenance caveats: a draft "originally submitted as an appendix to U.S. Pat. App."; an "AI disclosure" section (results obtained in cooperation with frontier AI models). **The in-universe 2026 references ([OAI26a/b] OpenAI ω ≤ 9/4, [Pas26], [Nav26], [GB26], [VW26]) are the paper's own bibliography context — none independently verified this session; do not cite them as fleet-verified anchors.**

**User question:** "can we do this on metal?" (@research + @distill invoked).

**Pinned claim:** thinmatmul's O(N²) thin-GEMM circuits deliver no wall-clock win on any Metal GEMM lane this fleet runs: (a) our thin shapes (decode tg128, MTP/specdec verify — batch 1–8) are bandwidth-bound, so bilinear-product savings are **expected wall-neutral (arithmetic-intensity argument, ~b/2 MAC per weight-byte vs the M-series ridge), UNMEASURED**; (b) our compute-bound shapes (prefill, β≈1) sit in the ω=9/4-class polynomial-packing/border-rank regime whose constants (C_δ = exp(O(δ^−3/2·log(1/δ))), unspecified λ(β), (log log N)^2/5 factors) put crossover N astronomically above serving shapes; (c) the constructions require exact arithmetic (the paper's own §5 restricts exactness to fixed-point with O(log N) bits / finite fields), which the f16/f32 bit-exact-G1 serving path cannot carry.

## What the paper gives (4 results, all asymptotic)

1. **Thm 1.1 (the thin regime):** for fixed β < 1/2, hN, N, N^β i in O_δ(N²) ops with ≤ N²(1+O_δ(N^−λδ)) bilinear products — up to √N columns at one-matvec cost. Optimal leading constant (RankLower.lean: 1 column provably needs N² products). Construction: tensor powers of a polynomial formula + block grouping into "narrow panels" (Lemma 2.2: u×u block, u^θ columns at u²(1+O(u^−θ)) products, θ ∈ (0,1) an absolute UNSPECIFIED constant) + shared scans + integer first-forms (App. F). Linear maps are sums/differences only — the numerically-benign piece.
2. **Cor 1.2 (β ≥ 1/2):** N^(1+β+1/(4β)+O((log log N)^2/5)) — the rectangular curve of the 2026 ω=9/4 wave, via polynomial-split machinery.
3. **Thm 1.3/1.4 (border rank):** (2+o(1))N² at the threshold; N^9/4·2^O((log log N)²) for square. Border rank needs u-extraction (power-series truncation + coefficient extraction — exactness-required).
4. **§5 Word RAM:** packed finite-field bounds (O(N² log Q / log N) over F_Q, Q ≤ N^C; F_2: O(N²/log N)) — small-field bit-packing, irrelevant to f16 serving.

## The lane map (why no lane moves)

| Lane | Shape | Verdict |
|---|---|---|
| m5ultra decode tg128 (league row 0.8989×, i1296 re-bout 2026-12-03) | batch 1 ⇒ β=0 | The paper's own floor: 1 column = N² products — matvec IS the optimal circuit. Headroom zero asymptotically; bandwidth-bound in practice. |
| MTP/specdec verify (Bench 1278 posture) | batch 3–8, β≈0.3 | The only place we run the paper's β<1/2 regime. Bandwidth-bound at these batches (AI ≈ b/2 MAC per weight-byte ≪ ridge); a perfect FLOP cut is expected wall-neutral, and the circuit's extra N²-class passes (X-side first-form evaluation, intermediates, recombination) add bandwidth — expected net loss. Corroboration: the opponent fork's own thin-window kernel work (#369 GDN L8 staged verify, 8–16 tokens) measured model-level FLAT (0.990–1.022×) — even kernel-shape wins barely move this window; algebraic restructuring moves it less. |
| Prefill pp512–32k (league holds 1.07–1.20×) | batch 512–32k, β≈1 | Compute-bound, blocked GEMM at 60–75% of peak. The paper's regime here is the 9/4-class machinery — unreachable constants. Strassen (constants ~1, the ONLY practically-implemented fast matmul) is not used by llama.cpp/MLX/Accelerate at serving shapes; every deeper construction is strictly further out. |
| Exactness | all | League lanes carry bit-exactness gates (G1 FNV/argmax walk pins); any algebraic restructuring changes every accumulated sum → breaks the pins for zero expected payoff. Numerics cousin already on record: Research 237 row 4 (arXiv:2609.39816 "Beyond Accuracy: Prefix-Invariant Realizations of Low-Precision Fast Matrix Multiplication") — fast matmul's exact cancellations break prefix-invariance under rounding, measured on Qwen2.5-14B. |

**Honesty rows:** the constants argument rests on the fast-matmul precedent (Strassen-family practice; the league's blocked-GEMM peak fractions) and the arithmetic-intensity math — NOT on a measured cell of this paper's below-threshold circuit. The wall-neutral claim for batch 3–8 is UNMEASURED. The i32 fixed-point small-panel port of Lemma 2.2 to Metal is mechanically authorable; it is recorded as OFFERED-NOT-FILED (owner call), same shape as the 2026-12-18 LOP3 verdict's G2 row.

**OFFERED-NOT-FILED:** G-PoC cell — port Lemma 2.2's narrow-panel construction (sums/differences maps + exact i32 products) to a small-panel MSL kernel (e.g. u=64, panel v=4–8), measure on bmo-exclusive M5 Ultra vs the plain matvec at batch v. Pre-registered expectation: parity or loss (bandwidth-bound). Only worth opening if a compute-bound thin-GEMM consumer appears (none exists today).

## Fusion map (per-family artifact rows)

- **refine:** NOT-TRANSFERABLE — no thin GEMM on any rulewright hot path (CPU retrieval/parse). Dedup greps run paginated: `strassen|Strassen|winograd|Winograd|bilinear|matvec|thin.?mat|fast.?matmul` over `src/domains/**` → zero fast-matmul owners; matvec-family hits are fusion/coalescing/reduction-order-class (`fuse-gate-up-gemv-activation`, `matvec-coalesce`, `one-warp-ordered-reduce-row-batched`, `fwht-shuffle-xor-butterfly`) — different mechanisms, all already owned. The only decision-content candidate — the Hopcroft–Kerr/SB26 two-column identity (M·a and Mᵀ·b together at (3N²+N)/2 products, exact) — has ZERO consumer in any workspace repo and zero fix-space to fire in; yield 0 rules ⇒ corpus grade **NO C**, no batch.
- **rethink / instinct / reflex:** NOT-TRANSFERABLE — decision serving is modelless CPU (1 ms serve bar); the laya encoder lane's forwards are prefill-class (β≈1, seq-length batches) — same verdict as the prefill row.
- **riir-train (Path 0.5):** not a training paper — pure circuit complexity, panel skipped per the skill's carve-out.
- **procedure axis:** NO — `./formalization/verify.sh` (check a Lean math formalization) is not a fleet-relevant agent procedure; existing FV skills cover the class.
- **product-coverage axis:** the target consumers would be BLAS-class libs, but nothing is implemented upstream either — nothing to transcribe.

**Closest cousins (considered, not duplicated):** Research 237 row 4 (arXiv:2609.39816 — the low-precision fast-matmul numerics datum; PASS-Redirect appended there this session); the corpus's structured-transform/fusion/few-row families (what actually wins in this space, all owned); HK71/SB26 two-column identity (the paper's own toy; no consumer).

**Verdict-gate provenance:** request_verdict session `e9ac7f92-84f7-483f-8236-e1cbec9aa3bd` — r1 REVISE (three real catches: allocate 563 not 562 — highwater 562 ⇒ next 563, AND three existing bare "Research 562" citations (`001:526`, `206:124`, per reviewer `108:3833`) mean katgpt-rs Research 562 and would have rebound; the dirty-file blob-composition step stale — sibling committed, tree clean; downgrade wall-clock wording to expected-neutral-unmeasured + label the in-universe refs as paper context) → all addressed with evidence (fresh `git status` clean; `dual_allocation_gate` 0/0/0; greps re-run) → r2 AGREE expected per the reviewer's closing line. NOTHING INVENTED — paper quotes at the fetched PDF; league rows at `.docs/09_performance/perf_rematch_league.md` (i1296 re-bout block); Research 237 row at `237_arxiv_walk13_closeout.md:25`.

Session: zed@m3, epoch 1797567300.
