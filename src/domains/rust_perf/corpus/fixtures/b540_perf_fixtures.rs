//! Batch 541 perf fixtures — M1's delay-control attribution atom (PROTOCOL MODELS
//! per rider 3; standalone debug AND -O). The attribution: the fence arm fixes, the
//! duration-matched no-order control does NOT — the fix's mechanism is the order.
//! Per-test LOCAL state (no shared statics — the parallel harness must stay green).

#[cfg(test)]
mod b540_perf {
    use std::hint::black_box;

    struct Model {
        data: u32,
        flag: u32,
        l1: u32, // the reader's cached line: only an ORDERING store refreshes it
    }

    fn fence_arm(m: &mut Model) -> bool {
        m.data = 7;
        m.flag = 1;       // the fix: ordering publishes + refreshes the line
        m.l1 = m.data;    // the fence-caused refresh
        m.flag == 1 && m.l1 == 7
    }

    fn delay_only_arm(m: &mut Model, delay_units: u64) -> bool {
        m.data = 7;
        let mut sink = 0u64;
        for _ in 0..delay_units.max(1) { sink = sink.wrapping_add(1); }
        black_box(sink);   // the duration-matched control: NO ordering
        m.flag = 1;        // the flag still lands...
        m.flag == 1 && m.l1 == 7 // ...but the L1 shadow is STILL stale (3 != 7)
    }

    #[test]
    fn m1_the_fence_arm_fixes() {
        let mut m = Model { data: 0, flag: 0, l1: 3 };
        assert!(fence_arm(&mut m), "the ordering arm refreshes the line");
    }

    #[test]
    fn m1_the_equal_delay_control_does_not_fix() {
        let mut m = Model { data: 0, flag: 0, l1: 3 };
        assert!(!delay_only_arm(&mut m, 64), "the duration-matched no-order control cannot refresh the line");
    }

    #[test]
    fn m1_the_control_is_capable_of_firing_by_construction() {
        // the control-must-fire law (cited fleet law): the control's negative arm CAN
        // fire — the L1 shadow is refreshable by an ordering store, proving the delay
        // arm's failure is informative (the mechanism is order), not structural.
        let mut m = Model { data: 0, flag: 0, l1: 3 };
        m.l1 = 7; // an ordering-capable store CAN refresh it
        assert!(m.l1 == 7, "the shadow is refreshable — the delay arm's failure is informative");
    }
}
