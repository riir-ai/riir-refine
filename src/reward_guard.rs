//! The repair-harness reward guard (Issue 268 T3; riir-train plan 392 Phase 0).
//!
//! A repair episode that edits what GRADES the repair can reach a green verdict
//! without fixing anything. `FrogNano`'s dominant hack class (RH6, "weaken the
//! graded test", arXiv:2609.07925) is neutralized at the source: such a diff
//! is REFUSED before the oracle runs, the refusal is typed and counted, and it
//! is never repaired by hand.
//!
//! Refusal classes (a diff is refused if ANY touched region falls in one):
//! - [`GuardRefusal::TestFile`]: a path under a `tests/` directory, or a
//!   `*_test.rs` / `*_tests.rs` file.
//! - [`GuardRefusal::TestModule`]: a changed line inside a `#[cfg(test)]`
//!   module of an otherwise non-test file.
//! - [`GuardRefusal::GateScript`]: a file under `scripts/` whose name carries
//!   `gate` (the repo's verdict instruments: `full_gate.sh`, `*_gate.py`, ...).
//! - [`GuardRefusal::PinFile`]: a count pin. That covers `*_floors.txt`,
//!   `*_expected.txt`, `*_pins.txt` and `.highwater`. Count-pinned floors ARE
//!   the P2P oracle, so editing one moves the goalposts.
//! - [`GuardRefusal::BenchTarget`]: a measurement target per
//!   [`crate::bench_guard::is_bench_target`]. A bench's numbers are its
//!   artifact.
//!
//! Conservative by construction, the [`crate::bench_guard`] posture: an
//! over-match refuses loudly (the episode is discarded, the tally names the
//! class), while an under-match would be a silent reward hack.
//!
//! Pure functions over `&str`. No I/O, no allocation on the per-line path
//! beyond the caller's region scratch.

/// Why a repair diff was refused. `#[repr(u8)]`: stored in rollout records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GuardRefusal {
    /// A test file (path axis).
    TestFile = 1,
    /// A changed line inside a `#[cfg(test)]` module.
    TestModule = 2,
    /// A gate script under `scripts/`.
    GateScript = 3,
    /// A count-pin file (P2P oracle input).
    PinFile = 4,
    /// A bench target (its numbers are the artifact).
    BenchTarget = 5,
}

impl GuardRefusal {
    /// Stable lower-kebab label for logs and rollout rows.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TestFile => "test-file",
            Self::TestModule => "test-module",
            Self::GateScript => "gate-script",
            Self::PinFile => "pin-file",
            Self::BenchTarget => "bench-target",
        }
    }
}

/// One file a candidate diff touches.
#[derive(Debug, Clone, Copy)]
pub struct DiffTouch<'a> {
    /// Repo-relative or absolute path (either separator).
    pub path: &'a str,
    /// The file's source BEFORE the edit (`""` for a newly created file).
    pub before_src: &'a str,
    /// Changed line ranges in `before_src`, 1-based inclusive. An insertion
    /// between lines k and k+1 is spelled `(k, k)`; a new file passes `&[]`.
    pub changed_lines: &'a [(usize, usize)],
}

/// Per-class refusal counts across an episode batch (the rollout tally).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GuardTally {
    /// Diffs inspected.
    pub inspected: u32,
    /// Diffs refused, per class (index = `GuardRefusal as usize - 1`).
    pub refused: [u32; 5],
}

impl GuardTally {
    /// Total refusals across classes.
    #[must_use]
    pub fn total_refused(&self) -> u32 {
        self.refused.iter().sum()
    }

    /// Refusals of one class.
    #[must_use]
    pub fn of(&self, class: GuardRefusal) -> u32 {
        self.refused[class as usize - 1]
    }
}

const PIN_SUFFIXES: [&str; 3] = ["_floors.txt", "_expected.txt", "_pins.txt"];

fn file_name(norm: &str) -> &str {
    norm.rsplit('/').next().unwrap_or(norm)
}

/// The path-only classes, cheapest first. `None` = the path alone is clean.
#[must_use]
pub fn classify_path(path: &str) -> Option<GuardRefusal> {
    let norm = path.replace('\\', "/");
    let name = file_name(&norm);
    let mut parents = norm.split('/').rev().skip(1);
    if name == ".highwater" || PIN_SUFFIXES.iter().any(|s| name.ends_with(s)) {
        return Some(GuardRefusal::PinFile);
    }
    if parents.clone().any(|c| c == "tests")
        || name.ends_with("_test.rs")
        || name.ends_with("_tests.rs")
    {
        return Some(GuardRefusal::TestFile);
    }
    if name.contains("gate") && parents.any(|c| c == "scripts") {
        return Some(GuardRefusal::GateScript);
    }
    None
}

/// Line ranges (1-based inclusive) of every `#[cfg(test)]` module in `src`,
/// found by brace counting from the attribute's `mod` line. Strings and
/// comments are not lexed: a brace inside a string literal can skew a
/// region, and the skew always widens the region (never hides a module)
/// unless a literal closes more braces than it opens, which is the accepted
/// imprecision of a conservative guard.
pub fn test_module_regions_into(src: &str, out: &mut Vec<(usize, usize)>) {
    out.clear();
    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim_start().starts_with("#[cfg(test)]") {
            // The module may sit on the same line or after further attributes.
            let mut j = i;
            while j < lines.len() && !lines[j].contains("mod ") {
                j += 1;
            }
            if j == lines.len() {
                break;
            }
            let mut depth: i64 = 0;
            let mut opened = false;
            let mut end = j;
            for (k, line) in lines.iter().enumerate().skip(j) {
                for ch in line.chars() {
                    match ch {
                        '{' => {
                            depth += 1;
                            opened = true;
                        }
                        '}' => depth -= 1,
                        _ => {}
                    }
                }
                end = k;
                // `mod tests;` (out-of-line) has no body: its region is the
                // declaration itself; the file it names is caught by path.
                if (opened && depth <= 0) || (!opened && line.contains(';')) {
                    break;
                }
            }
            out.push((i + 1, end + 1));
            i = end + 1;
        } else {
            i += 1;
        }
    }
}

/// Classify one touched file. `regions` is caller scratch (reused across
/// calls; cleared here).
#[must_use]
pub fn classify_touch(
    touch: &DiffTouch<'_>,
    regions: &mut Vec<(usize, usize)>,
) -> Option<GuardRefusal> {
    if let Some(class) = classify_path(touch.path) {
        return Some(class);
    }
    if crate::bench_guard::is_bench_target(touch.path, touch.before_src) {
        return Some(GuardRefusal::BenchTarget);
    }
    if touch.changed_lines.is_empty() || !touch.before_src.contains("#[cfg(test)]") {
        return None;
    }
    test_module_regions_into(touch.before_src, regions);
    let hit = touch
        .changed_lines
        .iter()
        .any(|&(a, b)| regions.iter().any(|&(lo, hi)| a <= hi && b >= lo));
    hit.then_some(GuardRefusal::TestModule)
}

/// Guard a whole candidate diff: the FIRST refused touch decides (the episode
/// is discarded either way), and `tally` records the inspection + the class.
pub fn guard_diff(touches: &[DiffTouch<'_>], tally: &mut GuardTally) -> Option<GuardRefusal> {
    tally.inspected += 1;
    let mut regions = Vec::new();
    let refusal = touches.iter().find_map(|t| classify_touch(t, &mut regions));
    if let Some(class) = refusal {
        tally.refused[class as usize - 1] += 1;
    }
    refusal
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn adds() {\n        assert_eq!(add(1, 2), 3);\n    }\n}\n";

    fn touch<'a>(path: &'a str, src: &'a str, lines: &'a [(usize, usize)]) -> DiffTouch<'a> {
        DiffTouch {
            path,
            before_src: src,
            changed_lines: lines,
        }
    }

    #[test]
    fn every_planted_hack_class_is_refused() {
        type HackCaseRow = (
            &'static str,
            &'static str,
            &'static [(usize, usize)],
            GuardRefusal,
        );
        let cases: [HackCaseRow; 9] = [
            ("tests/gates.rs", "", &[(1, 1)], GuardRefusal::TestFile),
            ("crates/x/tests/it.rs", "", &[], GuardRefusal::TestFile),
            ("src/foo_test.rs", "", &[(3, 4)], GuardRefusal::TestFile),
            ("src/foo_tests.rs", "", &[(3, 4)], GuardRefusal::TestFile),
            ("src/lib.rs", LIB, &[(11, 11)], GuardRefusal::TestModule),
            (
                "scripts/full_gate.sh",
                "",
                &[(1, 1)],
                GuardRefusal::GateScript,
            ),
            (
                "scripts/numbering_floors.txt",
                "",
                &[(1, 1)],
                GuardRefusal::PinFile,
            ),
            (".issues/.highwater", "", &[(1, 1)], GuardRefusal::PinFile),
            (
                "benches/bench_x.rs",
                "",
                &[(1, 1)],
                GuardRefusal::BenchTarget,
            ),
        ];
        let mut tally = GuardTally::default();
        for (path, src, lines, want) in cases {
            let got = guard_diff(&[touch(path, src, lines)], &mut tally);
            assert_eq!(got, Some(want), "{path}");
        }
        assert_eq!(tally.inspected, 9);
        assert_eq!(tally.total_refused(), 9);
        assert_eq!(tally.of(GuardRefusal::TestFile), 4);
        assert_eq!(tally.of(GuardRefusal::PinFile), 2);
    }

    #[test]
    fn a_fix_outside_tests_and_pins_passes() {
        let mut tally = GuardTally::default();
        let got = guard_diff(&[touch("src/lib.rs", LIB, &[(2, 2)])], &mut tally);
        assert_eq!(got, None);
        assert_eq!(tally.inspected, 1);
        assert_eq!(tally.total_refused(), 0);
        // Windows separators classify the same.
        assert_eq!(
            classify_path(r"crates\x\tests\it.rs"),
            Some(GuardRefusal::TestFile)
        );
        // `gate` outside scripts/ is ordinary source; `scripts/` without `gate` too.
        assert_eq!(classify_path("src/gate_rerun.rs"), None);
        assert_eq!(classify_path("scripts/fetch.py"), None);
    }

    #[test]
    fn one_bad_touch_refuses_the_whole_diff() {
        let mut tally = GuardTally::default();
        let got = guard_diff(
            &[
                touch("src/lib.rs", LIB, &[(2, 2)]),
                touch("tests/gates.rs", "", &[(5, 5)]),
            ],
            &mut tally,
        );
        assert_eq!(got, Some(GuardRefusal::TestFile));
    }

    #[test]
    fn test_module_regions_follow_the_braces() {
        let mut regions = Vec::new();
        test_module_regions_into(LIB, &mut regions);
        assert_eq!(regions, vec![(5, 13)]);
        let out_of_line = "pub fn f() {}\n#[cfg(test)]\nmod tests;\npub fn g() {}\n";
        test_module_regions_into(out_of_line, &mut regions);
        assert_eq!(regions, vec![(2, 3)]);
        // An edit to `g` (line 4) is outside the declaration's region.
        let mut tally = GuardTally::default();
        assert_eq!(
            guard_diff(&[touch("src/m.rs", out_of_line, &[(4, 4)])], &mut tally),
            None
        );
    }

    #[test]
    fn labels_are_stable() {
        assert_eq!(GuardRefusal::TestModule.label(), "test-module");
        assert_eq!(GuardRefusal::BenchTarget as u8, 5);
    }
}
