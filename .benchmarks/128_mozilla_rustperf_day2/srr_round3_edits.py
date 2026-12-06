#!/usr/bin/env python3
"""Round-3 review-response edits (sylvestre review 6210166068) for mozilla/sccache PR #3025.

Every replacement asserts EXACTLY ONE match before anything is written, so a
drifted anchor fails loud instead of silently skipping. Run from the clone root:

    python3 <this script> A|C|D
"""
import sys
from pathlib import Path


def replace_once(rel: str, old: str, new: str) -> None:
    path = Path(rel)
    text = path.read_text(encoding="utf-8")
    count = text.count(old)
    if count != 1:
        sys.exit(f"REFUSED {rel}: expected exactly 1 match, found {count}:\n{old}")
    path.write_text(text.replace(old, new), encoding="utf-8")
    print(f"ok  {rel}")


# One step per commit, so each commit is gated on its own.
STEP = sys.argv[1] if len(sys.argv) > 1 else ""

if STEP == "A":
    # The shared helper: the production arm and the test both go through it,
    # so nothing is copied. The standalone doc says when standalone is used.
    replace_once(
        "src/cache/backend_backoff.rs",
        """            budget: TimeBudget::CallerOwned,
            #[cfg(test)]
            timeout_override: None,
        })
    }

    /// Wrap a standalone (single) cache backend. The wrapper applies the
    /// full read timeout itself. (Without a remote cache feature there is
    /// no standalone backend; the wrapper then wraps chain levels only.)
""",
        """            budget: TimeBudget::CallerOwned,
            #[cfg(test)]
            timeout_override: None,
        })
    }

    /// Wrap every level of a chain, so each one carries its own gate.
    /// Wrapping the chain as a whole would leave the levels ungated: the
    /// chain reports a level that outlasted its share as an ordinary
    /// error, which the wrapper would count as an answer.
    pub(crate) fn gated_levels(levels: Vec<Arc<dyn Storage>>) -> Vec<Arc<dyn Storage>> {
        levels.into_iter().map(Self::chain_level).collect()
    }

    /// Wrap a standalone (single) cache backend, one configured without a
    /// fallback level. The wrapper applies the full read timeout itself.
    /// (Without a remote cache feature there is no standalone backend; the
    /// wrapper then wraps chain levels only.)
""",
    )

    # cache.rs: each level gated, ONE comment, no jargon, no em dash.
    replace_once(
        "src/cache/cache.rs",
        """        let storage = build_single_cache(cache_type, &config.basedirs, config.skip_cache_check)?;
        // A standalone backend bounds its own reads and carries the per-level
        // backoff gate (the degenerate one-level chain). The GCS fallback, if
        // one is configured, becomes a second level of its own — and a
        // two-level chain wraps both levels, so the gate still rides.
        if let Some(fallback) =
            gcs_fallback_storage(cache_type, &config.basedirs, config.skip_cache_check)?
        {
            debug!("Adding the gcs fallback as a second cache level");
            return Ok(crate::cache::backend_backoff::BackoffStorage::chain_level(
                Arc::new(MultiLevelStorage::new(vec![storage, fallback])),
            ));
        }
        // A standalone backend bounds its own reads and carries the per-level
        // backoff gate (the degenerate one-level chain).
        return Ok(crate::cache::backend_backoff::BackoffStorage::standalone(
            storage,
        ));
""",
        """        let storage = build_single_cache(cache_type, &config.basedirs, config.skip_cache_check)?;
        // A backend's reads are bounded and gated wherever it is used: each
        // level of the fallback pair carries its own gate, and a backend on
        // its own is wrapped as a single level.
        if let Some(fallback) =
            gcs_fallback_storage(cache_type, &config.basedirs, config.skip_cache_check)?
        {
            debug!("Adding the gcs fallback as a second cache level");
            let levels = crate::cache::backend_backoff::BackoffStorage::gated_levels(vec![
                storage, fallback,
            ]);
            return Ok(Arc::new(MultiLevelStorage::new(levels)));
        }
        return Ok(crate::cache::backend_backoff::BackoffStorage::standalone(
            storage,
        ));
""",
    )

    # multilevel.rs: drop the comment that contradicted the code under it.
    replace_once(
        "src/cache/multilevel.rs",
        """                trace!("Added cache level: {}", level_name);
                // The fallback bucket is a read-only second level. It is NOT
                // individually gated: its levels share the gate through the
                // chain wrapper the same way the paired single-cache form does
                // (gate on the chain, never on an unprefixed tail level).
                if let Some(fallback) =
""",
        """                trace!("Added cache level: {}", level_name);
                if let Some(fallback) =
""",
    )

# ---------------------------------------------------------------- Commit C
elif STEP == "C":
    # compiler.rs: the two identical arms merged with `||`, like server.rs.
    # The arm binds `duration` like its neighbours and logs the error, so the
    # two cases stay distinct in the log.
    replace_once(
        "src/compiler/compiler.rs",
        """            (Ok(Err(err)), _) if err.is::<crate::cache::backend_backoff::LevelSkipped>() => {
                debug!(
                    "[{}]: Cache read skipped (backend backoff) in {}",
                    out_pretty,
                    fmt_duration_as_secs(&start.elapsed())
                );
                Ok(CacheLookupResult::Miss(MissType::TimedOut))
            }
            (Ok(Err(err)), _) if err.is::<crate::cache::backend_backoff::LevelTimedOut>() => {
                debug!(
                    "[{}]: Cache read timed out (backend backoff) in {}",
                    out_pretty,
                    fmt_duration_as_secs(&start.elapsed())
                );
                Ok(CacheLookupResult::Miss(MissType::TimedOut))
            }
""",
        """            (Ok(Err(err)), duration)
                if err.is::<crate::cache::backend_backoff::LevelSkipped>()
                    || err.is::<crate::cache::backend_backoff::LevelTimedOut>() =>
            {
                debug!(
                    "[{}]: Cache read skipped or timed out ({:#}) in {}",
                    out_pretty,
                    err,
                    fmt_duration_as_secs(&duration)
                );
                Ok(CacheLookupResult::Miss(MissType::TimedOut))
            }
""",
    )

# ---------------------------------------------------------------- Commit D
elif STEP == "D":
    # The flagged test: renamed to what it proves, every level 30 ms, the
    # messages and the trailing comment follow the body.
    replace_once(
        "src/cache/multilevel_test.rs",
        """#[test]
fn a_fully_stalled_chain_probes_every_level_once_and_misses() {
    // Chain smoke over the wrapped levels: every level is probed in
    // order and the lookup reports a miss.
""",
        """#[test]
fn every_level_of_a_chain_is_read_once_per_lookup() {
    // Over the wrapped levels: every level is read in order, none times
    // out, and the lookup reports a miss.
""",
    )
    replace_once(
        "src/cache/multilevel_test.rs",
        """    let l2 = SlowMissingLevel::new(Duration::from_secs(5));

    let threshold = 3;
""",
        """    let l2 = SlowMissingLevel::new(Duration::from_millis(30));

    let threshold = 3;
""",
    )
    replace_once(
        "src/cache/multilevel_test.rs",
        """            _ => panic!("a fully-stalled chain reports a miss"),
""",
        """            _ => panic!("a chain of missing levels reports a miss"),
""",
    )
    replace_once(
        "src/cache/multilevel_test.rs",
        """        "L1 probed once - a stalled L0 would have starved it"
    );
    assert_eq!(l2.reads(), 1, "L2 probed once");
""",
        """        "L1 read once"
    );
    assert_eq!(l2.reads(), 1, "L2 read once");
""",
    )
    replace_once(
        "src/cache/multilevel_test.rs",
        """    assert!(
        wall >= Duration::from_millis(60),
        "the two fast levels paid their reads: {:?}",
        wall
    );

    // The shares are ≥ 20 s, so the 5 s stall fits inside L2's share:
    // no timeout fires; the smoke proves the probe contract only.
    let stats = storage.stats();
    assert_eq!(stats.0[2].timeouts, 0);
""",
        """    assert!(
        wall >= Duration::from_millis(60),
        "every level paid its read: {:?}",
        wall
    );

    // Each share is far longer than a read, so no level times out.
    let stats = storage.stats();
    assert_eq!(stats.0[2].timeouts, 0);
""",
    )

    # The other three 5 s stalls: each read is cut at its 50 ms share, so a
    # 500 ms stall is ten times the share and costs nothing in wall time.
    replace_once(
        "src/cache/multilevel_test.rs",
        """    // L0 stalls past its share on get and get_raw; L1 answers.
    let l0 = SlowMissingLevel::new(Duration::from_secs(5));
""",
        """    // L0 stalls past its share on get and get_raw; L1 answers.
    let l0 = SlowMissingLevel::new(Duration::from_millis(500));
""",
    )
    replace_once(
        "src/cache/multilevel_test.rs",
        """            build_trip(SlowMissingLevel::new(Duration::from_secs(5))),
""",
        """            build_trip(SlowMissingLevel::new(Duration::from_millis(500))),
""",
    )
    replace_once(
        "src/cache/multilevel_test.rs",
        """    // so L0 gets a 50 ms share and its 5 s stall cannot fit inside it.
    let l0 = SlowMissingLevel::new(Duration::from_secs(5));
""",
        """    // so L0 gets a 50 ms share and its 500 ms stall cannot fit inside it.
    let l0 = SlowMissingLevel::new(Duration::from_millis(500));
""",
    )

    # Non-ASCII glyphs on our added lines. The state table stays (it is a
    # binding condition from the first review round); only the glyphs go.
    replace_once(
        "src/cache/backend_backoff.rs",
        """    /// | `None`             | –                       | admit as a plain read |
    /// | `Some(t)`, running | –                       | refuse |
""",
        """    /// | `None`             | n/a                     | admit as a plain read |
    /// | `Some(t)`, running | n/a                     | refuse |
""",
    )

else:
    sys.exit("usage: srr_round3_edits.py A|C|D")
