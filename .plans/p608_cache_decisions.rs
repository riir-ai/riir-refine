// Plan 608. Independent, deterministic decision probes. No copied code or latency claims.
use std::sync::{Mutex, TryLockError};

#[test]
fn peer_wins_between_planning_and_execution() {
    let mut replay = Some("completed by peer");
    let planned_dirty = true;
    let fresh_under_lock = true;
    if planned_dirty && !fresh_under_lock {
        replay.take();
    }
    assert_eq!(replay, Some("completed by peer"));
    // The unconditional planning-time invalidation loses a replayable result.
    let mut early = replay;
    if planned_dirty {
        early.take();
    }
    assert!(early.is_none());
}

#[test]
fn only_real_producers_owe_run_records() {
    for overridden in [false, true] {
        for record in [false, true] {
            for config_changed in [false, true] {
                let dirty = config_changed || (!overridden && !record);
                let expected = match (config_changed, overridden) {
                    (true, _) => true,
                    (false, true) => false,
                    (false, false) => !record,
                };
                assert_eq!(dirty, expected);
            }
        }
    }
}

#[test]
fn conflicting_claims_do_not_wait_or_overwrite() {
    let first = Mutex::new(Some(11u32));
    let second = Mutex::new(Some(22u32));
    let guard_a = first.lock().unwrap();
    let guard_b = second.lock().unwrap();
    // Each builder still owns its first output. Blocking on the second forms a cycle.
    assert!(matches!(second.try_lock(), Err(TryLockError::WouldBlock)));
    assert!(matches!(first.try_lock(), Err(TryLockError::WouldBlock)));
    assert_eq!((*guard_a, *guard_b), (Some(11), Some(22)));
    drop(guard_a);
    let acquired = first.try_lock().unwrap();
    // A successful claim does not establish compatibility.
    assert_ne!(*acquired, Some(22));
}

#[test]
fn install_identity_requires_stability_and_path_independence() {
    let share = |debug_paths: bool, before: Option<u32>, after: Option<u32>| {
        before.filter(|_| !debug_paths && before == after)
    };
    assert_eq!(share(false, Some(3), Some(3)), Some(3));
    assert_eq!(share(true, Some(3), Some(3)), None);
    assert_eq!(share(false, None, None), None);
    assert_eq!(share(false, Some(3), Some(4)), None);
}
