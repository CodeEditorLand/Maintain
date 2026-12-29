//! # VerificationMatrix::Model: typed verification matrix schema
//!
//! ## Contract
//!
//! - `Schema`: `Land.VerificationMatrix/1`; `Row_Schema`:
//!   `Land.VerificationMatrix.Row/1`.
//! - `Invariant_Kind`: `ownership-invariant`, `contract-invariant` or
//!   `bug-class-rule`.
//! - `Gate_Reference`: a structural gate by `Validator` name
//!   (`Validate::Registry::Validators`) or `Gate` name (`Gate::Fn`).
//! - `Gate_Input`: explicit inputs (files/owners/digests) for a named
//!   `Gate::Fn` gate that is not a `Registry::Derivation_Gates` row, so
//!   change-impact selection can map changed files and generator rows to it.
//! - `Test_Reference`: a root-relative unit-test file plus function name, or a
//!   vitest file plus test title.
//! - `Probe_Reference`: a built-in scenario id, the token that must appear in
//!   its TOML definition, the evidence documents it writes, and its negative
//!   controls.
//! - `Evidence_Reference`: the evidence schema and its path or output template.
//! - `Negative_Control`: a built-in negative-control scenario or a unit/vitest
//!   test anchor (`<path>#<name>`).
//! - `Row`: one invariant/rule mapped to every verification column.
//! - `Coverage`: derived counts over the matrix.
//! - `Finding`: one matrix failure (`InvariantWithoutCheck`,
//!   `ProbeWithoutNegativeControl`, `DuplicateRowID`).
//! - `Gap`: one known missing-check finding for a rule that is not yet a matrix
//!   invariant.
//! - `Matrix`: rows, coverage, findings and gaps in one typed value.
//!
//! ## Limits
//!
//! - Data and labels only; evaluation lives in `Evaluate`, reference checking
//!   in `Gate`, rendering in `Render`.

/// Schema tag of the verification matrix.
pub const Schema:&str = "Land.VerificationMatrix/1";

/// Schema tag of one matrix row.
pub const Row_Schema:&str = "Land.VerificationMatrix.Row/1";

/// The class of one matrix invariant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Invariant_Kind {
	/// An ownership-contract invariant.
	#[serde(rename = "ownership-invariant")]
	Ownership_Invariant,

	/// A contract or structural invariant.
	#[serde(rename = "contract-invariant")]
	Contract_Invariant,

	/// A recurring bug-class rule.
	#[serde(rename = "bug-class-rule")]
	Bug_Class_Rule,
}

impl Invariant_Kind {
	/// The wire spelling of this invariant kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Ownership_Invariant => "ownership-invariant",

			Self::Contract_Invariant => "contract-invariant",

			Self::Bug_Class_Rule => "bug-class-rule",
		}
	}
}

/// Where a structural gate is registered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Gate_Kind {
	/// A `Validate::Registry::Validators` row.
	#[serde(rename = "validator")]
	Validator,

	/// A named `Gate::Fn` / `Gate::Derivation::Fn` row.
	#[serde(rename = "gate")]
	Gate,
}

impl Gate_Kind {
	/// The wire spelling of this gate kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Validator => "validator",

			Self::Gate => "gate",
		}
	}
}

/// One structural gate reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Gate_Reference {
	/// Whether the name is a validator or a named gate.
	pub Kind:Gate_Kind,

	/// Registered validator or named gate name.
	pub Name:&'static str,
}

/// One named `Gate::Fn` gate and its explicit input declarations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate_Input {
	/// Named gate name (`Gate::Fn` / `Gate::Derivation::Fn`).
	pub Name:&'static str,

	/// Explicit files, owners and digests that map to this gate.
	pub Inputs:&'static [::Generator::Registry::Input_Declaration],
}

/// One unit or vitest test anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Test_Reference {
	/// Root-relative test file path.
	pub Path:&'static str,

	/// Rust test function name or vitest test title.
	pub Name:&'static str,
}

/// Where a negative control is declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Control_Kind {
	/// A built-in scenario that must pass with `Expect = "fail"` steps.
	#[serde(rename = "scenario")]
	Scenario,

	/// A Rust unit test that proves the wrong outcome is rejected.
	#[serde(rename = "unit-test")]
	Unit_Test,

	/// A vitest test that proves the wrong outcome is rejected.
	#[serde(rename = "vitest-test")]
	Vitest_Test,
}

impl Control_Kind {
	/// The wire spelling of this control kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Scenario => "scenario",

			Self::Unit_Test => "unit-test",

			Self::Vitest_Test => "vitest-test",
		}
	}
}

/// One negative control reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Negative_Control {
	/// Scenario or test anchor kind.
	pub Kind:Control_Kind,

	/// Built-in scenario id or `<path>#<name>` test anchor.
	pub Reference:&'static str,
}

/// One evidence document a row or probe produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Evidence_Reference {
	/// Evidence schema id (`land.verification.outcome/1`, ...).
	pub Schema:&'static str,

	/// Root-relative checked-in path, or an output template containing `<`.
	pub Path:&'static str,
}

/// One packaged probe/scenario reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Probe_Reference {
	/// Built-in scenario id.
	pub Scenario:&'static str,

	/// Token that must appear in the scenario TOML definition.
	pub Token:&'static str,

	/// Evidence documents the scenario writes.
	pub Evidence:&'static [Evidence_Reference],

	/// Negative controls that prove the probe can fail.
	pub Negative_Controls:&'static [Negative_Control],
}

/// One invariant/rule row of the verification matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Row {
	/// Stable row id.
	pub ID:&'static str,

	/// Ownership invariant, contract invariant or bug-class rule.
	pub Kind:Invariant_Kind,

	/// One-sentence invariant or rule statement.
	pub Statement:&'static str,

	/// Owning source file (and symbol when useful).
	pub Source:&'static str,

	/// Structural gates that fail when the invariant is violated.
	pub Structural_Gates:&'static [Gate_Reference],

	/// Rust unit-test anchors.
	pub Unit_Tests:&'static [Test_Reference],

	/// Vitest test anchors.
	pub Vitest_Tests:&'static [Test_Reference],

	/// Packaged probes/scenarios.
	pub Packaged_Probes:&'static [Probe_Reference],

	/// Checked-in evidence artifacts for this row.
	pub Evidence:&'static [Evidence_Reference],

	/// Negative controls for this row.
	pub Negative_Controls:&'static [Negative_Control],
}

/// Derived coverage counts of one matrix.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Coverage {
	pub Total_Rows:usize,

	pub Ownership_Invariants:usize,

	pub Contract_Invariants:usize,

	pub Bug_Class_Rules:usize,

	pub Rows_With_Structural_Gate:usize,

	pub Rows_With_Unit_Test:usize,

	pub Rows_With_Vitest_Test:usize,

	pub Rows_With_Probe:usize,

	pub Rows_With_Evidence:usize,

	pub Rows_With_Negative_Control:usize,

	pub Total_Structural_Gates:usize,

	pub Total_Unit_Tests:usize,

	pub Total_Vitest_Tests:usize,

	pub Total_Probes:usize,

	pub Probes_With_Negative_Control:usize,

	pub Total_Evidence:usize,

	pub Total_Negative_Controls:usize,
}

impl Coverage {
	/// One-line coverage summary for gate details and reports.
	pub fn Summary(&self) -> String {
		format!(
			"rows={} ownership={} contract={} bug-class={} with-gate={} with-unit-test={} with-vitest={} with-probe={} with-evidence={} with-negative-control={} gates={} unit-tests={} vitest-tests={} probes={} probes-with-negative-control={} evidence={} negative-controls={}",
			self.Total_Rows,
			self.Ownership_Invariants,
			self.Contract_Invariants,
			self.Bug_Class_Rules,
			self.Rows_With_Structural_Gate,
			self.Rows_With_Unit_Test,
			self.Rows_With_Vitest_Test,
			self.Rows_With_Probe,
			self.Rows_With_Evidence,
			self.Rows_With_Negative_Control,
			self.Total_Structural_Gates,
			self.Total_Unit_Tests,
			self.Total_Vitest_Tests,
			self.Total_Probes,
			self.Probes_With_Negative_Control,
			self.Total_Evidence,
			self.Total_Negative_Controls,
		)
	}
}

/// The class of one matrix finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Finding_Kind {
	/// The row has no gate, unit/vitest test or packaged probe.
	#[serde(rename = "invariant-without-check")]
	Invariant_Without_Check,

	/// The probe declares no negative control.
	#[serde(rename = "probe-without-negative-control")]
	Probe_Without_Negative_Control,

	/// Two rows share one id.
	#[serde(rename = "duplicate-row-id")]
	Duplicate_Row_ID,
}

impl Finding_Kind {
	/// The wire spelling of this finding kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Invariant_Without_Check => "invariant-without-check",

			Self::Probe_Without_Negative_Control => {
				"probe-without-negative-control"
			},

			Self::Duplicate_Row_ID => "duplicate-row-id",
		}
	}
}

/// One matrix failure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
	/// Finding kind.
	pub Kind:Finding_Kind,

	/// Owning row id.
	pub Row:String,

	/// Human-readable detail.
	pub Detail:String,
}

/// One known missing-check finding for a rule not yet in the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Gap {
	/// Rule id.
	pub ID:&'static str,

	/// Rule statement.
	pub Statement:&'static str,

	/// Owning validator module or empty when none exists yet.
	pub Module:&'static str,

	/// Why the rule has no effective check.
	pub Reason:&'static str,
}

/// The complete typed verification matrix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Matrix {
	/// Matrix schema tag.
	pub Schema:&'static str,

	/// Authored rows in registry order.
	pub Rows:Vec<Row>,

	/// Derived coverage counts.
	pub Coverage:Coverage,

	/// Coverage failures.
	pub Findings:Vec<Finding>,

	/// Known missing-check findings not yet part of the matrix.
	pub Gaps:&'static [Gap],
}

impl Matrix {
	/// Whether the matrix has no coverage failure.
	pub fn Ok(&self) -> bool { self.Findings.is_empty() }
}

use serde::Serialize;
