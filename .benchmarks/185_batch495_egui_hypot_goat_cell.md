# Bench 185 — Batch 495: the egui R1 hypot-vs-bounded-sqrt GOAT cell (Plan 450 / Research 484 §R1 bench)

**Status:** PASSED — the pre-registered falsifier held (win-or-tie at every size, every run; ZERO losses); equivalence band inside the ≤2 ulp target; the anti-regime census asserts the refusal.

**Cell:** `examples/b495_egui_hypot_cell.rs` — the three pre-registered arms:
- (a) **hypot** — `x.hypot(y)` (the source's landed form, egui emath vec2.rs:190-193 @ `9ef547976`);
- (b) **bounded-sqrt** — `(x*x + y*y).sqrt()` (the rule's fixed arm);
- (c) **f64-widened** — sqrt of the f64 sum cast back (r2's accuracy-ceiling arm).

**Equivalence (sweep-first, f64-referenced — the pre-registered order):**
- in-cell grid sweep: bounded-sqrt **1 ulp** / f64-widened **0 ulp** vs the f64 hypot reference (target ≤ 2 — held);
- full-grid fixture `f495_r1a`: length hypot 0 / sqrt **1 ulp**; normalized hypot 1 / sqrt **1 ulp** — both ≤ 2, PINNED from the measured sweep (debug AND -O bit-identical);
- the rot90 consumer chain (`f495_r1d`): max drift **1 ulp** end-to-end over a 16-point stroke.

**Anti-regime census (`f495_r1b` + the in-cell census):** near-zero deltas (1e-23) — raw sqrt degrades to **0.0**; hypot stays exact (1.0198039e-23); the rule's floor gate REFUSES there and matches hypex exactly (`gated == hypot` true). Overflow ceiling (`f495_r1c`): 3e19² = inf, the regime boundary is real.

**Timing (best-of-15 interleaved pairs per size, ratio = hypot/fixed — >1 means the fixed arm wins):**

| n | bounded-sqrt | f64-widened |
|---|---|---|
| 4,096 | 1.51–2.02× | 1.42–1.87× |
| 16,384 | 1.52–1.96× | 1.44–1.85× |
| 65,536 | 1.52–1.96× | 1.44–1.85× |
| 262,144 | 1.52–1.96× | 1.44–1.85× |

**Run-to-run spread (the honest disclosure):** the ratio is BIMODAL across process invocations — a ~1.95× mode and a ~1.53× mode, both well above 1.0 (win-or-tie holds in EVERY run at EVERY size; the falsifier never fired). The bimodality persisted at load 2.4–5.8 (1-min), AC, powermode auto, no thermal warnings (pmset), and within-run pattern does not track order — the likeliest mechanism is the libm `hypot` dispatch landing on different implementations/vector paths per process (an OS/libc page-placement or CPU-frequency-affinity effect), not load: the two modes appear minutes apart at identical box state. No single-run verdict was taken; the demote clause (any LOSS folds the rule) was never triggered — losses: 0/4 sizes × 12+ runs.

**PROVENANCE** (`../riir-reflex/scripts/bench_preflight.sh`, quoted per the law):

```
PROVENANCE: power=AC Power load=4.23 swap=3426.31M canary=skipped powermode=0(auto) ane=ok
✓ preflight PASSED — quote the PROVENANCE line in the bench record
```

Runs at load 1-min 2.41–5.81 / 30-core M5 Ultra (amo), all above 1.0×. Concurrent consumers at cell time: the Zed editor (~1 core), the sge i292 gate lane finishing; the bimodal modes appeared under BOTH the quiet (2.4) and moderate (5.8) readings, so the modes are not a load artifact.

**Verdict per the pre-registration:** G-equivalence PASS (band ≤ 2 ulp pinned from the sweep), G-falsifier win-or-tie HELD (zero losses anywhere), anti-regime census PASS (the gate refuses, hypot exact), magnitude CONFIRMED (the hypothesis: hypot's scaling path costs ~1.5–2× the bounded sqrt on the bounded band). R1 lands **BENCHABLE** with the bimodal disclosure in-rule. The f64-widened arm confirms sqrt-of-f64 is no faster than bounded-sqrt (1.44–1.87×) — the ceiling arm is accuracy-only, as pre-registered.

**Fixture:** `b495_perf_fixtures.rs` f495_r1a–r1d, 10/10 arms green debug AND -O, zero warnings.

Session: zed-a97e4870@amo, epoch 1797034780. Plan 450 / Research 484. Batch 495.
