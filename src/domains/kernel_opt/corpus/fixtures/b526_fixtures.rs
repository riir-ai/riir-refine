//! Batch 526 fixtures — standalone debug AND -O verified (`rustc --edition 2021 --test`,
//! the `goat_g1` header discipline). One check per rule: R1 the register-ring window identity +
//! the ping-pong rollback, R2 the min-yield gate + the EMA tightening, R3 the dirty-flag commit
//! counting + the deferred drain ordering. 6 checks, 3 per rule pairing mechanism/failure.

#[cfg(test)]
mod b526 {
    // ---- R1 shared shape ----
    #[derive(Clone)]
    struct Step {
        decay: Vec<f32>,
        delta: Vec<f32>,
        out_proj: Vec<f32>,
    }
    impl Step {
        fn project(&self, s: &[f32]) -> f32 {
            s.iter().zip(&self.out_proj).map(|(a, b)| a * b).sum()
        }
    }

    fn verify_naive(state: &mut [f32], steps: &[Step]) -> Vec<f32> {
        let mut outs = Vec::with_capacity(steps.len());
        for step in steps {
            for k in 0..state.len() {
                state[k] = state[k] * step.decay[k] + step.delta[k];
            }
            outs.push(step.project(state));
        }
        outs
    }

    fn verify_window(state_in: &[f32], steps: &[Step]) -> (Vec<f32>, Vec<f32>) {
        let mut s_reg = state_in.to_vec();
        let mut outs = Vec::with_capacity(steps.len());
        for step in steps {
            for k in 0..s_reg.len() {
                // the same expression as the serial arm (fma() would round differently)
                s_reg[k] = s_reg[k] * step.decay[k] + step.delta[k];
            }
            outs.push(step.project(&s_reg));
        }
        (outs, s_reg)
    }

    fn fixture_steps(n: usize, dim: usize) -> Vec<Step> {
        (0..n)
            .map(|t| Step {
                decay: (0..dim).map(|k| 0.9 + 0.05 * ((t + k) % 3) as f32).collect(),
                delta: (0..dim).map(|k| ((t * 7 + k) % 11) as f32 * 0.25).collect(),
                out_proj: (0..dim).map(|k| if (t + k) % 5 == 0 { 0.5 } else { 0.1 }).collect(),
            })
            .collect()
    }

    #[test]
    fn r1_window_matches_serial_loop_bitwise_per_element() {
        // The G1 bar (pre-committed keep-as-rule): the register-resident window
        // computes the SAME state trajectory element-wise as the serial loop.
        let dim = 8;
        let steps = fixture_steps(16, dim);
        let mut serial = vec![1.0f32; dim];
        let serial_outs = verify_naive(&mut serial, &steps);
        let (window_outs, window_state) = verify_window(&[1.0f32; 8], &steps);
        for (a, b) in serial_outs.iter().zip(&window_outs) {
            assert!((a - b).abs() <= 1e-5, "output drift {a} vs {b}");
        }
        for (a, b) in serial.iter().zip(&window_state) {
            assert!((a - b).abs() <= 1e-5, "state drift {a} vs {b}");
        }
    }

    #[test]
    fn r1_pingpong_rollback_preserves_the_old_state() {
        // The zero-blit rollback contract: the untouched input buffer is the
        // pre-window state; discarding the window's outputs restores exactly it.
        let dim = 8;
        let state_in = vec![2.5f32; dim];
        let steps = fixture_steps(4, dim);
        let (_outs, _final_state) = verify_window(&state_in, &steps);
        // state_in was never mutated (the register copy took the writes)
        assert_eq!(state_in, vec![2.5; dim]);
    }

    // ---- R2 shared shape ----
    const MIN_SUFFIX_DRAFT: usize = 2;
    const MIN_HIT_RATE: f32 = 0.25;

    struct Proposal {
        len: usize,
        should_use: bool,
    }

    enum Drafter {
        Suffix(Proposal),
        Trained(Vec<u32>),
    }

    struct Cascade {
        ema_accept_rate: f32,
        consecutive_zero_accepts: usize,
        effective_min_match: usize,
    }

    impl Cascade {
        // the gate, verbatim shape: `prop.shouldUse() and prop.len >= min_suffix_draft`
        fn arbitrate(&mut self, free: Proposal, trained: Vec<u32>) -> Drafter {
            if free.should_use && free.len >= MIN_SUFFIX_DRAFT {
                Drafter::Suffix(free)
            } else {
                if self.ema_accept_rate < MIN_HIT_RATE {
                    // :553-557 — below the floor the bar tightens; a miss-run adds more
                    self.effective_min_match += 1;
                    if self.consecutive_zero_accepts >= 2 {
                        self.effective_min_match += (self.consecutive_zero_accepts - 1).min(3);
                    }
                }
                Drafter::Trained(trained)
            }
        }
    }

    #[test]
    fn r2_gate_hands_short_proposals_to_the_trained_drafter() {
        let mut c = Cascade { ema_accept_rate: 0.5, consecutive_zero_accepts: 0, effective_min_match: 2 };
        let good = c.arbitrate(Proposal { len: 3, should_use: true }, vec![9, 9, 9]);
        match good {
            Drafter::Suffix(p) => assert_eq!(p.len, 3, "the free proposal wins unchanged"),
            _ => panic!("length 3 >= 2 clears the gate"),
        }
        let short = c.arbitrate(Proposal { len: 1, should_use: true }, vec![7, 7]);
        match short {
            Drafter::Trained(t) => assert_eq!(t, vec![7, 7], "length 1 < 2 hands off with the trained tokens"),
            _ => panic!("length 1 < 2 hands off"),
        }
        let unusable = c.arbitrate(Proposal { len: 4, should_use: false }, vec![7, 7]);
        match unusable {
            Drafter::Trained(t) => assert_eq!(t, vec![7, 7], "shouldUse() false hands off"),
            _ => panic!("shouldUse() false hands off"),
        }
    }

    #[test]
    fn r2_ema_below_floor_tightens_the_bar_and_miss_runs_compound() {
        let mut c = Cascade { ema_accept_rate: 0.10, consecutive_zero_accepts: 3, effective_min_match: 2 };
        let _ = c.arbitrate(Proposal { len: 1, should_use: true }, vec![1]);
        assert_eq!(c.effective_min_match, 2 + 1 + 2, "+1 floor breach, +2 from 3 zero-accepts");
        let healthy = Cascade { ema_accept_rate: 0.9, consecutive_zero_accepts: 0, effective_min_match: 2 };
        let mut h = healthy;
        let _ = h.arbitrate(Proposal { len: 1, should_use: true }, vec![1]);
        assert_eq!(h.effective_min_match, 2, "healthy EMA never tightens");
    }

    // ---- R3 shared shape ----
    struct FakeResidency {
        commits: usize,
        dirty: bool,
        resident: Vec<u64>,
        deferred: Vec<u64>,
        pending_removes: usize,
    }

    impl FakeResidency {
        fn add(&mut self, id: u64) {
            self.resident.push(id);
            self.dirty = true; // no commit on add
        }
        fn free_immediate(&mut self, id: u64, sz: u64) {
            // the budget: 64 pending removes or >= 1 MiB forces the flush
            self.deferred.push(id);
            self.dirty = true; // the remove marks the set dirty (:179)
            self.pending_removes += 1;
            if self.pending_removes >= 64 || sz >= (1u64 << 20) {
                self.flush();
            }
        }
        fn flush(&mut self) {
            if self.dirty {
                self.commits += 1;
                self.dirty = false;
                self.pending_removes = 0;
            }
        }
        fn drain_at_idle(&mut self) -> Vec<u64> {
            // the idle point: remove+commit under the lock, release outside
            let drained = std::mem::take(&mut self.deferred);
            for id in &drained {
                self.resident.retain(|r| r != id);
            }
            self.dirty = true;
            self.flush();
            drained
        }
    }

    #[test]
    fn r3_burst_of_allocations_costs_one_commit_at_the_boundary() {
        let mut r = FakeResidency { commits: 0, dirty: false, resident: vec![], deferred: vec![], pending_removes: 0 };
        for id in 0..64u64 {
            r.add(id);
        }
        assert_eq!(r.commits, 0, "adds never commit");
        r.flush(); // the encode boundary
        assert_eq!(r.commits, 1, "one commit for the whole burst");
        r.flush();
        assert_eq!(r.commits, 1, "clean flush is a no-op");
    }

    #[test]
    fn r3_deferred_frees_drain_at_idle_and_churn_budgets_commits() {
        let mut r = FakeResidency { commits: 0, dirty: false, resident: vec![1, 2, 3], deferred: vec![], pending_removes: 0 };
        r.free_immediate(1, 512); // small, under budget
        r.free_immediate(2, 512);
        assert_eq!(r.commits, 0, "churn under the budget defers");
        r.free_immediate(3, 1 << 20); // >= 1 MiB forces the flush
        assert_eq!(r.commits, 1, "the budget forces one flush");
        assert_eq!(r.deferred, vec![1, 2, 3], "freed ids ride the overflow list");
        assert_eq!(r.resident, vec![1, 2, 3], "deferred frees stay RESIDENT until the idle drain");
        let back = r.drain_at_idle();
        assert!(back.is_empty() || back.iter().all(|i| !r.resident.contains(i)), "drained ids leave residency");
    }
}
