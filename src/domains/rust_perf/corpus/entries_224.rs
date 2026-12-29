//! Entries slice — Batch 633 (2026-12-29): the xirtus wave-2 POOL tranche 5 —
//! the pool remainder, `rust_perf` half: `polymour` N3 endpoint-bucket chain
//! assembly (Plan 635 T6 pool clause / Research 639 wave-2 addendum the
//! controlling record; the ledger `.issues/314` Wave-2 pool roster).
//! Lease: plan 635, zed-e9225d24@4090 epoch 1798531138.
//! Source: `polymour` @ `8234e5a1af20691131d7dc83f7e85abe34b9f833`
//! (**GPL-3.0-only**, transcription-only posture — outbound-PR fail-closed;
//! T0 clone HEAD == pin EXACT). ONE rule carrying BOTH staged instances
//! (the mechanism's two spellings): the undirected retopology polyline
//! chaining (`crates/sex-3d/src/retopo.rs:1183` `chain_segments`) and the
//! directed cut-loop assembly (`crates/sex-3d/src/fracture.rs:401`
//! `chain_cut_segments`). Dedup greps at landing HEAD (`rust_perf` 810 +
//! `kernel_opt` 1305, hits READ): chain-assembly/nearest-unused-endpoint/
//! endpoint-bucket = ZERO owners corpus-wide (the `entries_103` chain hits
//! are the symlink/visited-set CAP law — a cycle guard over a walk, never
//! an assembly lookup; `entries_142`'s chain hits are curve flattening;
//! `entries_39`'s restore-point-chain is disk-state identity; `entries_14`'s
//! snapshot-chain is drafter context); spatial-hash = the hits are
//! `entries_221`'s bitset rule quoting the SOURCE's own walk (the structure
//! an input feeds, never a bucketed-lookup law); polyline/contour assembly
//! = ZERO. The wave-2 roster's "×2" = two source instances of one law, both
//! byte-verified at the pin. NotBenchable-by-domain `bench_spec None` (the
//! deciding axis is a DISTANCE-EVALUATION COUNT over a soup with low
//! neighborhood occupancy — a load-invariant op-count conjunction the validator's
//! ns/iter + allocs template cannot express; the B458/B624 validator-
//! fallback posture — the fixture IS the executed evidence, with the count
//! axes deterministic and asserted, counted INSIDE the pick).
//!
//! The rule:
//! - [`endpoint_bucket_chain_lookup`] — chaining a soup of segments into
//!   polylines/loops resolves each extension step's nearest-unused-endpoint
//!   pick through a quantized-position endpoint bucket (built once, cell
//!   size = the join tolerance, queried over the neighborhood cells), never
//!   a full linear scan over the unused set per step.
//!
//! Fixture preflight: `corpus/fixtures/b633_perf_fixtures.rs`, debug AND -O,
//! zero warnings; every shipped `fixed_code` carries EMBEDDED `#[test]`
//! arms (the verdict-B7 law — the shipped-code gate asserts a nonzero
//! passed count, never a green zero).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "endpoint-bucket-chain-lookup".to_string(),
        name: "chaining a soup of free segments into polylines or loops (each step extends the chain from its tail by the nearest unused endpoint within a join tolerance, forward from the tail AND backward from the head) resolves each step's pick through a spatial endpoint bucket — both endpoints indexed once by quantized position at cell size = the tolerance, the step querying only the neighborhood cells — never a full linear scan over every unused segment per step (the naive form pays O(S) distance evaluations PER STEP — O(S²) over a chain; the bucketed form pays only the candidates in the neighborhood cells, the win conditioned on LOW OCCUPANCY — few unused endpoints inside the queried neighborhood relative to S (a soup whose joins spread cell to cell; CONCENTRATION is the opposite of the win condition: a soup packed into one cell puts every unused endpoint inside every query's neighborhood and the counts match) — the pick IDENTICAL under the (distance, index, side) min with the a-side winning same-segment ties, the naive's exact first-tested-side semantics)".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (the two spellings at the pin — rescan EVERY unused segment
// per chaining step, forward from the tail AND backward from the head;
// O(S) distance evaluations per step, O(S^2) over a chain):

// spelling 1 — undirected, extends both ways (retopo.rs:1183 chain_segments:
// the forward loop scans all segs for the nearest endpoint to the tail:
//   for (i, &(a, b)) in segs.iter().enumerate() {
//       if used[i] { continue; }
//       let da = (a - tail).length_squared();
//       if da < best_d2 { best_d2 = da; best = Some((i, b)); }
//       let db = (b - tail).length_squared();
//       if db < best_d2 { best_d2 = db; best = Some((i, a)); }
//   }
// (the a endpoint is tested FIRST with strict <, so on an exact
// same-segment tie the a-side wins — the pick semantics the bucketed
// form must reproduce) and the backward loop rescans all segs again
// from the head, inserting at the FRONT (:1228-1242, the insert :1245):
//   let head = pts[0];
//   ... same scan ...
//   pts.insert(0, prev_pt);
// every step pays the whole unused set, and the backward form pays it
// all again.
fn chain_naive(segs: &[(f32, f32)], tol2: f32) -> Vec<(Vec<f32>, bool)> {
    let mut used = vec![false; segs.len()];
    let mut chains = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut pts = vec![segs[start].0, segs[start].1];
        // extend FORWARD from the tail
        loop {
            let tail = *pts.last().unwrap();
            let mut best = None;
            let mut best_d2 = tol2;
            for (i, &(a, b)) in segs.iter().enumerate() {
                if used[i] {
                    continue;
                }
                let da = (a - tail) * (a - tail);
                if da < best_d2 {
                    best_d2 = da;
                    best = Some((i, b));
                }
                let db = (b - tail) * (b - tail);
                if db < best_d2 {
                    best_d2 = db;
                    best = Some((i, a));
                }
            }
            match best {
                Some((idx, next)) => {
                    used[idx] = true;
                    pts.push(next);
                }
                None => break,
            }
        }
        // extend BACKWARD from the head (the source's own second pass)
        loop {
            let head = pts[0];
            let mut best = None;
            let mut best_d2 = tol2;
            for (i, &(a, b)) in segs.iter().enumerate() {
                if used[i] {
                    continue;
                }
                let da = (a - head) * (a - head);
                if da < best_d2 {
                    best_d2 = da;
                    best = Some((i, b));
                }
                let db = (b - head) * (b - head);
                if db < best_d2 {
                    best_d2 = db;
                    best = Some((i, a));
                }
            }
            match best {
                Some((idx, prev)) => {
                    used[idx] = true;
                    pts.insert(0, prev);
                }
                None => break,
            }
        }
        // the closed test keeps the source's SQUARED semantics:
        // length_squared() <= tol2 * 4.0 (the 2x-radius loop slack)
        let closed = pts.len() >= 3
            && (pts[0] - *pts.last().unwrap()).powi(2) <= tol2 * 4.0;
        if closed {
            pts.pop();
        }
        chains.push((pts, closed));
    }
    chains
}

// spelling 2 — directed closed-loop assembly (fracture.rs:401
// chain_cut_segments: the loop's pick scans all segments for the closest
// unused START matching the tail:
//   for (k, &(sa, _)) in segments.iter().enumerate() {
//       if !used[k] {
//           let d = sa.distance(tail);
//           if d < best_dist { best_dist = d; best_idx = Some(k); }
//       }
//   }
// — START endpoints only (directed matching), tol = 1e-3 hardcoded at the
// pin; the closure pre-check :418-421 `if chain.len() >= 3 &&
// tail.distance(chain[0]) <= tol { chain.pop(); break; }` and the
// degenerate-push guard :437-439 `if next_pt.distance(tail) > 1e-6`;
// same whole-set rescan per step).
"#
        .to_string(),
        fixed_code: r#"// FIXED: index both endpoints of every segment into a quantized
// position bucket ONCE (cell size = the join tolerance, so any endpoint
// within tolerance of a query lies in the query's neighborhood cells),
// then each chaining step evaluates distances only against the
// candidates in those cells — forward from the tail AND backward from
// the head, both passes bucketed. THE PICK KEY IS (distance, index,
// side) with the a-side winning same-segment ties — the naive form's
// exact semantics (the a endpoint tested first with strict <; cross-
// segment ties go to the LOWER index; same-segment ties go to the a
// side, never whichever cell the scan hit first). The candidate entry
// carries WHICH endpoint matched (the side flag) so the opposite
// endpoint extends the chain — never a recompute.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Seg {
    a: f32,
    b: f32,
}

/// One bucket key per CELL-SIZE-quantized scalar position (the 1-D form of
/// the law; the source's 3-D instances key floor(pos / tol) per axis).
fn cell_of(p: f32, cell: f32) -> i64 {
    (p / cell).floor() as i64
}

/// The endpoint index: segment endpoint -> bucket. Built once, O(S).
/// `is_a` names the side (true = the segment's `a` endpoint sits here).
fn endpoint_buckets(segs: &[Seg], tol: f32) -> HashMap<i64, Vec<(usize, bool)>> {
    let mut map: HashMap<i64, Vec<(usize, bool)>> = HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        map.entry(cell_of(s.a, tol)).or_default().push((i, true));
        map.entry(cell_of(s.b, tol)).or_default().push((i, false));
    }
    map
}

/// The per-step pick: query the neighborhood cells around `q`, evaluate
/// distance only against the candidates found, pick the (d2, index,
/// a-first) min among UNUSED segments, within tol2. Returns
/// (segment, matched-is-a-side, evaluations-performed).
fn pick_near(
    q: f32,
    segs: &[Seg],
    used: &[bool],
    buckets: &HashMap<i64, Vec<(usize, bool)>>,
    tol2: f32,
) -> (Option<(usize, bool)>, u64) {
    let cell = tol2.sqrt();
    let base = cell_of(q, cell);
    let mut best: Option<(usize, bool, f32)> = None;
    let mut evals = 0u64;
    for dc in -1..=1 {
        let Some(cands) = buckets.get(&(base + dc)) else {
            continue;
        };
        for &(i, is_a) in cands {
            if used[i] {
                continue;
            }
            let p = if is_a { segs[i].a } else { segs[i].b };
            evals += 1;
            let d2 = (p - q) * (p - q);
            if d2 >= tol2 {
                continue;
            }
            // lexicographic min: (d2, index, side) — strictly smaller
            // distance wins; an exact cross-segment tie goes to the
            // LOWER index; an exact same-segment tie goes to the A SIDE
            // (the naive's first-tested-side semantics).
            let better = match best {
                None => true,
                Some((bi, b_is_a, bd2)) => {
                    d2 < bd2
                        || (d2 == bd2 && i < bi)
                        || (d2 == bd2 && i == bi && is_a && !b_is_a)
                }
            };
            if better {
                best = Some((i, is_a, d2));
            }
        }
    }
    (best.map(|(i, is_a, _)| (i, is_a)), evals)
}

fn chain_bucketed(segs: &[Seg], tol: f32) -> Vec<(Vec<f32>, bool)> {
    let tol2 = tol * tol;
    let buckets = endpoint_buckets(segs, tol);
    let mut used = vec![false; segs.len()];
    let mut chains = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut pts = vec![segs[start].a, segs[start].b];
        // extend FORWARD from the tail
        loop {
            let tail = *pts.last().unwrap();
            let (pick, _) = pick_near(tail, segs, &used, &buckets, tol2);
            match pick {
                Some((idx, matched_is_a)) => {
                    let s = segs[idx];
                    pts.push(if matched_is_a { s.b } else { s.a });
                    used[idx] = true;
                }
                None => break,
            }
        }
        // extend BACKWARD from the head (the source's own second pass)
        loop {
            let head = pts[0];
            let (pick, _) = pick_near(head, segs, &used, &buckets, tol2);
            match pick {
                Some((idx, matched_is_a)) => {
                    let s = segs[idx];
                    pts.insert(0, if matched_is_a { s.b } else { s.a });
                    used[idx] = true;
                }
                None => break,
            }
        }
        let closed = pts.len() >= 3
            && (pts[0] - *pts.last().unwrap()).powi(2) <= tol2 * 4.0;
        if closed {
            pts.pop();
        }
        chains.push((pts, closed));
    }
    chains
}

#[test]
fn bucketed_chains_match_the_naive_pick() {
    // a clustered spine + isolated segments: both forms must produce
    // IDENTICAL chains (forward AND backward extension).
    let segs: Vec<Seg> = (0..200)
        .map(|i| {
            let x = (i as f32) * 1.5 + ((i * 7) % 3) as f32 * 0.1;
            Seg { a: x, b: x + 1.2 }
        })
        .chain([Seg { a: 900.0, b: 950.0 }, Seg { a: 40.25, b: 41.0 }])
        .collect();
    let tol = 0.5;
    let want = run_naive(&segs, tol).0;
    let got = chain_bucketed(&segs, tol);
    assert_eq!(got, want);
    // the backward pass joins the pre-start segment too: the chain that
    // begins at (40.25, 41.0) absorbed its in-tolerance predecessor.
    assert!(got.iter().any(|(p, _)| p.first() == Some(&39.0) || p.last() == Some(&41.0)));
}

#[test]
fn the_backward_pass_joins_the_pre_start_segment() {
    // the verdict r1's B3 counterexample: [(2,3), (1,2)] at tol 0.5 —
    // the FORWARD pass from tail 3 finds nothing (both seg1 endpoints at
    // d2 >= 1.0 >= tol2 0.25), the BACKWARD pass from head 2 finds
    // seg1's b endpoint AT the head (d2 = 0) — ONE chain [1, 2, 3]
    // emerges (the naive form's own shape). A forward-only port returns
    // two chains.
    let segs = [Seg { a: 2.0, b: 3.0 }, Seg { a: 1.0, b: 2.0 }];
    let tol = 0.5;
    let want = run_naive(&segs, tol).0;
    let got = chain_bucketed(&segs, tol);
    assert_eq!(got, want);
    assert_eq!(got.len(), 1, "the backward pass joined the two segments");
    assert_eq!(got[0].0, vec![1.0, 2.0, 3.0]);
}

#[test]
fn the_count_axis_is_the_win() {
    // the deciding axis: distance evaluations, counted INSIDE the pick
    // (the verdict r1's B2 — the counter must live where the comparison
    // executes). Clustered spine, S = 201: the naive evaluates every
    // unused segment's BOTH endpoints per step; the bucketed form only
    // the neighborhood candidates.
    let segs: Vec<Seg> = (0..200)
        .map(|i| {
            let x = (i as f32) * 1.5 + ((i * 7) % 3) as f32 * 0.1;
            Seg { a: x, b: x + 1.2 }
        })
        .chain([Seg { a: 900.0, b: 950.0 }])
        .collect();
    let tol = 0.5;
    let naive = run_naive(&segs, tol).1;
    let bucketed = run_bucketed_counted(&segs, tol);
    assert!(bucketed < naive / 4, "bucketed {bucketed} vs naive {naive}");
}

#[test]
fn the_one_cell_soup_is_the_anti_regime() {
    // 200 segments packed into ONE tolerance cell: every query's
    // neighborhood contains EVERY unused endpoint — the bucketed count
    // matches the naive (the map overhead is pure loss). The win needs
    // LOW OCCUPANCY — few unused endpoints inside the queried
    // neighborhood relative to S — never concentration: the concentrated
    // soup IS the anti-regime.
    let segs: Vec<Seg> = (0..200)
        .map(|i| {
            let x = 10.0 + (i as f32) * 0.001; // [10, 10.2]: one 0.5 cell
            Seg { a: x, b: x + 0.0005 }
        })
        .collect();
    let tol = 0.5;
    let naive = run_naive(&segs, tol).1;
    let bucketed = run_bucketed_counted(&segs, tol);
    assert_eq!(bucketed, naive, "the one-cell soup erases the win");
    // correctness still holds (never a wrong chain)
    assert_eq!(run_naive(&segs, tol).0, chain_bucketed(&segs, tol));
}

#[test]
fn ties_keep_the_earliest_index() {
    // two candidate endpoints EQUIDISTANT from the tail, both strictly
    // inside the tolerance, on DIFFERENT segments: both forms must pick
    // the LOWER segment index (the naive's first-index tie-break).
    let segs = [
        Seg { a: 10.0, b: 11.0 }, // start: pts [10, 11]
        Seg { a: 12.0, b: 20.0 }, // idx 1: a at 12.0 — d2 = 1.0
        Seg { a: 12.0, b: 30.0 }, // idx 2: a at 12.0 — the exact tie
    ];
    let tol = 2.0; // tol2 = 4.0; both candidates at d2 = 1.0 qualify
    let want = run_naive(&segs, tol).0;
    let got = chain_bucketed(&segs, tol);
    assert_eq!(got, want);
    // the tie went to idx 1: the chain continues through the OPPOSITE
    // endpoint 20.0, never 30.0 (the chain carries the traveled
    // endpoints, never the matched joint).
    assert_eq!(got[0].0, vec![10.0, 11.0, 20.0]);
    assert_eq!(got[1].0, vec![12.0, 30.0]);
}

#[test]
fn same_segment_ties_go_to_the_a_side() {
    // the verdict r1's B1 counterexample: ONE segment straddling the
    // tail with BOTH endpoints equidistant — the naive tests the a
    // endpoint FIRST with strict <, so the a side wins and the b
    // endpoint extends the chain. A bucket form that breaks same-
    // segment ties by cell-scan order picks the WRONG side.
    // seg1: a = 10.25, b = 9.75 — both at d2 = 0.0625 from tail 10.0.
    let segs = [Seg { a: -50.0, b: 10.0 }, Seg { a: 10.25, b: 9.75 }];
    let tol = 0.5;
    let want = run_naive(&segs, tol).0;
    let got = chain_bucketed(&segs, tol);
    assert_eq!(got, want, "the same-segment tie is side-exact");
    // the naive's pick: the a endpoint matched (10.25), so the chain
    // extends through the b endpoint 9.75 — never 10.25.
    assert_eq!(got[0].0, vec![-50.0, 10.0, 9.75]);
}

#[test]
fn tiny_soups_stay_correct_anti_regime() {
    // S = 3: the map build costs more than the scans would — the
    // ANTI-REGIME. Correctness still holds (never a wrong chain).
    let segs = [
        Seg { a: 0.0, b: 1.0 },
        Seg { a: 1.1, b: 2.0 },
        Seg { a: 2.1, b: 3.0 },
    ];
    let tol = 0.2;
    assert_eq!(chain_bucketed(&segs, tol), run_naive(&segs, tol).0);
}

// ---- the naive reference + counters (fixture-only helpers; the naive
// does ONE whole-set scan per step, counting every endpoint distance
// evaluation; both passes forward AND backward) ----
fn run_naive(segs: &[Seg], tol: f32) -> (Vec<(Vec<f32>, bool)>, u64) {
    let tol2 = tol * tol;
    let mut used = vec![false; segs.len()];
    let mut chains = Vec::new();
    let mut evals = 0u64;
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut pts = vec![segs[start].a, segs[start].b];
        loop {
            let tail = *pts.last().unwrap();
            let mut best: Option<(usize, bool, f32)> = None;
            for (i, s) in segs.iter().enumerate() {
                if used[i] {
                    continue;
                }
                for (si, &p) in [s.a, s.b].iter().enumerate() {
                    evals += 1;
                    let d2 = (p - tail) * (p - tail);
                    let is_a = si == 0;
                    if d2 < best.map_or(tol2, |(_, _, bd)| bd) {
                        best = Some((i, is_a, d2));
                    }
                }
            }
            match best {
                Some((idx, is_a, _)) => {
                    let s = segs[idx];
                    pts.push(if is_a { s.b } else { s.a });
                    used[idx] = true;
                }
                None => break,
            }
        }
        loop {
            let head = pts[0];
            let mut best: Option<(usize, bool, f32)> = None;
            for (i, s) in segs.iter().enumerate() {
                if used[i] {
                    continue;
                }
                for (si, &p) in [s.a, s.b].iter().enumerate() {
                    evals += 1;
                    let d2 = (p - head) * (p - head);
                    let is_a = si == 0;
                    if d2 < best.map_or(tol2, |(_, _, bd)| bd) {
                        best = Some((i, is_a, d2));
                    }
                }
            }
            match best {
                Some((idx, is_a, _)) => {
                    let s = segs[idx];
                    pts.insert(0, if is_a { s.b } else { s.a });
                    used[idx] = true;
                }
                None => break,
            }
        }
        let closed = pts.len() >= 3
            && (pts[0] - *pts.last().unwrap()).powi(2) <= tol2 * 4.0;
        if closed {
            pts.pop();
        }
        chains.push((pts, closed));
    }
    (chains, evals)
}

fn run_bucketed_counted(segs: &[Seg], tol: f32) -> u64 {
    let tol2 = tol * tol;
    let buckets = endpoint_buckets(segs, tol);
    let mut used = vec![false; segs.len()];
    let mut evals = 0u64;
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut pts = vec![segs[start].a, segs[start].b];
        loop {
            let tail = *pts.last().unwrap();
            let (pick, e) = pick_near(tail, segs, &used, &buckets, tol2);
            evals += e;
            match pick {
                Some((idx, is_a)) => {
                    let s = segs[idx];
                    pts.push(if is_a { s.b } else { s.a });
                    used[idx] = true;
                }
                None => break,
            }
        }
        loop {
            let head = pts[0];
            let (pick, e) = pick_near(head, segs, &used, &buckets, tol2);
            evals += e;
            match pick {
                Some((idx, is_a)) => {
                    let s = segs[idx];
                    pts.insert(0, if is_a { s.b } else { s.a });
                    used[idx] = true;
                }
                None => break,
            }
        }
    }
    evals
}
"#
        .to_string(),
        context_notes: Some("Grade B — BENCHABLE-SHAPED with the validator-fallback posture (the deciding axis is a DISTANCE-EVALUATION COUNT over a soup with low neighborhood occupancy — a load-invariant op-count conjunction the validator's ns/iter+allocs template cannot express; the B458/B624 fallback posture: bench_spec None, the fixture IS the executed evidence, the count axes deterministic, asserted, and counted INSIDE the pick where the comparison executes — the verdict fbaba251-class green-zero law). ⛔ THE LAW (xirtus/polymour @ 8234e5a1af20691131d7dc83f7e85abe34b9f833 — T0 clone HEAD == pin EXACT 2026-12-29, quotes byte-verified; GPL-3.0-only, transcription-only, outbound-PR fail-closed). TWO SOURCE INSTANCES, ONE LAW (the wave-2 roster's '×2' is instances, never two rules): (1) UNDIRECTED — retopo.rs:1183 chain_segments(segs, tol): the retopology contour assembler chains free segments into open-or-closed polylines; the FORWARD loop extends from the tail scanning EVERY unused segment's BOTH endpoints (`for (i, &(a, b)) in segs.iter().enumerate() { if used[i] { continue; } let da = (a - tail).length_squared(); if da < best_d2 { ... } let db = (b - tail).length_squared(); ... }` :1200-1214), the BACKWARD loop extends from the head with the SAME whole-set rescan and inserts at the FRONT (`pts.insert(0, prev_pt)` :1228-1242, the insert :1245); the closed test `(pts[0] - *pts.last().unwrap()).length_squared() <= tol2 * 4.0` (:1251-1254 — the 4x factor is the CLOSED-LOOP slack, a radius-2x vs the join radius-1x, kept verbatim in the model); (2) DIRECTED — fracture.rs:401 chain_cut_segments(segments): the cut-loop assembler chains directed (a -> b) segments into closed 3D polygon loops, the pick scans `for (k, &(sa, _)) in segments.iter().enumerate() { if !used[k] { let d = sa.distance(tail); if d < best_dist { ... } } }` (:425-436) — START endpoints only (directed matching), tol = 1e-3 hardcoded at the pin, plus the closure pre-check `if chain.len() >= 3 && tail.distance(chain[0]) <= tol { chain.pop(); break; }` (:418-421) and the degenerate-push guard `if next_pt.distance(tail) > 1e-6` (:437-439). THE COMPLEXITY: both spellings pay O(S) distance evaluations PER STEP (O(S²) over a chain — every step rescans the whole unused set); the bucketed form builds a quantized-position endpoint index ONCE (cell size = the join tolerance — the load-bearing CHOICE: cell == tol means any endpoint within tolerance of the query lies in the query's neighborhood cells, so the neighborhood scan is COMPLETE, never a heuristic miss) and each step evaluates only the neighborhood candidates. ⛔ THE WIN IS CONDITIONAL, never blanket-O(S): every query reads the SAME 3 neighborhood cells, so the win needs FEW UNUSED ENDPOINTS inside that neighborhood relative to S (the spine soup: each step's neighborhood holds a bounded handful of candidates while S grows); CONCENTRATION DESTROYS the win — a soup packed into ONE cell (the fixture's anti-regime arm) has every unused endpoint inside every query's neighborhood and the bucketed count MATCHES the naive exactly (the map overhead is pure loss there). Say low occupancy, never concentration: the concentrated soup IS the anti-regime. THE PICK IS EXACT under the (distance, index, side) key: strictly smaller distance wins; an exact CROSS-segment tie goes to the LOWER index (the naive's first-index scan); an exact SAME-SEGMENT tie goes to the A SIDE (the naive tests the a endpoint FIRST with strict < — the verdict fbaba251-class r1 counterexample: [(-50,10), (10.25,9.75)] at tol 0.5, both seg1 endpoints at d2 = 0.0625 from tail 10 — the a-side pick extends through 9.75, a cell-scan-order tie pick extends through 10.25 and DISAGREES); the candidate entry carries the matched SIDE so the opposite endpoint extends the chain — never a recompute; the fixtures assert chain-identity on clustered + cross-tie + same-segment-tie + backward-join + one-cell + tiny soups. BOTH PASSES ARE BUCKETED (forward from the tail AND backward from the head — the source's own second pass; a forward-only port FRAGMENTS the source's chains: [(2,3),(1,2)] at tol 0.5 is ONE chain [1,2,3] with the backward pass — the backward join rides the shared endpoint at d2 = 0 — two chains without — the fixture pins it). THE UNDIRECTED/DIRECTED SPLIT IS MECHANISM-PRESERVING: the bucket carries BOTH endpoints with a side flag (the undirected matching); the directed spelling drops the is_b side from the index (start endpoints only) — same law, the flag is the switch. ANTI-REGIMES: tiny soups (S below ~16 — the map build costs more than the scans; the fixture keeps correctness, never claims a win); THE ONE-CELL SOUP (all endpoints inside one tolerance cell — every query sees every candidate, the count equals the naive; the fixture asserts the equality); a soup already sorted so the next segment is always adjacent in INDEX order (the naive's early-hit pattern — measure, never assume); tolerance so large it admits wrong joins (a correctness axis outside this rule — cell = tol keeps the neighborhood at 3 cells per axis ALWAYS). DEDUP (greps at landing HEAD, hits READ): chain-assembly/nearest-unused-endpoint/endpoint-bucket/unused-segment = ZERO owners corpus-wide (rust_perf + kernel_opt — the entries_103 chain hits are the symlink/visited-set CAP law (a cycle guard over a WALK, never an assembly lookup), entries_142's chain hits are curve flattening (control-point deviation ladders), entries_39's restore-point-chain is disk-state identity, entries_14's snapshot-then-release-chain is drafter context — all different senses, read not pooled); spatial-hash = the hits quote entries_221's SOURCE structure (the foreplay-net bitset rule names the spatial-hash walk as the input's own walk, never a bucketed-lookup law); polyline/contour/loop-assembly = ZERO. NotBenchable-by-domain bench_spec None (the validator-fallback posture above). FIXTURES ORIGINAL, DERIVED FROM THE SHAPES AT THE PIN: the f633_n3 arms re-derive both spellings as the one 1-D law, assert chain-identity naive-vs-bucketed on clustered/tie/same-segment-tie/backward-join/one-cell/tiny soups, and pin the count axis (bucketed < naive/4 at the S=201 clustered spine; bucketed == naive at the one-cell soup). CITE: xirtus/polymour @ 8234e5a1af20691131d7dc83f7e85abe34b9f833 — crates/sex-3d/src/retopo.rs:1183-1259 (chain_segments: the fn :1183, the forward scan :1200-1214, the backward scan :1228-1242 + the insert :1245, the closed test :1251-1254) + crates/sex-3d/src/fracture.rs:401-451 (chain_cut_segments: the fn :401, the scan :425-436, the closure pre-check :418-421, the degenerate-push guard :437-439), GPL-3.0-only transcription-only. Batch 633 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'polymour N3 endpoint-bucket chaining', both instances).".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}
