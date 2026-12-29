//! Batch 633 `rust_perf` fixture preflight — the xirtus wave-2 POOL tranche 5,
//! the pool remainder (Plan 635 T6 pool clause / Research 639 wave-2
//! addendum). Source: polymour @ `8234e5a1af20691131d7dc83f7e85abe34b9f833`
//! (GPL-3.0-only, transcription-only; T0 clone HEAD == pin EXACT). ORIGINAL
//! MODELS ONLY (the transcription law — the source is never pasted). The
//! N3 rule's law re-derived as the one 1-D endpoint-bucket chain-assembly
//! model, BOTH passes bucketed (forward from the tail AND backward from
//! the head — the source's own second pass), the count axes counted
//! INSIDE the pick where the comparison executes.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b633_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f633_n3_chain_identity: the bucketed form produces the naive form's
//!   exact chains on a clustered + isolated soup (forward AND backward).
//! - f633_n3_count_axis: the distance-evaluation count, counted inside
//!   the pick — bucketed < naive/4 at the S=201 clustered spine.
//! - f633_n3_one_cell_anti_regime: a soup packed into ONE tolerance cell
//!   erases the win (bucketed == naive) — correctness still holds.
//! - f633_n3_tie_first_index: cross-segment equidistant candidates go to
//!   the LOWER index in both forms.
//! - f633_n3_same_segment_tie: the a-side wins same-segment ties in both
//!   forms (the verdict r1's B1 counterexample, side-exact).
//! - f633_n3_backward_join: the backward pass joins the pre-start
//!   segment — [(2,3),(1,2)] at tol 0.5 is ONE chain, never two.
//! - f633_n3_directed_spelling: the directed form (start endpoints only,
//!   the closure pre-check) vs its own naive twin — identical chains.
//! - f633_n3_closed_loop: an exact ring closes with the pop + the flag
//!   identically in both forms.
//! - f633_n3_anti_regime_tiny: S = 3 stays correct.

// ───── the shared model: naive vs bucketed chain assembly ─────

#[derive(Clone, Copy, PartialEq, Debug)]
struct Seg {
    a: f32,
    b: f32,
}

fn cell_of(p: f32, cell: f32) -> i64 {
    (p / cell).floor() as i64
}

fn endpoint_buckets(segs: &[Seg], tol: f32) -> std::collections::HashMap<i64, Vec<(usize, bool)>> {
    let mut map: std::collections::HashMap<i64, Vec<(usize, bool)>> =
        std::collections::HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        map.entry(cell_of(s.a, tol)).or_default().push((i, true));
        map.entry(cell_of(s.b, tol)).or_default().push((i, false));
    }
    map
}

/// the per-step pick: (d2, index, a-first) min over the neighborhood;
/// returns (pick, distance-evaluations-performed) — the counter lives
/// where the comparison executes.
fn pick_near(
    q: f32,
    segs: &[Seg],
    used: &[bool],
    buckets: &std::collections::HashMap<i64, Vec<(usize, bool)>>,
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
            let better = match best {
                None => true,
                Some((bi, b_is_a, bd2)) => {
                    d2 < bd2 || (d2 == bd2 && i < bi) || (d2 == bd2 && i == bi && is_a && !b_is_a)
                }
            };
            if better {
                best = Some((i, is_a, d2));
            }
        }
    }
    (best.map(|(i, is_a, _)| (i, is_a)), evals)
}

fn naive_pick(q: f32, segs: &[Seg], used: &[bool], tol2: f32) -> (Option<(usize, bool)>, u64) {
    let mut best: Option<(usize, bool, f32)> = None;
    let mut evals = 0u64;
    for (i, s) in segs.iter().enumerate() {
        if used[i] {
            continue;
        }
        for (si, &p) in [s.a, s.b].iter().enumerate() {
            evals += 1;
            let d2 = (p - q) * (p - q);
            let is_a = si == 0;
            if d2 < best.map_or(tol2, |(_, _, bd)| bd) {
                best = Some((i, is_a, d2));
            }
        }
    }
    (best.map(|(i, is_a, _)| (i, is_a)), evals)
}

/// Run mode: Naive rescans the whole unused set per step (both passes);
/// Bucketed queries the neighborhood only. Counters count distance
/// evaluations where they execute.
fn run_chain(segs: &[Seg], tol: f32, bucketed: bool) -> (Vec<(Vec<f32>, bool)>, u64, bool) {
    let tol2 = tol * tol;
    let buckets = if bucketed {
        endpoint_buckets(segs, tol)
    } else {
        std::collections::HashMap::new()
    };
    let mut used = vec![false; segs.len()];
    let mut chains = Vec::new();
    let mut evals = 0u64;
    let mut closed_any = false;
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut pts = vec![segs[start].a, segs[start].b];
        let do_pass = |pts: &mut Vec<f32>, used: &mut [bool], evals: &mut u64, front: bool| {
            loop {
                let q = if front { pts[0] } else { *pts.last().unwrap() };
                let (pick, e) = if bucketed {
                    pick_near(q, segs, used, &buckets, tol2)
                } else {
                    naive_pick(q, segs, used, tol2)
                };
                *evals += e;
                match pick {
                    Some((idx, is_a)) => {
                        let s = segs[idx];
                        let next = if is_a { s.b } else { s.a };
                        if front {
                            pts.insert(0, next);
                        } else {
                            pts.push(next);
                        }
                        used[idx] = true;
                    }
                    None => break,
                }
            }
        };
        do_pass(&mut pts, &mut used, &mut evals, false); // forward
        do_pass(&mut pts, &mut used, &mut evals, true); // backward
        let closed = pts.len() >= 3 && (pts[0] - *pts.last().unwrap()).powi(2) <= tol2 * 4.0;
        if closed {
            pts.pop();
            closed_any = true;
        }
        chains.push((pts, closed));
    }
    (chains, evals, closed_any)
}

fn clustered_soup() -> Vec<Seg> {
    (0..200)
        .map(|i| {
            let x = (i as f32) * 1.5 + ((i * 7) % 3) as f32 * 0.1;
            Seg { a: x, b: x + 1.2 }
        })
        .chain([Seg { a: 900.0, b: 950.0 }, Seg { a: 40.25, b: 41.0 }])
        .collect()
}

#[test]
fn f633_n3_chain_identity() {
    let segs = clustered_soup();
    let tol = 0.5;
    let (naive, _, _) = run_chain(&segs, tol, false);
    let (bucketed, _, _) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed, "chain identity on the clustered soup");
    let longest = naive.iter().map(|(p, _)| p.len()).max().unwrap();
    assert!(
        longest >= 4,
        "the clustered spine chains up, longest {longest}"
    );
}

#[test]
fn f633_n3_count_axis() {
    let segs: Vec<Seg> = clustered_soup().into_iter().take(201).collect();
    let tol = 0.5;
    let (_, naive_evals, _) = run_chain(&segs, tol, false);
    let (_, bucketed_evals, _) = run_chain(&segs, tol, true);
    assert!(
        bucketed_evals < naive_evals / 4,
        "bucketed {bucketed_evals} vs naive {naive_evals}"
    );
}

#[test]
fn f633_n3_one_cell_anti_regime() {
    // all endpoints inside ONE tolerance cell (HIGH concentration —
    // every query's neighborhood holds every unused endpoint): the
    // counts match and the win is gone. The win condition is LOW
    // OCCUPANCY — few unused endpoints inside the queried neighborhood
    // relative to S — concentration is its opposite. Correctness
    // still holds.
    let segs: Vec<Seg> = (0..200)
        .map(|i| {
            let x = 10.0 + (i as f32) * 0.001; // [10, 10.2]: one 0.5 cell
            Seg {
                a: x,
                b: x + 0.0005,
            }
        })
        .collect();
    let tol = 0.5;
    let (_, naive_evals, _) = run_chain(&segs, tol, false);
    let (_, bucketed_evals, _) = run_chain(&segs, tol, true);
    assert_eq!(
        bucketed_evals, naive_evals,
        "the one-cell soup erases the win"
    );
    let (naive, _, _) = run_chain(&segs, tol, false);
    let (bucketed, _, _) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed);
}

#[test]
fn f633_n3_tie_first_index() {
    // cross-segment equidistant candidates: BOTH forms pick the earliest
    // index. The chain carries the traveled endpoints (the matched joint
    // is the connection, never a vertex).
    let segs = [
        Seg { a: 10.0, b: 11.0 },
        Seg { a: 12.0, b: 20.0 },
        Seg { a: 12.0, b: 30.0 },
    ];
    let tol = 2.0;
    let (naive, _, _) = run_chain(&segs, tol, false);
    let (bucketed, _, _) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed);
    assert_eq!(bucketed[0].0, vec![10.0, 11.0, 20.0]);
    assert_eq!(bucketed[1].0, vec![12.0, 30.0]);
    assert!(
        !bucketed[0].0.contains(&30.0),
        "the tie never goes to idx 2"
    );
}

#[test]
fn f633_n3_same_segment_tie() {
    // the verdict r1's B1 counterexample: ONE segment straddling the
    // tail with BOTH endpoints equidistant — the naive tests the a
    // endpoint FIRST with strict <, so the a side wins and the b
    // endpoint extends the chain. Side-exact in both forms.
    let segs = [Seg { a: -50.0, b: 10.0 }, Seg { a: 10.25, b: 9.75 }];
    let tol = 0.5;
    let (naive, _, _) = run_chain(&segs, tol, false);
    let (bucketed, _, _) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed, "the same-segment tie is side-exact");
    assert_eq!(bucketed[0].0, vec![-50.0, 10.0, 9.75]);
}

#[test]
fn f633_n3_backward_join() {
    // the verdict r1's B3 counterexample: at tol 0.5 the FORWARD pass
    // from tail 3 finds nothing (both seg1 endpoints at d2 >= 1.0 >=
    // tol2 0.25), but the BACKWARD pass from head 2 finds seg1's b
    // endpoint AT the head (d2 = 0) — ONE chain [1, 2, 3], never two.
    // A forward-only port fragments the source's chains.
    let segs = [Seg { a: 2.0, b: 3.0 }, Seg { a: 1.0, b: 2.0 }];
    let tol = 0.5;
    let (naive, _, _) = run_chain(&segs, tol, false);
    let (bucketed, _, _) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed);
    assert_eq!(
        bucketed.len(),
        1,
        "the backward pass joined the two segments"
    );
    assert_eq!(bucketed[0].0, vec![1.0, 2.0, 3.0]);
}

#[test]
fn f633_n3_directed_spelling() {
    // the directed spelling: only START endpoints are candidates (the
    // fracture.rs chain_cut_segments shape — the is_b side dropped from
    // the index), the closure pre-check pops the ring vertex. The
    // directed form must MATCH its own naive twin (the verdict r1's B3
    // — the directed arm now runs both forms).
    let segs = [
        Seg { a: 0.0, b: 1.0 },
        Seg { a: 1.05, b: 2.0 },
        Seg { a: 2.05, b: 3.0 },
        Seg { a: 3.0, b: 0.05 }, // closes the ring back to seg 0's start
    ];
    let tol = 0.2;
    let tol2 = tol * tol;
    // the START-endpoint index built ONCE outside the step loop (the
    // law's own shape — the naive twin scans, the bucketed form looks
    // up; never a rebuild per step).
    let directed_buckets = {
        let mut map = std::collections::HashMap::new();
        for (i, s) in segs.iter().enumerate() {
            map.entry(cell_of(s.a, tol))
                .or_insert_with(Vec::new)
                .push(i);
        }
        map
    };
    let run_directed = |bucketed: bool| {
        let mut used = vec![false; segs.len()];
        used[0] = true;
        let mut chain = vec![segs[0].a, segs[0].b];
        loop {
            let tail = *chain.last().unwrap();
            // the closure pre-check (the source's own guard)
            if chain.len() >= 3 && (tail - chain[0]).abs() <= tol {
                chain.pop();
                break;
            }
            let mut best: Option<(usize, f32)> = None;
            if bucketed {
                let base = cell_of(tail, tol);
                for dc in -1..=1 {
                    let Some(cands) = directed_buckets.get(&(base + dc)) else {
                        continue;
                    };
                    for &k in cands {
                        if used[k] {
                            continue;
                        }
                        let d2 = (segs[k].a - tail) * (segs[k].a - tail);
                        if d2 >= tol2 {
                            continue;
                        }
                        let better = match best {
                            None => true,
                            Some((bi, bd2)) => d2 < bd2 || (d2 == bd2 && k < bi),
                        };
                        if better {
                            best = Some((k, d2));
                        }
                    }
                }
            } else {
                for (k, s) in segs.iter().enumerate() {
                    if used[k] {
                        continue;
                    }
                    let d2 = (s.a - tail) * (s.a - tail);
                    if d2 < tol2 {
                        let better = match best {
                            None => true,
                            Some((bi, bd2)) => d2 < bd2 || (d2 == bd2 && k < bi),
                        };
                        if better {
                            best = Some((k, d2));
                        }
                    }
                }
            }
            match best {
                Some((k, _)) => {
                    let next = segs[k].b;
                    if (next - tail).abs() > 1e-6 {
                        chain.push(next);
                    }
                    used[k] = true;
                }
                None => break,
            }
        }
        chain
    };
    let naive_chain = run_directed(false);
    let bucketed_chain = run_directed(true);
    assert_eq!(naive_chain, bucketed_chain, "the directed forms agree");
    // the directed chain carries start0 then each matched segment's b
    // endpoint (the joints sa ≈ tail are connections, never vertices) —
    // the source's own chain shape.
    assert_eq!(bucketed_chain, vec![0.0, 1.0, 2.0, 3.0]);
}

#[test]
fn f633_n3_closed_loop() {
    // a ring of segments (seg_i joins p_i to p_{i+1}, the last joins
    // p_{n-1} back to p_0 exactly): the closed flag + the pop identical
    // in both forms.
    let n = 12usize;
    let mut segs: Vec<Seg> = (0..n - 1)
        .map(|i| Seg {
            a: i as f32,
            b: (i + 1) as f32,
        })
        .collect();
    segs.push(Seg {
        a: (n - 1) as f32,
        b: 0.0,
    });
    let tol = 0.2;
    let (naive, _, nc) = run_chain(&segs, tol, false);
    let (bucketed, _, bc) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed);
    assert!(nc, "the ring closed in the naive form");
    assert!(bc, "the ring closed in the bucketed form");
    assert_eq!(bucketed.len(), 1, "one ring chain");
    assert_eq!(bucketed[0].0, (0..n).map(|i| i as f32).collect::<Vec<_>>());
}

#[test]
fn f633_n3_anti_regime_tiny() {
    let segs = [
        Seg { a: 0.0, b: 1.0 },
        Seg { a: 1.1, b: 2.0 },
        Seg { a: 2.1, b: 3.0 },
    ];
    let tol = 0.2;
    let (naive, _, _) = run_chain(&segs, tol, false);
    let (bucketed, _, _) = run_chain(&segs, tol, true);
    assert_eq!(naive, bucketed, "tiny soups stay correct");
}
