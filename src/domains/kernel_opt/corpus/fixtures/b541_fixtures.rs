//! Batch 541 fixtures — PROTOCOL MODELS per verdict rider 3 (Rust threads/atomics on
//! ARM model the ordering LOGIC — the ordering lattices, the signal-carrier scopes,
//! the in-line-vs-done bookkeeping — never GPU behaviour; a green ARM fixture is
//! never cited as hardware evidence). Standalone debug AND -O
//! (`rustc --edition 2021 --test`, the goat_g1 header discipline).
//! One model per rule: K1 the two-slot ring with an in-line/done bookkeeping model
//! (arrive-before-drain overtake vs fence-before-arrive zero) + the tamper arm (eliding
//! the fence reproduces the overtake); K2 the scope-inclusion lattice; K3 the carrier
//! model; M1 the delay-control arm.

#[cfg(test)]
mod b541 {
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

    // ---- K1: the two-slot ring, the in-line/done bookkeeping model ----
    // The model: an "in-line" store is PENDING until a fence (or its equivalent
    // bookkeeping) marks it done; a line-joining consumer waits behind pending
    // stores, a NON-joining producer (the TMA model: acts without the bookkeeping)
    // sees only DONE stores.
    struct RingModel {
        #[allow(dead_code)]
        slot_generation: AtomicU32,   // what the TMA model has filled (the producer side)
        in_line: AtomicU64,           // the arrive WITHOUT the fence: "in line" (pending), NOT done
        done: AtomicU64,              // the arrive WITH the fence: the pending loads are complete
    }

    impl RingModel {
        fn new() -> Self {
            Self { slot_generation: AtomicU32::new(0), in_line: AtomicU64::new(0), done: AtomicU64::new(0) }
        }
        /// The reader's arrive WITHOUT the fence: its loads are IN LINE — the
        /// bookkeeping records "in line" (pending), NOT done (the model's law).
        fn arrive_no_fence(&self, reader_bit: u64) {
            self.in_line.fetch_or(reader_bit, Ordering::Relaxed);
        }
        /// The reader's arrive WITH the proxy fence: in-line becomes done.
        fn arrive_with_fence(&self, reader_bit: u64) {
            self.in_line.fetch_or(reader_bit, Ordering::Relaxed);
            self.done.fetch_or(reader_bit, Ordering::Release); // the fence completes them
        }
        /// The TMA model refills: it does NOT join the line — it consults DONE only.
        fn tma_may_overwrite(&self, reader_bit: u64) -> bool {
            self.done.load(Ordering::Acquire) & reader_bit == 0
        }
    }

    #[test]
    fn k1_fence_before_arrive_means_done_non_joining_producer_safe() {
        let m = RingModel::new();
        m.arrive_with_fence(1);
        // the fence completed the reader's in-line loads before the arrive:
        assert!(!m.tma_may_overwrite(1), "fenced arrive => done => the TMA waits");
    }

    #[test]
    fn k1_tamper_eliding_the_fence_reproduces_the_overtake() {
        // the tamper arm (load-bearing): the un-fenced arrive leaves the loads pending
        let m = RingModel::new();
        m.arrive_no_fence(1);
        assert!(m.tma_may_overwrite(1), "un-fenced arrive => in line only => the TMA overwrites");
        assert!(m.in_line.load(Ordering::Relaxed) & 1 == 1, "the arrive did record in-line");
    }

    // ---- K2: the scope-inclusion lattice ----
    // The model: a release/acquire PAIR orders only when EACH side's scope includes
    // the other thread. `.cta` includes only the arriving block; `.gpu` includes all.
    fn scopes_order(release_scope: &str, acquire_scope: &str, same_block: bool) -> bool {
        match (release_scope, acquire_scope) {
            ("gpu", "gpu") => true,
            ("cluster", "cluster") => true, // same cluster modelled as included
            ("cta", "cta") => same_block,
            _ => false,
        }
    }

    #[test]
    fn k2_cross_block_cta_scope_orders_nothing_gpu_scope_orders() {
        // the 96% stale-flag shape: cross-block hand-off with .cta at either end
        assert!(!scopes_order("cta", "cta", false), "cross-block cta/cta orders nothing");
        assert!(!scopes_order("cta", "gpu", false), "mismatched scopes never order");
        assert!(scopes_order("gpu", "gpu", false), "gpu/gpu includes the other SM");
        assert!(scopes_order("cluster", "cluster", false), "cluster/cluster includes the peer block");
        assert!(scopes_order("cta", "cta", true), "same-block cta/cta is included");
    }

    // ---- K3: the carrier model ----
    // The model: the copy's signal carries EXACTLY the copy's writes (the copy's
    // input ordering: whatever the issuer fenced before the copy request); the
    // issuer's earlier generic writes ride only if fenced pre-request.
    struct CopySignal {
        carried: Vec<&'static str>, // the writes the signal carries
    }

    impl CopySignal {
        fn issuer_write(&mut self, what: &'static str, fenced_before_copy: bool) {
            if fenced_before_copy {
                self.carried.push(what); // the fence lands the write in the copy's input ordering
            }
            // un-fenced: the write is NOT in the copy's causal set — dropped here
        }
        fn waiter_sees(&self, what: &str) -> bool {
            self.carried.contains(&what)
        }
    }

    #[test]
    fn k3_signal_carries_the_copy_and_fenced_issuer_writes_only() {
        let mut s = CopySignal { carried: vec!["the-copied-bytes"] };
        s.issuer_write("earlier-x", false); // no fence before the copy request
        assert!(!s.waiter_sees("earlier-x"), "the un-fenced earlier write is NOT carried");
        s.issuer_write("fenced-y", true);
        assert!(s.waiter_sees("fenced-y"), "the fenced write rides the copy's input ordering");
        assert!(s.waiter_sees("the-copied-bytes"), "the copy's own writes always carried");
    }

    // ---- M1: the delay-control arm ----
    #[test]
    fn m1_equal_delay_without_order_does_not_reproduce_the_fix() {
        // the attribution atom: the control spins the fence's own duration with NO
        // ordering semantics; the model: an ordering fence sets a flag a plain
        // delay cannot — the delay alone never produces the fix.
        let mut order_fixed = false;
        let mut delay_only_fixed = false;
        fence_arm(&mut order_fixed);
        delay_arm(&mut delay_only_fixed);
        assert!(order_fixed, "the fence arm fixes (order semantics)");
        assert!(!delay_only_fixed, "the equal-duration delay alone does NOT fix (no order semantics)");
    }

    fn fence_arm(fixed: &mut bool) {
        // the model's fence: the Release publishes the write AND refreshes the
        // reader's stale L1 line (the ordering semantics the delay lacks)
        static DATA: AtomicU32 = AtomicU32::new(0);
        static FLAG: AtomicU32 = AtomicU32::new(0);
        static L1: AtomicU32 = AtomicU32::new(3);
        DATA.store(7, Ordering::Relaxed);
        FLAG.store(1, Ordering::Release); // the ordering arm invalidates the line
        L1.store(7, Ordering::Relaxed);   // the modelled line refresh, fence-caused
        *fixed = FLAG.load(Ordering::Acquire) == 1 && L1.load(Ordering::Acquire) == 7;
    }

    fn delay_arm(fixed: &mut bool) {
        // the control: the same DURATION (a spin), zero ordering semantics — and the
        // reader reads through its "L1" (the stale cached copy, modelled as a shadow
        // the delay cannot invalidate; only an ordering arm can refresh it).
        static DATA: AtomicU32 = AtomicU32::new(0);
        static FLAG: AtomicU32 = AtomicU32::new(0);
        static L1: AtomicU32 = AtomicU32::new(3); // the reader's cached old value
        DATA.store(7, Ordering::Relaxed);
        let mut sink = 0u64;
        for _ in 0..64 { sink = sink.wrapping_add(1); } // the delay, no order
        std::hint::black_box(sink);
        FLAG.store(1, Ordering::Relaxed);
        let saw_flag = FLAG.load(Ordering::Relaxed) == 1;
        let data = L1.load(Ordering::Relaxed); // the L1 line: STILL the old value
        *fixed = saw_flag && data == 7;
        // the modelled staleness: the delay cannot refresh the L1 — data reads 3.
    }
}
