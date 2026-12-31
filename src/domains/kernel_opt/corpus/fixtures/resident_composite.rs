//! Transfer case for pipeline-layer-boundary-device-handle and
//! split-decay-outputs-eliminate-readback. Seal Tactics benchmark 053,
//! riir-retro 8eb990c. Run rustc --edition 2021 --test on this file.
//!
//! A GPU consumer can bind a resolved texture directly if it shares the
//! producer's device and submission order. Host capture remains a separate
//! consumer. Feedback is valid across frames only in the same coordinate
//! window and deal. A recycled texture address cannot establish either.
//! This checks the routing decision only. Browser FPS belongs to the consumer.

#[derive(Clone, Copy, PartialEq, Eq)]
struct Window {
    deal: u64,
    origin: [i32; 2],
    cells: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Packet {
    window: Window,
    tick: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum Work {
    Cpu,
    Bind,
    Solve { inject_previous: bool },
}

fn route(previous: Option<Packet>, next: Packet, ordered_device_consumer: bool) -> Work {
    if !ordered_device_consumer {
        return Work::Cpu;
    }
    match previous {
        Some(old) if old == next => Work::Bind,
        Some(old) if old.window == next.window && old.tick < next.tick => Work::Solve {
            inject_previous: true,
        },
        _ => Work::Solve {
            inject_previous: false,
        },
    }
}

#[test]
fn same_handle_does_not_imply_same_feedback() {
    let window = Window {
        deal: 7,
        origin: [0, 0],
        cells: 32,
    };
    let p = Packet { window, tick: 10 };
    let cold = Work::Solve {
        inject_previous: false,
    };
    assert_eq!(route(None, p, true), cold);
    assert_eq!(route(Some(p), p, true), Work::Bind);
    assert_eq!(route(Some(p), p, false), Work::Cpu);
    assert_eq!(
        route(Some(p), Packet { tick: 11, ..p }, true),
        Work::Solve {
            inject_previous: true
        }
    );
    assert_eq!(route(Some(p), Packet { tick: 9, ..p }, true), cold);
    for changed in [
        Window { deal: 8, ..window },
        Window {
            cells: 64,
            ..window
        },
        Window {
            origin: [-1, 0],
            ..window
        },
    ] {
        assert_eq!(
            route(
                Some(p),
                Packet {
                    window: changed,
                    ..p
                },
                true
            ),
            cold
        );
    }
}
