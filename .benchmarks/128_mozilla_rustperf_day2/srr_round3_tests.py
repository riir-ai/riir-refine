#!/usr/bin/env python3
"""Round-3 test additions (sylvestre review 6210166068) for mozilla/sccache PR #3025.

Every insertion asserts its anchor appears EXACTLY ONCE. Run from the clone root:

    python3 <this script> A
"""
import sys
from pathlib import Path


def insert_before(rel: str, anchor: str, block: str) -> None:
    path = Path(rel)
    text = path.read_text(encoding="utf-8")
    count = text.count(anchor)
    if count != 1:
        sys.exit(f"REFUSED {rel}: expected exactly 1 anchor match, found {count}")
    path.write_text(text.replace(anchor, block + anchor), encoding="utf-8")
    print(f"ok  {rel}")


STEP = sys.argv[1] if len(sys.argv) > 1 else ""

if STEP == "A":
    # The behaviour test for the fallback pair. Both levels are wrapped the
    # way the single-cache arm wraps a backend and its fallback level
    # (gated_levels, the production helper), so the test drives the same
    # construction. The stalled level's own gate trips and skips it, the
    # healthy level keeps serving, and a timed-out lookup never resets the
    # gate. The gate's threshold and cooldown come from the environment, so
    # the test pins them the way upstream's env-dependent tests do.
    insert_before(
        "src/cache/multilevel_test.rs",
        """#[test]
fn local_hits_keep_serving_while_the_remote_level_is_in_cooldown() {
""",
        """#[test]
#[serial_test::serial(multilevel_env)]
fn each_level_of_a_gated_pair_carries_its_own_gate() {
    // A backend and its fallback level, each wrapped with its own gate the
    // way a configured pair is (gated_levels). The lookup deadline is
    // pinned to 100 ms, so the stalled first level is cut at its 50 ms
    // share on every lookup until its gate trips; the healthy second level
    // serves throughout.
    let runtime = RuntimeBuilder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let stalled = SlowMissingLevel::new(Duration::from_millis(500));
    let healthy = CountingLevel::new();
    healthy.put_entry("hit_key");

    temp_env::with_vars(
        [
            ("SCCACHE_BACKEND_BACKOFF_THRESHOLD", Some("3")),
            ("SCCACHE_BACKEND_BACKOFF_COOLDOWN_SECS", Some("60")),
        ],
        || {
            let storage = MultiLevelStorage::with_total_budget_override(
                crate::cache::backend_backoff::BackoffStorage::gated_levels(vec![
                    stalled.clone(),
                    healthy.clone(),
                ]),
                Duration::from_millis(100),
            );

            runtime.block_on(async {
                // Three lookups: the stalled level is cut at its share each
                // time, which is three timeouts, and the healthy level
                // answers every one.
                for _ in 0..3 {
                    match storage.get("hit_key").await.unwrap() {
                        Cache::Hit(_) => {}
                        _ => panic!("the healthy level must serve the hit"),
                    }
                }
                let stats = storage.stats();
                assert_eq!(stats.0[0].timeouts, 3, "each cut is one timeout");
                assert_eq!(
                    stats.0[0].misses, 0,
                    "a timeout is never counted as a miss"
                );
                assert_eq!(stats.0[1].hits, 3);
                assert_eq!(stalled.reads(), 3);

                // The third timeout reached the threshold, so the stalled
                // level's own gate is open: the next lookup skips it without
                // a read, and the healthy level still serves. A wrapped
                // chain-as-a-whole would have reset the gate on each of the
                // three timeouts and read the stalled level a fourth time.
                match storage.get("hit_key").await.unwrap() {
                    Cache::Hit(_) => {}
                    _ => panic!("the healthy level must keep serving"),
                }
                assert_eq!(stalled.reads(), 3, "the open gate skipped the stalled level");
                assert_eq!(healthy.reads(), 4);
                assert_eq!(storage.stats().0[0].timeouts, 3);
            });
        },
    );
}

""",
    )

else:
    sys.exit("usage: srr_round3_tests.py A")
