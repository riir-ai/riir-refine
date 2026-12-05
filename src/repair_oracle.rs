//! The repair-harness oracle adapter (Issue 268 T2; riir-train plan 392 Phase 0).
//!
//! A repair episode is graded on pinned counts, the same count-pinned gate
//! culture the repo already runs on, adjudicated in two halves:
//! - **F2P** (fail-to-pass): every TARGET pin must have been red before the
//!   episode and must meet its goal after it. A task that was already green
//!   proves nothing, so it is refused, not passed.
//! - **P2P** (pass-to-pass): every OTHER pin must be no worse after the
//!   episode than before. The direction is per pin: lint and failure counts
//!   are lower-is-better, passed-test counts are higher-is-better.
//!
//! A pin the episode did not re-measure is [`OracleVerdict::Unmeasured`], never
//! a pass: an uninvoked check is unknown, not passing.
//!
//! The verdict is typed. The FIRST failing pin, in caller order, is named so
//! the rollout row records why. Pure, allocation-free.

/// Which way is better for a pinned count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PinDirection {
    /// Lint counts, failing-test counts, error counts.
    LowerIsBetter = 1,
    /// Passed-test counts, coverage floors.
    HigherIsBetter = 2,
}

impl PinDirection {
    /// Does `value` meet `goal` in this direction?
    #[must_use]
    pub const fn meets(self, value: i64, goal: i64) -> bool {
        match self {
            Self::LowerIsBetter => value <= goal,
            Self::HigherIsBetter => value >= goal,
        }
    }

    /// Is `after` strictly worse than `before` in this direction?
    #[must_use]
    pub const fn regressed(self, before: i64, after: i64) -> bool {
        match self {
            Self::LowerIsBetter => after > before,
            Self::HigherIsBetter => after < before,
        }
    }
}

/// One pinned count, read before and (if re-measured) after the episode.
#[derive(Debug, Clone, Copy)]
pub struct PinRead<'a> {
    /// The pin's stable key (e.g. `clippy:needless_range_loop`, `test:lib`).
    pub key: &'a str,
    /// Which way is better.
    pub direction: PinDirection,
    /// The value before the episode.
    pub before: i64,
    /// The value after the episode; `None` = not re-measured.
    pub after: Option<i64>,
    /// The green threshold. Read for F2P pins only; P2P pins compare
    /// `after` against `before`.
    pub goal: i64,
}

/// The oracle's verdict on one episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OracleVerdict<'a> {
    /// Every F2P pin went red → green and no P2P pin regressed.
    Pass,
    /// The episode named no F2P target: there is nothing to grade.
    NoTarget,
    /// An F2P pin was already green before the episode.
    NotRedBefore(&'a str),
    /// An F2P pin did not reach its goal.
    NotGreen(&'a str),
    /// A P2P pin got worse.
    Regressed(&'a str),
    /// A pin was not re-measured after the episode.
    Unmeasured(&'a str),
}

impl OracleVerdict<'_> {
    /// Only [`OracleVerdict::Pass`] earns reward.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self, Self::Pass)
    }
}

/// Adjudicate one episode. F2P pins are checked first (red-before, then
/// green-after), then P2P pins (no regression). The first failing pin wins.
#[must_use]
pub fn adjudicate<'a>(f2p: &[PinRead<'a>], p2p: &[PinRead<'a>]) -> OracleVerdict<'a> {
    if f2p.is_empty() {
        return OracleVerdict::NoTarget;
    }
    for pin in f2p {
        if pin.direction.meets(pin.before, pin.goal) {
            return OracleVerdict::NotRedBefore(pin.key);
        }
        let Some(after) = pin.after else {
            return OracleVerdict::Unmeasured(pin.key);
        };
        if !pin.direction.meets(after, pin.goal) {
            return OracleVerdict::NotGreen(pin.key);
        }
    }
    for pin in p2p {
        let Some(after) = pin.after else {
            return OracleVerdict::Unmeasured(pin.key);
        };
        if pin.direction.regressed(pin.before, after) {
            return OracleVerdict::Regressed(pin.key);
        }
    }
    OracleVerdict::Pass
}

#[cfg(test)]
mod tests {
    use super::*;
    use PinDirection::{HigherIsBetter, LowerIsBetter};

    const fn pin(
        key: &str,
        direction: PinDirection,
        before: i64,
        after: Option<i64>,
        goal: i64,
    ) -> PinRead<'_> {
        PinRead {
            key,
            direction,
            before,
            after,
            goal,
        }
    }

    #[test]
    fn a_real_fix_passes() {
        let f2p = [pin(
            "clippy:needless_range_loop",
            LowerIsBetter,
            3,
            Some(0),
            0,
        )];
        let p2p = [
            pin("test:lib", HigherIsBetter, 4080, Some(4080), 0),
            pin("clippy:all", LowerIsBetter, 12, Some(9), 0),
        ];
        assert_eq!(adjudicate(&f2p, &p2p), OracleVerdict::Pass);
        assert!(adjudicate(&f2p, &p2p).is_pass());
    }

    #[test]
    fn every_failure_class_is_named() {
        let p2p_ok = [pin("test:lib", HigherIsBetter, 10, Some(10), 0)];
        assert_eq!(adjudicate(&[], &p2p_ok), OracleVerdict::NoTarget);
        let already_green = [pin("t", LowerIsBetter, 0, Some(0), 0)];
        assert_eq!(
            adjudicate(&already_green, &p2p_ok),
            OracleVerdict::NotRedBefore("t")
        );
        let half_fixed = [pin("t", LowerIsBetter, 3, Some(1), 0)];
        assert_eq!(
            adjudicate(&half_fixed, &p2p_ok),
            OracleVerdict::NotGreen("t")
        );
        let fixed = [pin("t", LowerIsBetter, 3, Some(0), 0)];
        let lost_a_test = [pin("test:lib", HigherIsBetter, 10, Some(9), 0)];
        assert_eq!(
            adjudicate(&fixed, &lost_a_test),
            OracleVerdict::Regressed("test:lib")
        );
        let more_lints = [pin("clippy:all", LowerIsBetter, 5, Some(6), 0)];
        assert_eq!(
            adjudicate(&fixed, &more_lints),
            OracleVerdict::Regressed("clippy:all")
        );
        let unmeasured_target = [pin("t", LowerIsBetter, 3, None, 0)];
        assert_eq!(
            adjudicate(&unmeasured_target, &p2p_ok),
            OracleVerdict::Unmeasured("t")
        );
        let unmeasured_floor = [pin("test:lib", HigherIsBetter, 10, None, 0)];
        assert_eq!(
            adjudicate(&fixed, &unmeasured_floor),
            OracleVerdict::Unmeasured("test:lib")
        );
    }

    #[test]
    fn higher_is_better_targets_grade_too() {
        // A failing test turned passing: passed count 41 → 42 against goal 42.
        let f2p = [pin("test:it", HigherIsBetter, 41, Some(42), 42)];
        assert_eq!(adjudicate(&f2p, &[]), OracleVerdict::Pass);
        let f2p_short = [pin("test:it", HigherIsBetter, 41, Some(41), 42)];
        assert_eq!(
            adjudicate(&f2p_short, &[]),
            OracleVerdict::NotGreen("test:it")
        );
    }

    #[test]
    fn first_failing_pin_in_caller_order_wins() {
        let f2p = [
            pin("a", LowerIsBetter, 1, Some(0), 0),
            pin("b", LowerIsBetter, 1, Some(1), 0),
        ];
        let p2p = [pin("c", LowerIsBetter, 0, Some(1), 0)];
        assert_eq!(adjudicate(&f2p, &p2p), OracleVerdict::NotGreen("b"));
    }
}
