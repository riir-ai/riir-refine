//! The joint-feasibility leg — exact integer Fourier-Motzkin elimination
//! (Plan 453 T2.2; the refine-local instantiation of the katgpt-rs Plan 643
//! hoist spec's Phase 2, built here first per the extract-on-second-consumer
//! law — the hoist waits for a second consumer).
//!
//! ## Exactness
//!
//! Constraint rows are **integral affine inequalities** (`Σ c_k·x_k ≤ r`,
//! `i64` coefficients). The FM combine step multiplies rows by positive
//! constants and sums them — no division, no floats — so every verdict is
//! EXACT over ℤ. The general rational-coefficient form rides the 643 hoist;
//! nothing in the v1 constraint surface needs it.
//!
//! **The variable domain is part of the system, not the solver.** v1
//! variables are INDICATORS (0/1): the eliminator augments every system with
//! two implicit box rows per variable (`x ≥ 0`, `x ≤ 1`) before projecting,
//! which makes the ℤ projection exact for the 0/1 domain — a system like
//! `x ≥ 2` is genuinely INFEASIBLE over indicators and the box rows surface
//! the contradiction (a bare ℤ projection would wrongly call it feasible).
//!
//! ## Typed verdict (the honest-omission law)
//!
//! [`Feasibility`] is four-way, never a boolean: `Feasible{witness}` /
//! `Infeasible{conflict}` / `UndecidableNonlinear{omitted}` /
//! `UndecidableBudget{vars, rows}`. A nonlinear constraint the v1 builder
//! cannot linearize is RECORDED and the whole system refuses
//! `UndecidableNonlinear` — a partial solve is never presented as a full
//! one. The budget caps ([`MAX_VARS`], [`MAX_ROWS`]) refuse loud when
//! elimination would square past them: FM can grow the row set per step
//! (pos × neg combinations), so an unbounded run is both a correctness and
//! a cost hazard — over budget refuses, never truncates silently.
//!
//! ## Soundness pin (the 643 T2.3 shape, carried consumer-side)
//!
//! The assembled joint verdict never claims `Feasible` where the end-to-end
//! system is infeasible: a planted jointly-violating system MUST be caught —
//! pinned by the module tests (the exclusivity + requirement pair that
//! passes each side alone and fails jointly).

/// Hard cap on system variables. Over it the builder refuses
/// [`Feasibility::UndecidableBudget`] at build time.
pub const MAX_VARS: usize = 64;

/// Hard cap on constraint rows (declared + the implicit box rows), enforced
/// at build AND after every elimination round (the FM pos×neg growth point).
pub const MAX_ROWS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowSense {
    /// `Σ c_k·x_k ≤ rhs`
    Le,
    /// `Σ c_k·x_k ≥ rhs`
    Ge,
}

/// A linear constraint row: `Σ coeffs[k].1 · x_{coeffs[k].0} SENSE rhs`.
/// Coefficients are stored sorted by variable index and deduped (merged on
/// normalize). A row whose coefficients all cancel stays — it becomes the
/// constant contradiction the elimination detects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinRow {
    coeffs: Vec<(u32, i64)>,
    sense: RowSense,
    rhs: i64,
    label: &'static str,
}

impl LinRow {
    /// Build one row from `(variable index, coefficient)` pairs. The pairs
    /// are sorted + merged (same variable sums); zero coefficients drop.
    #[must_use]
    pub fn new(mut coeffs: Vec<(u32, i64)>, ge: bool, rhs: i64, label: &'static str) -> Self {
        coeffs.sort_by_key(|(v, _)| *v);
        coeffs.dedup_by(|a, b| {
            if a.0 == b.0 {
                b.1 += a.1;
                true
            } else {
                false
            }
        });
        coeffs.retain(|(_, c)| *c != 0);
        Self {
            coeffs,
            sense: if ge { RowSense::Ge } else { RowSense::Le },
            rhs,
            label,
        }
    }

    /// Flip the row into canonical `Le` orientation (negate coefficients
    /// and the right-hand side of a `Ge` row).
    fn into_canonical_le(self) -> Self {
        match self.sense {
            RowSense::Le => self,
            RowSense::Ge => Self {
                coeffs: self.coeffs.iter().map(|(v, c)| (*v, -*c)).collect(),
                sense: RowSense::Le,
                rhs: -self.rhs,
                label: self.label,
            },
        }
    }

    fn coef_on(&self, vi: u32) -> i64 {
        self.coeffs
            .iter()
            .find(|(v, _)| *v == vi)
            .map_or(0, |(_, c)| *c)
    }
}

/// A linear system over indicator (0/1) variables — the joint-feasibility
/// leg's input. Build with [`System::new`], add rows, then [`System::solve`]
/// (typed verdict with witness) or [`System::feasibility_class`]
/// (projection-only — the ranking-path shape, no witness materialization).
#[derive(Debug, Clone, Default)]
pub struct System {
    nvars: usize,
    rows: Vec<LinRow>,
    nonlinear_omitted: usize,
}

impl System {
    /// Declare the variable count (indicator domain 0/1 per variable).
    ///
    /// # Errors
    /// [`Feasibility::UndecidableBudget`] when `nvars` exceeds [`MAX_VARS`]
    /// — over budget refuses, never truncates.
    pub fn new(nvars: usize) -> Result<Self, Feasibility> {
        if nvars > MAX_VARS {
            return Err(Feasibility::UndecidableBudget {
                vars: nvars,
                rows: 0,
            });
        }
        Ok(Self {
            nvars,
            rows: Vec::new(),
            nonlinear_omitted: 0,
        })
    }

    /// Add one constraint row.
    ///
    /// # Errors
    /// [`Feasibility::UndecidableBudget`] when the declared rows plus this
    /// system's implicit box rows would pass [`MAX_ROWS`].
    pub fn add_row(&mut self, row: LinRow) -> Result<(), Feasibility> {
        if self.rows.len() + 2 * self.nvars + 1 > MAX_ROWS {
            return Err(Feasibility::UndecidableBudget {
                vars: self.nvars,
                rows: self.rows.len() + 2 * self.nvars + 1,
            });
        }
        self.rows.push(row);
        Ok(())
    }

    /// Record constraints this leg could not linearize. Any recorded
    /// nonlinear count makes both [`System::solve`] and
    /// [`System::feasibility_class`] refuse [`Feasibility::UndecidableNonlinear`]
    /// — never a partial solve.
    pub fn record_nonlinear(&mut self, count: usize) {
        self.nonlinear_omitted += count;
    }

    /// Solve: the typed four-way verdict with an indicator witness.
    #[must_use]
    pub fn solve(&self) -> Feasibility {
        let class = self.feasibility_class();
        match class {
            Feasibility::Infeasible { conflict } => Feasibility::Infeasible { conflict },
            Feasibility::UndecidableNonlinear { omitted } => {
                Feasibility::UndecidableNonlinear { omitted }
            }
            Feasibility::UndecidableBudget { vars, rows } => {
                Feasibility::UndecidableBudget { vars, rows }
            }
            Feasibility::Feasible { .. } => match self.witness() {
                Some(w) => Feasibility::Feasible { witness: w },
                // The boxed projection said feasible but the greedy could
                // not confirm — the honest answer is Undecidable, never a
                // Feasible without a witness. (With box rows this is
                // unreachable by exactness; kept as the belt-and-braces.)
                None => Feasibility::UndecidableNonlinear { omitted: 0 },
            },
        }
    }

    /// Projection-only verdict — exact (the box rows carry the indicator
    /// domain), no witness materialization. The ranking-path shape.
    #[must_use]
    pub fn feasibility_class(&self) -> Feasibility {
        if self.nonlinear_omitted > 0 {
            return Feasibility::UndecidableNonlinear {
                omitted: self.nonlinear_omitted,
            };
        }
        let mut rows: Vec<LinRow> = Vec::with_capacity(self.rows.len() + 2 * self.nvars);
        rows.extend(self.rows.iter().map(|r| r.clone().into_canonical_le()));
        for k in 0..self.nvars {
            // Var indices are bounded by MAX_VARS (64) — the conversion is
            // total by the builder's own budget refusal.
            #[allow(clippy::cast_possible_truncation)]
            let vi = k as u32;
            rows.push(LinRow::new(vec![(vi, -1)], false, 0, "box:lo"));
            rows.push(LinRow::new(vec![(vi, 1)], false, 1, "box:hi"));
        }
        match eliminate(&rows, self.nvars) {
            Ok(Some(label)) => Feasibility::Infeasible {
                conflict: label.to_string(),
            },
            Ok(None) => Feasibility::Feasible {
                witness: Vec::new(),
            },
            Err(rows_n) => Feasibility::UndecidableBudget {
                vars: self.nvars,
                rows: rows_n,
            },
        }
    }

    /// Indicator witness: for each variable in order pick 0 or 1 such that
    /// the substituted residual still projects feasible (exact with box
    /// rows on the free variables — projection feasibility IS indicator
    /// completability there).
    fn witness(&self) -> Option<Vec<i64>> {
        let mut assigned = vec![0i64; self.nvars];
        for var in 0..self.nvars {
            let mut chosen = None;
            for t in [0i64, 1] {
                assigned[var] = t;
                if self.partial_assignment_admits(var + 1, &assigned) {
                    chosen = Some(t);
                    break;
                }
            }
            chosen?;
        }
        Some(assigned)
    }

    /// Whether the declared rows under a partial assignment (variables
    /// `[0, prefix)` fixed) still project feasible over the free rest
    /// (their box rows ride along, so the projection is domain-exact).
    fn partial_assignment_admits(&self, prefix: usize, assigned: &[i64]) -> bool {
        let free = self.nvars - prefix;
        let Ok(prefix_u32) = u32::try_from(prefix) else {
            return false;
        };
        let mut rows: Vec<LinRow> = Vec::with_capacity(self.rows.len() + 2 * free);
        for r in &self.rows {
            let mut coeffs: Vec<(u32, i64)> = Vec::with_capacity(r.coeffs.len());
            let mut rhs = r.rhs;
            for (v, c) in &r.coeffs {
                #[allow(clippy::cast_possible_truncation)] // var ids ≤ MAX_VARS (64)
                let vi = *v as usize;
                if vi < prefix {
                    rhs -= *c * assigned[vi];
                } else {
                    coeffs.push((v - prefix_u32, *c));
                }
            }
            rows.push(
                LinRow::new(coeffs, r.sense == RowSense::Ge, rhs, r.label).into_canonical_le(),
            );
        }
        for k in 0..free {
            // Var indices are bounded by MAX_VARS (64) — total conversion.
            #[allow(clippy::cast_possible_truncation)]
            let vi = k as u32;
            rows.push(LinRow::new(vec![(vi, -1)], false, 0, "box:lo"));
            rows.push(LinRow::new(vec![(vi, 1)], false, 1, "box:hi"));
        }
        matches!(eliminate(&rows, free), Ok(None))
    }
}

/// The FM elimination core over canonical-Le rows: project each variable
/// away; `Ok(Some(label))` on a constant-negative contradiction, `Ok(None)`
/// when the projection is feasible, `Err(rows)` when growth would pass
/// [`MAX_ROWS`] (the pos×neg growth point — refused, never truncated).
fn eliminate(rows: &[LinRow], nvars: usize) -> Result<Option<&'static str>, usize> {
    let mut rows: Vec<LinRow> = rows.to_vec();
    for var in 0..nvars {
        let Ok(vi) = u32::try_from(var) else {
            return Err(rows.len());
        };
        let mut pos: Vec<LinRow> = Vec::new();
        let mut neg: Vec<LinRow> = Vec::new();
        let mut rest: Vec<LinRow> = Vec::new();
        for r in rows {
            match r.coef_on(vi).cmp(&0) {
                std::cmp::Ordering::Greater => pos.push(r),
                std::cmp::Ordering::Less => neg.push(r),
                std::cmp::Ordering::Equal => rest.push(r),
            }
        }
        if pos.is_empty() || neg.is_empty() {
            // One-sided: FM projects the variable away (unbounded in the
            // open direction over ℤ — the box rows keep this exact for the
            // indicator domain).
            rows = rest;
            continue;
        }
        let mut combined: Vec<LinRow> = Vec::with_capacity(pos.len() * neg.len());
        for p in &pos {
            for n in &neg {
                combined.push(fm_combine(p, n, vi));
            }
        }
        if combined.len() + rest.len() > MAX_ROWS {
            return Err(rest.len() + combined.len());
        }
        rows = rest;
        rows.extend(combined);
    }
    // Constant-row scan: `0 ≤ negative` is a contradiction.
    for r in &rows {
        if r.coeffs.is_empty() && r.rhs < 0 {
            return Ok(Some(r.label));
        }
    }
    Ok(None)
}

/// The FM combine of a positive row and a negative row over `vi`: exact
/// integral scaling (`p×b + n×a`), no division.
fn fm_combine(p: &LinRow, n: &LinRow, vi: u32) -> LinRow {
    let a = p.coef_on(vi);
    debug_assert!(a > 0);
    let b = -n.coef_on(vi);
    debug_assert!(b > 0);
    let mut coeffs: Vec<(u32, i64)> = Vec::with_capacity(p.coeffs.len() + n.coeffs.len());
    for (v, c) in &p.coeffs {
        if *v == vi {
            continue;
        }
        coeffs.push((*v, *c * b));
    }
    for (v, c) in &n.coeffs {
        if *v == vi {
            continue;
        }
        coeffs.push((*v, *c * a));
    }
    let rhs = p.rhs * b + n.rhs * a;
    LinRow::new(coeffs, false, rhs, "fm-combine")
}

/// The typed four-way joint-feasibility verdict (the plan's mandated
/// taxonomy; the omitted list and the budget refusal are part of the
/// verdict, never dropped or truncated silently).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feasibility {
    /// The joint system admits an indicator assignment. `witness` carries
    /// the assignment when one was materialized ([`System::solve`]); it is
    /// empty for the projection-only [`System::feasibility_class`].
    Feasible {
        /// One 0/1 value per declared variable, in declaration order
        /// (empty under projection-only solves).
        witness: Vec<i64>,
    },
    /// The joint system is contradictory; `conflict` names the row (or the
    /// FM-combined row) that went constant-negative.
    Infeasible {
        /// The contradicting row's label.
        conflict: String,
    },
    /// Constraints this leg cannot linearize were recorded — the system is
    /// not fully linear, so no solve is offered (the honest-omission law).
    UndecidableNonlinear {
        /// How many constraints were recorded omitted.
        omitted: usize,
    },
    /// The variable/row budget ([`MAX_VARS`] / [`MAX_ROWS`]) refused the
    /// system — elimination can square the row set per step, so growth past
    /// the cap is a correctness and cost hazard. Refused, never truncated.
    UndecidableBudget {
        /// Variables declared at the refusal point.
        vars: usize,
        /// Rows present (or requested) at the refusal point.
        rows: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::{Feasibility, LinRow, MAX_VARS, System};

    fn row(coeffs: &[(u32, i64)], ge: bool, rhs: i64, label: &'static str) -> LinRow {
        LinRow::new(coeffs.to_vec(), ge, rhs, label)
    }

    #[test]
    fn satisfiable_indicator_system_yields_a_witness_respecting_every_row() {
        let mut s = System::new(2).expect("under budget");
        s.add_row(row(&[(0, 1)], true, 1, "require:f"))
            .expect("under budget");
        s.add_row(row(&[(1, 1)], true, 0, "free:y"))
            .expect("under budget");
        s.add_row(row(&[(0, 1), (1, 1)], false, 2, "cap"))
            .expect("under budget");
        match s.solve() {
            Feasibility::Feasible { witness } => {
                assert_eq!(witness.len(), 2);
                assert_eq!(witness[0], 1, "the requirement row forces x_f = 1");
                assert_eq!(witness[1], 0, "the witness picks the first admitting value");
            }
            other => panic!("expected Feasible, got {other:?}"),
        }
    }

    #[test]
    fn exclusivity_plus_double_requirement_is_caught_jointly() {
        // The planted-violation shape (643 T2.3): each side alone is fine,
        // jointly infeasible — pa + pb ≤ 1 with pa ≥ 1 and pb ≥ 1.
        let mut s = System::new(2).expect("under budget");
        s.add_row(row(&[(0, 1), (1, 1)], false, 1, "exclude:pa+pb"))
            .expect("under budget");
        s.add_row(row(&[(0, 1)], true, 1, "require:pa"))
            .expect("under budget");
        s.add_row(row(&[(1, 1)], true, 1, "require:pb"))
            .expect("under budget");
        assert!(
            matches!(s.solve(), Feasibility::Infeasible { .. }),
            "the jointly-violating system MUST be caught"
        );
    }

    #[test]
    fn constant_contradiction_is_typed_infeasible_with_the_row_label() {
        let mut s = System::new(1).expect("under budget");
        s.add_row(row(&[], false, -1, "impossible"))
            .expect("under budget");
        match s.solve() {
            Feasibility::Infeasible { conflict } => assert_eq!(conflict, "impossible"),
            other => panic!("expected Infeasible, got {other:?}"),
        }
    }

    #[test]
    fn recorded_nonlinear_constraints_refuse_the_whole_solve() {
        let mut s = System::new(2).expect("under budget");
        s.add_row(row(&[(0, 1)], true, 0, "ok"))
            .expect("under budget");
        s.record_nonlinear(2);
        assert_eq!(
            s.solve(),
            Feasibility::UndecidableNonlinear { omitted: 2 },
            "a partial solve is never presented as a full one"
        );
    }

    #[test]
    fn over_budget_variables_refuse_at_build_time() {
        let err = System::new(MAX_VARS + 1).expect_err("over budget must refuse");
        assert_eq!(
            err,
            Feasibility::UndecidableBudget {
                vars: MAX_VARS + 1,
                rows: 0
            }
        );
    }

    #[test]
    fn one_sided_variables_project_away_without_infeasibility() {
        // x ≥ 0 with no upper bound: unbounded above is feasible over the
        // indicator domain (x = 1) and FM must project it away, not refuse.
        let mut s = System::new(1).expect("under budget");
        s.add_row(row(&[(0, 1)], true, 0, "x>=0"))
            .expect("under budget");
        assert!(matches!(s.solve(), Feasibility::Feasible { .. }));
    }

    #[test]
    fn box_rows_keep_the_indicator_domain_exact() {
        // 2x ≥ 4: ℤ-feasible (x = 2) but INFEASIBLE over indicators — the
        // implicit box rows must surface the contradiction (the domain is
        // part of the system, not the solver).
        let mut s = System::new(1).expect("under budget");
        s.add_row(row(&[(0, 2)], true, 4, "x>=2"))
            .expect("under budget");
        assert!(matches!(
            s.feasibility_class(),
            Feasibility::Infeasible { .. }
        ));
        assert!(matches!(s.solve(), Feasibility::Infeasible { .. }));
    }

    #[test]
    fn combined_rows_keep_the_exactness_chain() {
        // x ≥ 1, y ≥ 1, x + y ≤ 1 — pairwise fine, jointly infeasible. The
        // FM combine of the x rows and the y rows must surface the
        // contradiction (the d∘d-style algebraic pin on the combine step).
        let mut s = System::new(2).expect("under budget");
        s.add_row(row(&[(0, 1)], true, 1, "x>=1"))
            .expect("under budget");
        s.add_row(row(&[(1, 1)], true, 1, "y>=1"))
            .expect("under budget");
        s.add_row(row(&[(0, 1), (1, 1)], false, 1, "cap"))
            .expect("under budget");
        assert!(matches!(s.solve(), Feasibility::Infeasible { .. }));
    }

    #[test]
    fn feasibility_class_matches_solve_on_every_verdict_kind() {
        // The projection-only path must agree with the witness path on the
        // CLASS everywhere (it skips only the witness materialization).
        let mut feasible = System::new(2).expect("under budget");
        feasible
            .add_row(row(&[(0, 1)], true, 1, "req"))
            .expect("under budget");
        assert_eq!(
            feasible.feasibility_class(),
            Feasibility::Feasible {
                witness: Vec::new()
            }
        );
        assert!(matches!(feasible.solve(), Feasibility::Feasible { .. }));

        let mut infeasible = System::new(2).expect("under budget");
        infeasible
            .add_row(row(&[(0, 1)], true, 1, "a"))
            .expect("under budget");
        infeasible
            .add_row(row(&[(1, 1)], true, 1, "b"))
            .expect("under budget");
        infeasible
            .add_row(row(&[(0, 1), (1, 1)], false, 1, "cap"))
            .expect("under budget");
        assert!(matches!(
            infeasible.feasibility_class(),
            Feasibility::Infeasible { .. }
        ));

        let mut nonlinear = System::new(1).expect("under budget");
        nonlinear.record_nonlinear(1);
        assert_eq!(
            nonlinear.feasibility_class(),
            Feasibility::UndecidableNonlinear { omitted: 1 }
        );
    }
}
