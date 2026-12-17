//! Batch 548. Original host policy model based on the public oxil observations
//! in Plan 542 T5. Capacity is represented by independently available slots
//! and bytes after existing reservations. Execution scratch is budgeted apart.
//! Run with rustc --edition 2024 --test, both with and without -O.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Reuse,
    Normal,
    Temporary,
    Spare,
}

#[derive(Clone, Copy)]
struct Pool {
    longest: usize,
    slots_left: usize,
    bytes_left: usize,
}

fn route(pool: Pool, reuse: bool, media: bool, length: usize, estimate: usize) -> Route {
    if reuse {
        return Route::Reuse;
    }
    if length > 2048 || pool.longest < 2048 || length > pool.longest / 2 {
        return Route::Normal;
    }
    if media && pool.slots_left > 0 && estimate <= pool.bytes_left {
        Route::Spare
    } else {
        Route::Temporary
    }
}

const OPEN: Pool = Pool {
    longest: 4096,
    slots_left: 1,
    bytes_left: 16,
};

#[test]
fn independent_inclusive_boundaries() {
    for (incoming, longest, expected) in [
        (2048, 4096, Route::Temporary),
        (2049, 8192, Route::Normal),
        (1024, 2048, Route::Temporary),
        (1, 2047, Route::Normal),
        (1025, 2049, Route::Normal),
        (1025, 2050, Route::Temporary),
        (32, 0, Route::Normal),
        (usize::MAX, usize::MAX, Route::Normal),
    ] {
        let pool = Pool { longest, ..OPEN };
        assert_eq!(route(pool, false, false, incoming, 1), expected);
    }
}

#[test]
fn no_change_to_reuse_or_non_ephemeral_misses() {
    for media in [false, true] {
        for len in [16, 2048, 8192] {
            assert_eq!(route(OPEN, true, media, len, 256), Route::Reuse);
        }
        assert_eq!(route(OPEN, false, media, 8192, 256), Route::Normal);
    }
}

#[test]
fn free_slot_can_still_cost_a_resident() {
    // Model the two decisions at the pin. Media reaches the victim loop
    // whenever a slot is available. That loop also checks the byte budget.
    let required = 17;
    let reaches_eviction = OPEN.slots_left > 0;
    let would_displace = reaches_eviction && required > OPEN.bytes_left;
    assert!(would_displace);
    assert_eq!(route(OPEN, false, true, 128, required), Route::Temporary);
    assert_eq!(route(OPEN, false, true, 128, 16), Route::Spare);
}

#[test]
fn temporary_work_leaves_capacity_and_residents_untouched() {
    for slots_left in 0..=2 {
        for bytes_left in 0..=32 {
            for media in [false, true] {
                let mut pool = Pool {
                    slots_left,
                    bytes_left,
                    ..OPEN
                };
                let mut residents = vec![101, 102];
                let decision = route(pool, false, media, 128, 16);
                match decision {
                    Route::Temporary => {}
                    Route::Spare => {
                        pool.slots_left -= 1;
                        pool.bytes_left -= 16;
                        residents.push(103);
                    }
                    _ => panic!("ephemeral miss entered normal replacement"),
                }
                assert_eq!(&residents[..2], &[101, 102]);
                let kept = usize::from(media && slots_left != 0 && bytes_left >= 16);
                assert_eq!(residents.len(), 2 + kept);
                assert_eq!(pool.slots_left, slots_left - kept);
                assert_eq!(pool.bytes_left, bytes_left - 16 * kept);
            }
        }
    }
}
