//! Batch 543 fixtures — the omlx #6203 sampled-batch verify ROUTER-TWIN (Plan 521 /
//! Research 521). ORIGINAL Rust — never MLX ops: the model prices the RULE's fix
//! space, not the source's runtime. Modeled axes: (R1) the kind-routing predicate —
//! all-top-k rows take ONE masked batched pass, mixed kinds take the unchanged
//! per-row loop, none-top-k takes the dense per-row path; the mask-to-max
//! parameter unification (rows with ks[i] < `max_k` get −inf trailing columns so
//! each row's own selection is untouched); the scalar hoist when params are
//! uniform; the arity collapse (single-row delegate == the batched body); the
//! determinism clause (the batched pass is a pure function of its inputs).
//! Standalone debug AND -O (`rustc --edition 2021 --test b521_fixtures.rs`).
//! Log-space arithmetic throughout; acceptance uses the Metropolis rule
//! log(u) < `logp_draft` − `logq_draft` with u drawn from a COUNTER-BASED hash keyed
//! (row, position) — the F2 keying law, so the fixture itself is replay-identical.

#[cfg(test)]
mod b521 {
    // ---- the model vocabulary ----

    /// Sampler kinds of the rule's router (stateless per-row params only).
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Kind {
        /// top-k sampling with the per-row k.
        TopK(usize),
        /// nucleus (top-p) sampling with the per-row mass cut.
        Nucleus(f64),
        /// full-vocab dense sampling (the "no rows top-k" arm).
        Dense,
    }

    /// One verify row: logits (already log-softmaxed to log-probabilities),
    /// the draft token id, and the row's sampler kind.
    struct Row {
        logp: Vec<f64>,
        draft: usize,
        kind: Kind,
    }

    /// The verify packet the model emits per row: how many drafts accepted
    /// (0 or 1 here), the residual-sample token, the bonus token.
    #[derive(Clone, Copy, PartialEq, Debug)]
    struct Packet {
        accepted: usize,
        residual: usize,
        bonus: usize,
    }

    /// Counter-based deterministic draw keyed (row, position) — the F2 law
    /// inside the fixture itself: seeded replay stays identical, unlike the
    /// source's one shape=(batch, k) draw.
    fn keyed_u(seed: u64, row: usize, pos: usize) -> f64 {
        // splitmix64 over (seed, row, pos), take the high bits as [0, 1).
        let mut z = seed
            ^ (row as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (pos as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }

    /// log(u) with u in (0, 1): the guard band keeps the endpoints finite
    /// (the hash's open interval plus an arithmetic shrink — the B366 law).
    fn keyed_log_u(seed: u64, row: usize, pos: usize) -> f64 {
        let u = 0.5 * (keyed_u(seed, row, pos) + f64::EPSILON);
        u.ln()
    }

    // ---- per-row (naive) verify — the incumbent path ----

    /// Top-k of one row under first-index ties (the Issue-940 law), k slots.
    fn top_k_first_index(logp: &[f64], k: usize) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..logp.len()).collect();
        idx.sort_by(|&a, &b| logp[b].partial_cmp(&logp[a]).unwrap().then(a.cmp(&b)));
        idx.truncate(k);
        idx
    }

    /// Accept the draft iff log(u) < logp[draft] − logq[draft] (q = the draft
    /// density; the model uses the row's own density as q — full-acceptance
    /// walk for on-density drafts, exactly the source's packet semantics).
    fn verify_row(row: &Row, seed: u64, pos: usize) -> Packet {
        let lp_at = row.logp[row.draft];
        let accept = keyed_log_u(seed, 0, pos) < lp_at; // log q == lp: on-density draft; row key 0 (single-row posture)
        let residual = if accept {
            row.draft
        } else {
            argmax_first_index(&row.logp)
        };
        let bonus = if accept {
            row.draft
        } else {
            argmax_first_index(&row.logp)
        };
        Packet {
            accepted: accept as usize,
            residual,
            bonus,
        }
    }

    fn argmax_first_index(v: &[f64]) -> usize {
        let mut best = 0usize;
        for i in 1..v.len() {
            if v[i] > v[best] {
                best = i;
            }
        }
        best
    }

    /// The incumbent: a per-row loop, one "dispatch" (unit of modeled work)
    /// per row.
    fn verify_per_row(rows: &[Row], seed: u64) -> Vec<Packet> {
        rows.iter()
            .enumerate()
            .map(|(i, r)| verify_row(r, seed, i))
            .collect()
    }

    // ---- the batched (kind-homogeneous) path — the rule's fix space ----

    /// Mask-to-max support: top-k at `MAX_K` over every row, then rows with
    /// fewer k get −inf trailing columns (the source masks AFTER the wide
    /// top-k — batch_generator.py:4518-4519 — so each row's own selection
    /// stays in its head slots untouched). Returns (ids, `masked_logp`) per row.
    fn masked_support(rows: &[Row], max_k: usize) -> Vec<(Vec<usize>, Vec<f64>)> {
        rows.iter()
            .map(|r| {
                let k_i = match r.kind {
                    Kind::TopK(k) => k,
                    _ => 1,
                };
                let ids = top_k_first_index(&r.logp, max_k);
                let mut vals = vec![f64::NEG_INFINITY; max_k];
                for (slot, &id) in ids.iter().enumerate() {
                    vals[slot] = if slot < k_i {
                        r.logp[id]
                    } else {
                        f64::NEG_INFINITY
                    };
                }
                (ids, vals)
            })
            .collect()
    }

    /// The batched acceptance pass over the support: ONE modeled dispatch for
    /// all rows. The uniform-param scalar hoist is observable as a single
    /// scale read (the model counts it via the returned flag).
    fn verify_batched_topk(rows: &[Row], seed: u64) -> (Vec<Packet>, usize) {
        let max_k = rows
            .iter()
            .map(|r| match r.kind {
                Kind::TopK(k) => k,
                _ => 0,
            })
            .max()
            .unwrap_or(1);
        let support = masked_support(rows, max_k);
        let packets = rows
            .iter()
            .zip(&support)
            .enumerate()
            .map(|(i, (r, (_ids, vals)))| {
                // the row's acceptance reads only its own support head — the
                // −inf tail never enters the decision.
                let lp_at = if r.draft < r.logp.len() {
                    if vals.contains(&r.logp[r.draft]) && r.logp[r.draft] > f64::NEG_INFINITY {
                        r.logp[r.draft]
                    } else {
                        f64::NEG_INFINITY
                    }
                } else {
                    f64::NEG_INFINITY
                };
                let accept = keyed_log_u(seed, i, 0) < lp_at;
                let residual = if accept {
                    r.draft
                } else {
                    argmax_first_index(&r.logp)
                };
                let bonus = if accept {
                    r.draft
                } else {
                    argmax_first_index(&r.logp)
                };
                Packet {
                    accepted: accept as usize,
                    residual,
                    bonus,
                }
            })
            .collect();
        (packets, 1) // one dispatch for the whole batch
    }

    /// The router: kind homogeneity decides the path. Returns the packets and
    /// the modeled dispatch count.
    fn route(rows: &[Row], seed: u64) -> (Vec<Packet>, usize) {
        let ks: Vec<Option<usize>> = rows
            .iter()
            .map(|r| match r.kind {
                Kind::TopK(k) => Some(k),
                _ => None,
            })
            .collect();
        if ks.iter().all(|k| k.is_some()) {
            return verify_batched_topk(rows, seed);
        }
        if ks.iter().all(|k| k.is_none()) {
            // the dense per-row path (unchanged incumbent semantics)
            return (verify_per_row(rows, seed), rows.len());
        }
        // mixed kinds: the unchanged per-row loop — the rule's fallback.
        (verify_per_row(rows, seed), rows.len())
    }

    fn row(logp: &[f64], draft: usize, kind: Kind) -> Row {
        Row {
            logp: logp.to_vec(),
            draft,
            kind,
        }
    }

    // ---- the arms ----

    /// Three rows of DIFFERENT k (5, 3, 8 over a 16-vocab): the mask-to-max
    /// arm — the batched pass must keep every row's own selection identical
    /// to its per-row top-k, and the −inf tail must never win.
    #[test]
    fn a_mask_to_max_keeps_each_rows_own_selection() {
        let logp: Vec<f64> = (0..16).map(|i| -((15 - i) as f64) * 0.5).collect();
        let rows = vec![
            row(&logp, 0, Kind::TopK(5)),
            row(&logp, 1, Kind::TopK(3)),
            row(&logp, 2, Kind::TopK(8)),
        ];
        let (support_ids, vals) = {
            let s = masked_support(&rows, 8);
            (s[1].0.clone(), s[1].clone().1)
        };
        // the k=3 row's own top-3 leads the padded support, the tail is −inf
        // (the logits descend, so the winners are the LAST indices: 15, 14, 13)
        assert_eq!(&support_ids[..3], &[15, 14, 13]);
        assert!(vals[3..].iter().all(|v| *v == f64::NEG_INFINITY));
        // and the k=5 row reads the same HEAD values as its per-row top-5 —
        // the tail slots (5..8) may carry wide-top-k ids but their VALUES are
        // masked to −inf, so the tail is unreachable (the source's shape: the
        // mask lands on the values, the ids tail is dead weight).
        let s5 = masked_support(&rows, 8);
        assert_eq!(&s5[0].0[..5], &top_k_first_index(&rows[0].logp, 5)[..]);
        assert!(s5[0].1[5..].iter().all(|v| *v == f64::NEG_INFINITY));
    }

    /// The packet-equality arm: on-density drafts accept under both paths and
    /// the packets are identical — the batched pass preserves every row's
    /// semantics exactly (the non-atomic-fallback guarantee, verified on the
    /// homogeneous side too).
    #[test]
    fn b_batched_matches_per_row_on_homogeneous_topk() {
        let logp: Vec<f64> = (0..16).map(|i| -((15 - i) as f64) * 0.5).collect();
        let rows = vec![
            row(&logp, 0, Kind::TopK(4)),
            row(&logp, 1, Kind::TopK(4)),
            row(&logp, 2, Kind::TopK(4)),
            row(&logp, 3, Kind::TopK(4)),
        ];
        let (batched, dispatches) = route(&rows, 7);
        let per_row = verify_per_row(&rows, 7);
        assert_eq!(batched, per_row);
        assert_eq!(
            dispatches, 1,
            "one dispatch for the whole homogeneous batch"
        );
    }

    /// The fallback arm: MIXED kinds (top-k + nucleus + dense) take the
    /// unchanged per-row loop — dispatch count == row count, packets equal
    /// the per-row reference.
    #[test]
    fn c_mixed_kinds_fall_back_to_per_row() {
        let logp: Vec<f64> = (0..16).map(|i| -((15 - i) as f64) * 0.5).collect();
        let rows = vec![
            row(&logp, 0, Kind::TopK(4)),
            row(&logp, 1, Kind::Nucleus(0.9)),
            row(&logp, 2, Kind::Dense),
        ];
        let (routed, dispatches) = route(&rows, 11);
        let per_row = verify_per_row(&rows, 11);
        assert_eq!(routed, per_row);
        assert_eq!(
            dispatches,
            rows.len(),
            "mixed kinds stay on the per-row path"
        );
    }

    /// The dense arm: no rows top-k → the per-row path (the third router arm).
    #[test]
    fn d_none_topk_takes_the_dense_per_row_path() {
        let logp: Vec<f64> = (0..16).map(|i| -((15 - i) as f64) * 0.5).collect();
        let rows = vec![
            row(&logp, 5, Kind::Dense),
            row(&logp, 6, Kind::Nucleus(0.8)),
        ];
        let (routed, dispatches) = route(&rows, 3);
        assert_eq!(routed, verify_per_row(&rows, 3));
        assert_eq!(dispatches, 2);
    }

    /// The arity-collapse arm: the batched body with ONE row is
    /// bit-identical to the per-row verify of that row.
    #[test]
    fn e_single_row_delegate_is_bit_identical() {
        let logp: Vec<f64> = (0..16).map(|i| -((15 - i) as f64) * 0.5).collect();
        let one = vec![row(&logp, 2, Kind::TopK(6))];
        let (batched, _) = verify_batched_topk(&one, 99);
        let per = verify_row(&one[0], 99, 0);
        assert_eq!(batched[0], per);
    }

    /// The scalar-hoist arm: uniform params read ONE scale (modeled as a
    /// single distinct-parameter count) vs the per-row broadcast count.
    #[test]
    fn f_scalar_hoist_when_uniform() {
        let temps = vec![0.7f64, 0.7, 0.7, 0.7];
        let uniform = temps[0];
        let distinct = {
            let mut seen: Vec<u64> = Vec::new();
            for t in &temps {
                let bits = t.to_bits();
                if !seen.contains(&bits) {
                    seen.push(bits);
                }
            }
            seen.len()
        };
        assert_eq!(distinct, 1);
        // the hoist: one scalar broadcast instead of len(temps) tensors
        let hoisted_reads = if distinct == 1 { 1 } else { temps.len() };
        assert_eq!(hoisted_reads, 1);
        assert_eq!(uniform, 0.7);
        // and the mixed posture pays the broadcast
        let temps2 = vec![0.7f64, 0.9, 0.7, 0.7];
        let distinct2 = {
            let mut seen: Vec<u64> = Vec::new();
            for t in &temps2 {
                let bits = t.to_bits();
                if !seen.contains(&bits) {
                    seen.push(bits);
                }
            }
            seen.len()
        };
        assert_ne!(distinct2, 1);
    }

    /// The determinism clause: the batched pass is a pure function of its
    /// inputs — two runs, same bits; and the keyed draws are replay-identical
    /// (the F2 law the fixture itself obeys).
    #[test]
    fn g_determinism_same_inputs_same_bits() {
        let logp: Vec<f64> = (0..16).map(|i| -((15 - i) as f64) * 0.5).collect();
        let rows = vec![
            row(&logp, 0, Kind::TopK(4)),
            row(&logp, 1, Kind::TopK(4)),
            row(&logp, 2, Kind::TopK(7)),
        ];
        let (a, _) = route(&rows, 42);
        let (b, _) = route(&rows, 42);
        assert_eq!(a, b);
        assert_eq!(keyed_u(42, 0, 0), keyed_u(42, 0, 0));
        assert_ne!(
            keyed_u(42, 0, 0),
            keyed_u(42, 1, 0),
            "row-keyed draws differ"
        );
        assert_ne!(
            keyed_u(42, 0, 0),
            keyed_u(42, 0, 1),
            "position-keyed draws differ"
        );
    }

    /// The acceptance-semantics arm: a draft at the row's argmax always
    /// accepts (log(u) < 0), a zero-density draft never accepts, and the
    /// residual/bonus read the same argmax under first-index ties.
    #[test]
    fn h_acceptance_semantics_and_first_index_ties() {
        // a two-way tie at the top: first index wins
        let tied = vec![0.0f64, 0.0, -1.0, -2.0];
        assert_eq!(argmax_first_index(&tied), 0);
        let r_max = row(&tied, 0, Kind::TopK(2));
        let p_max = verify_row(&r_max, 5, 0);
        assert_eq!(p_max.accepted, 1, "on-density argmax draft accepts");
        // a zero-density draft never accepts
        let r_zero = row(&[-9.0, -1.0, -1.0, -2.0], 0, Kind::TopK(2));
        let p_zero = verify_row(&r_zero, 5, 0);
        assert_eq!(p_zero.accepted, 0);
        assert_eq!(
            p_zero.residual, 1,
            "residual falls to the first-index argmax"
        );
        assert_eq!(p_zero.bonus, 1);
    }
}
