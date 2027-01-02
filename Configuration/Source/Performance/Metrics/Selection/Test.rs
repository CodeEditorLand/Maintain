//! # Performance::Metrics::Selection::Test: test selection and execution counts
//!
//! ## Contract
//!
//! - `Struct`: test selection and execution counts projected from
//!   `Test::Impact::Plan` and `Test::Impact::Summary`; `From_Plan`,
//!   `With_Release` and `With_Summary` project them.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Test selection and execution counts projected from `Test::Impact::Plan`
/// and `Test::Impact::Summary`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Test-impact plan mode (`full`, `selected`, `unchanged`).
	pub Mode: String,

	/// Whether the plan selected the complete suite.
	pub Full: bool,

	/// Whether the caller declared a release run (complete suite, no cache).
	pub Release: bool,

	/// Changed files the plan is based on.
	pub Changed_Files: usize,

	/// Unmapped changed files that forced the full fallback.
	pub Unmapped_Files: usize,

	/// Selected suites in the plan.
	pub Selected_Suites: usize,

	pub Rust_Suites: usize,

	pub Vitest_Suites: usize,

	pub TypeScript_Suites: usize,

	pub Negative_Controls: usize,

	/// Suites executed (passed + failed); cached hits are not executed.
	pub Executed: u64,

	pub Passed: u64,

	pub Cached: u64,

	pub Failed: u64,
}

impl Struct {
	/// Project the selection counts of one test-impact plan.
	pub fn From_Plan(Plan: &crate::Test::Impact::Plan) -> Self {
		let Rust_Suites = Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind == crate::Test::Impact::Kind::Rust)
			.count();

		let Vitest_Suites = Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind == crate::Test::Impact::Kind::Vitest)
			.count();

		let TypeScript_Suites = Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind == crate::Test::Impact::Kind::TypeScript)
			.count();

		let Negative_Controls =
			Plan.Suites.iter().filter(|Each| Each.Negative_Controls).count();

		Struct {
			Mode: Plan.Mode.Label().to_string(),

			Full: Plan.Mode == crate::Test::Impact::Mode::Full,

			Release: false,

			Changed_Files: Plan.Changed.len(),

			Unmapped_Files: Plan.Unmapped.len(),

			Selected_Suites: Plan.Suites.len(),

			Rust_Suites,

			Vitest_Suites,

			TypeScript_Suites,

			Negative_Controls,

			..Struct::default()
		}
	}

	/// Mark a release run (complete suite, never narrowed and never cached).
	pub fn With_Release(mut self, Release: bool) -> Self {
		self.Release = Release;

		self.Full = self.Full || Release;

		self
	}

	/// Project the execution counts of one test-impact summary.
	pub fn With_Summary(
		mut self,
		Summary: &crate::Test::Impact::Summary,
	) -> Self {
		self.Executed = (Summary.Passed + Summary.Failed) as u64;

		self.Passed = Summary.Passed as u64;

		self.Cached = Summary.Cached as u64;

		self.Failed = Summary.Failed as u64;

		self
	}
}
