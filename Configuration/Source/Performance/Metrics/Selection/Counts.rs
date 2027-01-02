//! # Performance::Metrics::Selection::Counts: Gate/Validate selection counts
//!
//! ## Contract
//!
//! - `Struct`: Gate/Validate selection counts projected from
//!   `Validate::Select::Plan`, with optional Impact closure counts;
//!   `From_Plan`, `With_Closure`, `From_Plan_With_Closure`, `For_Request`,
//!   `For_Plan` and `Full_With_Impact` are the one projection.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Gate/Validate selection counts projected from `Validate::Select::Plan`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Selection mode label (`full`, `selected`, `fallback`, `unchanged`).
	pub Mode: String,

	/// Changed files the plan is based on.
	pub Changed_Files: usize,

	pub Selected_Rows: usize,

	pub Selected_Generators: usize,

	pub Selected_Validators: usize,

	pub Selected_Gates: usize,

	pub Selected_Unit_Tests: usize,

	pub Selected_Vitest_Tests: usize,

	pub Selected_Scenarios: usize,

	pub Selected_Probes: usize,

	pub Selected_Shards: usize,

	/// Sum of every selected column.
	pub Selected_Total: usize,

	/// Impact closure counts, when the caller supplied the closure.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Impact: Option<Impact_Selection>,
}

impl Struct {
	/// Project the selected columns of one change-impact plan.
	pub fn From_Plan(Plan: &crate::Validate::Select::Plan) -> Self {
		let Selected_Rows = Plan.Rows.len();

		let Selected_Generators = Plan.Generators.len();

		let Selected_Validators = Plan.Validators.len();

		let Selected_Gates = Plan.Gates.len();

		let Selected_Unit_Tests = Plan.Unit_Tests.len();

		let Selected_Vitest_Tests = Plan.Vitest_Tests.len();

		let Selected_Scenarios = Plan.Scenarios.len();

		let Selected_Probes = Plan.Probes.len();

		let Selected_Shards = Plan.Shards.len();

		let Selected_Total = Selected_Rows
			+ Selected_Generators
			+ Selected_Validators
			+ Selected_Gates
			+ Selected_Unit_Tests
			+ Selected_Vitest_Tests
			+ Selected_Scenarios
			+ Selected_Probes
			+ Selected_Shards;

		Struct {
			Mode: Plan.Mode.Label().to_string(),

			Changed_Files: Plan.Changed.len(),

			Selected_Rows,

			Selected_Generators,

			Selected_Validators,

			Selected_Gates,

			Selected_Unit_Tests,

			Selected_Vitest_Tests,

			Selected_Scenarios,

			Selected_Probes,

			Selected_Shards,

			Selected_Total,

			Impact: None,
		}
	}

	/// Attach the Impact closure counts to this selection projection.
	pub fn With_Closure(
		mut self,

		Closure: &crate::Validate::Impact::Closure,
	) -> Self {
		self.Impact = Some(Impact_Selection::From_Closure(Closure));

		self
	}

	/// Project the selected columns and the Impact closure counts together.
	pub fn From_Plan_With_Closure(
		Plan: &crate::Validate::Select::Plan,

		Closure: &crate::Validate::Impact::Closure,
	) -> Self {
		Self::From_Plan(Plan).With_Closure(Closure)
	}

	/// Project one explicit Select request and its Impact closure counts;
	/// `None` when the Impact query cannot be built.
	pub fn For_Request(
		Root: &std::path::Path,

		Request: &crate::Validate::Select::Request,
	) -> Option<Self> {
		let Query =
			crate::Validate::Impact::Query_Request(Root, Request).ok()?;

		Some(Self::From_Plan_With_Closure(&Query.Plan, &Query.Closure()))
	}

	/// Project one Select plan and its Impact closure counts; falls back to
	/// plain Select counts when the closure cannot be built.
	pub fn For_Plan(
		Root: &std::path::Path,

		Plan: &crate::Validate::Select::Plan,
	) -> Self {
		match crate::Validate::Impact::Query_Plan(Root, Plan) {
			Ok(Query) => Self::From_Plan_With_Closure(Plan, &Query.Closure()),

			Err(_) => Self::From_Plan(Plan),
		}
	}

	/// Project the full default Select request (no selection flags) and its
	/// Impact closure counts; `None` when the Impact query cannot be built.
	pub fn Full_With_Impact(Root: &std::path::Path) -> Option<Self> {
		Self::For_Request(Root, &crate::Validate::Select::Request::default())
	}
}

use crate::Performance::Metrics::Selection::Impact::Struct as Impact_Selection;
