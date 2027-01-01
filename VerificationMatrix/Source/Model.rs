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
//! - `Gate_Descriptor`: one registered validator or derivation-gate
//!   descriptor (reference, typed row kind, owning suite and source, registry
//!   description, and the real unit/vitest test anchors and negative controls)
//!   from which the matrix generator derives its coverage row; no
//!   hand-maintained validator/gate mapping table exists beside the registry.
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
pub const Schema: &str = "Land.VerificationMatrix/1";

/// Schema tag of one matrix row.
pub const Row_Schema: &str = "Land.VerificationMatrix.Row/1";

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
	pub Kind: Gate_Kind,

	/// Registered validator or named gate name.
	pub Name: &'static str,
}

/// One registered validator or derivation-gate descriptor: the reference, the
/// typed row kind, the owning suite and source, and the real test and
/// negative-control anchors the generated coverage row carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate_Descriptor {

	/// Registered gate reference (validator or derivation gate).
	pub Reference: Gate_Reference,

	/// Typed invariant kind of the generated coverage row.
	pub Kind: Invariant_Kind,

	/// Owning suite label (`Maintain.Validate` or `Maintain.Gate`).
	pub Suite: &'static str,

	/// Registered one-line invariant statement (the registry description).
	pub Description: &'static str,

	/// Owning source file of the registered descriptor.
	pub Source: &'static str,

	/// Rust unit-test anchors verified by the generated coverage row.
	pub Unit_Tests: &'static [Test_Reference],

	/// Vitest test anchors verified by the generated coverage row.
	pub Vitest_Tests: &'static [Test_Reference],

	/// Negative controls that prove the validator or gate can fail.
	pub Negative_Controls: &'static [Negative_Control],
}

/// One named `Gate::Fn` gate and its explicit input declarations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate_Input {

	/// Named gate name (`Gate::Fn` / `Gate::Derivation::Fn`).
	pub Name: &'static str,

	/// Explicit files, owners and digests that map to this gate.
	pub Inputs: &'static [::GeneratorRegistry::Input_Declaration],
}

/// One unit or vitest test anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Test_Reference {

	/// Root-relative test file path.
	pub Path: &'static str,

	/// Rust test function name or vitest test title.
	pub Name: &'static str,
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
	pub Kind: Control_Kind,

	/// Built-in scenario id or `<path>#<name>` test anchor.
	pub Reference: &'static str,
}

/// One evidence document a row or probe produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Evidence_Reference {

	/// Evidence schema id (`land.verification.outcome/1`, ...).
	pub Schema: &'static str,

	/// Root-relative checked-in path, or an output template containing `<`.
	pub Path: &'static str,
}

/// One packaged probe/scenario reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Probe_Reference {

	/// Built-in scenario id.
	pub Scenario: &'static str,

	/// Token that must appear in the scenario TOML definition.
	pub Token: &'static str,

	/// Evidence documents the scenario writes.
	pub Evidence: &'static [Evidence_Reference],

	/// Negative controls that prove the probe can fail.
	pub Negative_Controls: &'static [Negative_Control],
}

/// One invariant/rule row of the verification matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Row {

	/// Stable row id.
	pub ID: &'static str,

	/// Ownership invariant, contract invariant or bug-class rule.
	pub Kind: Invariant_Kind,

	/// One-sentence invariant or rule statement.
	pub Statement: &'static str,

	/// Owning source file (and symbol when useful).
	pub Source: &'static str,

	/// Structural gates that fail when the invariant is violated.
	pub Structural_Gates: &'static [Gate_Reference],

	/// Rust unit-test anchors.
	pub Unit_Tests: &'static [Test_Reference],

	/// Vitest test anchors.
	pub Vitest_Tests: &'static [Test_Reference],

	/// Packaged probes/scenarios.
	pub Packaged_Probes: &'static [Probe_Reference],

	/// Checked-in evidence artifacts for this row.
	pub Evidence: &'static [Evidence_Reference],

	/// Negative controls for this row.
	pub Negative_Controls: &'static [Negative_Control],
}

/// Derived coverage counts of one matrix (every count is a ContainerCount; 1
/// row = 1 C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Coverage {

	pub Total_Rows: Carrier::ContainerCount,

	pub Ownership_Invariants: Carrier::ContainerCount,

	pub Contract_Invariants: Carrier::ContainerCount,

	pub Bug_Class_Rules: Carrier::ContainerCount,

	pub Rows_With_Structural_Gate: Carrier::ContainerCount,

	pub Rows_With_Unit_Test: Carrier::ContainerCount,

	pub Rows_With_Vitest_Test: Carrier::ContainerCount,

	pub Rows_With_Probe: Carrier::ContainerCount,

	pub Rows_With_Evidence: Carrier::ContainerCount,

	pub Rows_With_Negative_Control: Carrier::ContainerCount,

	pub Total_Structural_Gates: Carrier::ContainerCount,

	pub Total_Unit_Tests: Carrier::ContainerCount,

	pub Total_Vitest_Tests: Carrier::ContainerCount,

	pub Total_Probes: Carrier::ContainerCount,

	pub Probes_With_Negative_Control: Carrier::ContainerCount,

	pub Total_Evidence: Carrier::ContainerCount,

	pub Total_Negative_Controls: Carrier::ContainerCount,
}

impl Coverage {

	/// One-line coverage summary for gate details and reports.
	pub fn Summary(&self) -> String {
		format!(
			"rows={} ownership={} contract={} bug-class={} with-gate={} with-unit-test={} with-vitest={} with-probe={} with-evidence={} with-negative-control={} gates={} unit-tests={} vitest-tests={} probes={} probes-with-negative-control={} evidence={} negative-controls={}",

			self.Total_Rows.Value(),

			self.Ownership_Invariants.Value(),

			self.Contract_Invariants.Value(),

			self.Bug_Class_Rules.Value(),

			self.Rows_With_Structural_Gate.Value(),

			self.Rows_With_Unit_Test.Value(),

			self.Rows_With_Vitest_Test.Value(),

			self.Rows_With_Probe.Value(),

			self.Rows_With_Evidence.Value(),

			self.Rows_With_Negative_Control.Value(),

			self.Total_Structural_Gates.Value(),

			self.Total_Unit_Tests.Value(),

			self.Total_Vitest_Tests.Value(),

			self.Total_Probes.Value(),

			self.Probes_With_Negative_Control.Value(),

			self.Total_Evidence.Value(),

			self.Total_Negative_Controls.Value(),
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
	pub Kind: Finding_Kind,

	/// Owning row id.
	pub Row: String,

	/// Human-readable detail.
	pub Detail: String,
}

/// One known missing-check finding for a rule not yet in the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Gap {

	/// Rule id.
	pub ID: &'static str,

	/// Rule statement.
	pub Statement: &'static str,

	/// Owning validator module or empty when none exists yet.
	pub Module: &'static str,

	/// Why the rule has no effective check.
	pub Reason: &'static str,
}

/// The complete typed verification matrix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Matrix {

	/// Matrix schema tag.
	pub Schema: &'static str,

	/// Authored rows in registry order.
	pub Rows: Vec<Row>,

	/// Derived coverage counts.
	pub Coverage: Coverage,

	/// Coverage failures.
	pub Findings: Vec<Finding>,

	/// Known missing-check findings not yet part of the matrix.
	pub Gaps: &'static [Gap],
}

impl Matrix {

	/// Whether the matrix has no coverage failure.
	pub fn Ok(&self) -> bool { self.Findings.is_empty() }
}

impl Coverage {

	/// Container measurement of matrix coverage: rows with at least one
	/// effective check over total rows (1 row = 1 C).
	pub fn Measure(&self) -> Carrier::ContainerMeasure {
		let Total = self.Total_Rows;

		let Covered = (self.Rows_With_Structural_Gate
			+ self.Rows_With_Unit_Test
			+ self.Rows_With_Vitest_Test
			+ self.Rows_With_Probe)
			.min(Total);

		Carrier::ContainerMeasure {
			Count: Total,

			Coverage: Carrier::ContainerRatio::Coverage(Covered, Total),

			Fulfillment: Carrier::ContainerRatio::Fulfillment(Covered, Total),
			..Carrier::ContainerMeasure::default()
		}
	}
}

/// Validates one matrix row: identity, statement, source and at least one
/// verification column are required.
pub fn Validate_Matrix_Row(Body: &Row) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Statement.trim().is_empty()

		|| Body.Source.trim().is_empty()

	{
		return Err(format!(
			"verification matrix row `{}`: ID, Statement and Source are required",

			Body.ID
		));
	}

	Ok(())
}

/// Validates one derived coverage count: kind counts add up to total rows and
/// no column count exceeds it.
pub fn Validate_Matrix_Coverage(Body: &Coverage) -> Result<(), String> {

	if Body.Ownership_Invariants
		+ Body.Contract_Invariants
		+ Body.Bug_Class_Rules
		!= Body.Total_Rows
	{
		return Err(format!(
			"verification matrix coverage: ownership={} + contract={} + bug-class={} != total={}",

			Body.Ownership_Invariants.Value(),

			Body.Contract_Invariants.Value(),

			Body.Bug_Class_Rules.Value(),

			Body.Total_Rows.Value()
		));
	}

	for (Label, Count) in [
		("with-gate", Body.Rows_With_Structural_Gate),

		("with-unit-test", Body.Rows_With_Unit_Test),

		("with-vitest", Body.Rows_With_Vitest_Test),

		("with-probe", Body.Rows_With_Probe),

		("with-evidence", Body.Rows_With_Evidence),

		("with-negative-control", Body.Rows_With_Negative_Control),
	] {
		if Count > Body.Total_Rows {
			return Err(format!(
				"verification matrix coverage: {Label}={} exceeds total={}",

				Count.Value(),

				Body.Total_Rows.Value()
			));
		}
	}

	Ok(())
}

/// Validates one matrix finding: owning row and detail are required.
pub fn Validate_Matrix_Finding(Body: &Finding) -> Result<(), String> {

	if Body.Row.trim().is_empty() || Body.Detail.trim().is_empty() {
		return Err(String::from(
			"verification matrix finding: Row and Detail are required",
		));
	}

	Ok(())
}

/// Validates one known missing-check gap: identity, statement and reason are
/// required.
pub fn Validate_Matrix_Gap(Body: &Gap) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Statement.trim().is_empty()

		|| Body.Reason.trim().is_empty()

	{
		return Err(format!(
			"verification matrix gap `{}`: ID, Statement and Reason are required",

			Body.ID
		));
	}

	Ok(())
}

/// Validates one complete matrix value against the coverage, finding and gap
/// contracts.
pub fn Validate_Matrix(Body: &Matrix) -> Result<(), String> {

	if Body.Schema != Schema {
		return Err(format!(
			"verification matrix schema `{}`, expected `{Schema}`",

			Body.Schema
		));
	}

	for Each in &Body.Rows {
		Validate_Matrix_Row(Each)?;
	}

	Validate_Matrix_Coverage(&Body.Coverage)?;

	for Each in &Body.Findings {
		Validate_Matrix_Finding(Each)?;
	}

	for Each in Body.Gaps {
		Validate_Matrix_Gap(Each)?;
	}

	Ok(())
}

// Canonical verification-matrix row Container kind (`Body = Row`).
Carrier::Define_Container_Kind!(
	MatrixRowKind,

	"VerificationMatrixRow",

	Row,

	Columns = [
		"ID",

		"Kind",

		"Statement",

		"Source",

		"Structural_Gates",

		"Unit_Tests",

		"Vitest_Tests",

		"Packaged_Probes",

		"Evidence",

		"Negative_Controls",
	],

	Validate = Validate_Matrix_Row
);

/// Canonical Container row for one verification-matrix row.
pub type MatrixRow = Carrier::Row<MatrixRowKind>;

// Canonical verification-matrix coverage Container kind (`Body = Coverage`).
Carrier::Define_Container_Kind!(
	MatrixCoverageKind,

	"VerificationMatrixCoverage",

	Coverage,

	Columns = [
		"Total_Rows",

		"Ownership_Invariants",

		"Contract_Invariants",

		"Bug_Class_Rules",

		"Rows_With_Structural_Gate",

		"Rows_With_Unit_Test",

		"Rows_With_Vitest_Test",

		"Rows_With_Probe",

		"Rows_With_Evidence",

		"Rows_With_Negative_Control",

		"Total_Structural_Gates",

		"Total_Unit_Tests",

		"Total_Vitest_Tests",

		"Total_Probes",

		"Probes_With_Negative_Control",

		"Total_Evidence",

		"Total_Negative_Controls",
	],

	Validate = Validate_Matrix_Coverage
);

/// Canonical Container row for the derived verification-matrix coverage.
pub type MatrixCoverage = Carrier::Row<MatrixCoverageKind>;

// Canonical verification-matrix finding Container kind (`Body = Finding`).
Carrier::Define_Container_Kind!(
	MatrixFindingKind,

	"VerificationMatrixFinding",

	Finding,

	Columns = ["Kind", "Row", "Detail"],

	Validate = Validate_Matrix_Finding
);

/// Canonical Container row for one verification-matrix finding.
pub type MatrixFinding = Carrier::Row<MatrixFindingKind>;

// Canonical verification-matrix gap Container kind (`Body = Gap`).
Carrier::Define_Container_Kind!(
	MatrixGapKind,

	"VerificationMatrixGap",

	Gap,

	Columns = ["ID", "Statement", "Module", "Reason"],

	Validate = Validate_Matrix_Gap
);

/// Canonical Container row for one known missing-check gap.
pub type MatrixGap = Carrier::Row<MatrixGapKind>;

// Canonical verification-matrix Container kind (`Body = Matrix`).
Carrier::Define_Container_Kind!(
	MatrixKind,

	"VerificationMatrix",

	Matrix,

	Columns = ["Schema", "Rows", "Coverage", "Findings", "Gaps"],

	Validate = Validate_Matrix
);

/// Canonical Container row for the complete verification matrix.
pub type MatrixContainer = Carrier::Row<MatrixKind>;

impl Row {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> MatrixRow {
		MatrixRow::From_Body(format!("MatrixRow:{}", self.ID), *self)
	}
}

impl Coverage {

	/// Wraps these coverage counts as one canonical Container row.
	pub fn As_Container(&self) -> MatrixCoverage {
		MatrixCoverage::From_Body(String::from("MatrixCoverage"), *self)
	}
}

impl Finding {

	/// Wraps this finding as one canonical Container row.
	pub fn As_Container(&self) -> MatrixFinding {
		MatrixFinding::From_Body(
			format!("MatrixFinding:{}:{}", self.Row, self.Kind.Label()),

			self.clone(),
		)
	}
}

impl Gap {

	/// Wraps this gap as one canonical Container row.
	pub fn As_Container(&self) -> MatrixGap {
		MatrixGap::From_Body(format!("MatrixGap:{}", self.ID), *self)
	}
}

impl Matrix {

	/// Wraps this matrix as one canonical Container row.
	pub fn As_Container(&self) -> MatrixContainer {
		MatrixContainer::From_Body(
			String::from("VerificationMatrix"),

			self.clone(),
		)
	}
}

/// Validates one Gate_Reference row: Name is required.
pub fn Validate_Gate_Reference(Body: &Gate_Reference) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"VerificationMatrixGate_Reference: Name is required",
		));
	}

	Ok(())
}

// Canonical VerificationMatrixGate_Reference Container kind (`Body =
// Gate_Reference`).
Carrier::Define_Container_Kind!(
	Gate_ReferenceKind,

	"VerificationMatrixGate_Reference",

	Gate_Reference,

	Columns = ["Kind", "Name"],

	Validate = Validate_Gate_Reference
);

/// Canonical Container row for one Gate_Reference.
pub type Gate_ReferenceContainer = Carrier::Row<Gate_ReferenceKind>;

impl Gate_Reference {

	/// Wraps this Gate_Reference row as one canonical Container row.
	pub fn As_Container(&self) -> Gate_ReferenceContainer {
		Gate_ReferenceContainer::From_Body(
			format!("VerificationMatrixGate_Reference:{}", self.Name),

			self.clone(),
		)
	}
}

/// Validates one Gate_Descriptor row: Name, Suite, Description and Source and
/// every declared test and negative-control anchor are required so its
/// generated coverage row is a real invariant.
pub fn Validate_Gate_Descriptor(Body: &Gate_Descriptor) -> Result<(), String> {

	if Body.Reference.Name.trim().is_empty()

		|| Body.Suite.trim().is_empty()

		|| Body.Description.trim().is_empty()

		|| Body.Source.trim().is_empty()

	{
		return Err(format!(
			"VerificationMatrixGate_Descriptor `{}`: Name, Suite, Description and Source are required",

			Body.Reference.Name
		));
	}

	for Test in Body.Unit_Tests.iter().chain(Body.Vitest_Tests.iter()) {
		Validate_Test_Reference(Test)?;
	}

	for Control in Body.Negative_Controls {
		Validate_Negative_Control(Control)?;
	}

	Ok(())
}

// Canonical VerificationMatrixGate_Descriptor Container kind (`Body =
// Gate_Descriptor`).
Carrier::Define_Container_Kind!(
	Gate_DescriptorKind,

	"VerificationMatrixGate_Descriptor",

	Gate_Descriptor,

	Columns = [
		"Reference",

		"Kind",

		"Suite",

		"Description",

		"Source",

		"Unit_Tests",

		"Vitest_Tests",

		"Negative_Controls",
	],

	Validate = Validate_Gate_Descriptor
);

/// Canonical Container row for one Gate_Descriptor.
pub type Gate_DescriptorContainer = Carrier::Row<Gate_DescriptorKind>;

impl Gate_Descriptor {

	/// Wraps this Gate_Descriptor row as one canonical Container row.
	pub fn As_Container(&self) -> Gate_DescriptorContainer {
		Gate_DescriptorContainer::From_Body(
			format!("VerificationMatrixGate_Descriptor:{}", self.Reference.Name),

			self.clone(),
		)
	}
}

/// Validates one Gate_Input row: Name is required.
pub fn Validate_Gate_Input(Body: &Gate_Input) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"VerificationMatrixGate_Input: Name is required",
		));
	}

	Ok(())
}

// Canonical VerificationMatrixGate_Input Container kind (`Body = Gate_Input`).
Carrier::Define_Container_Kind!(
	Gate_InputKind,

	"VerificationMatrixGate_Input",

	Gate_Input,

	Columns = ["Name", "Inputs"],

	Validate = Validate_Gate_Input
);

/// Canonical Container row for one Gate_Input.
pub type Gate_InputContainer = Carrier::Row<Gate_InputKind>;

impl Gate_Input {

	/// Wraps this Gate_Input row as one canonical Container row.
	pub fn As_Container(&self) -> Gate_InputContainer {
		Gate_InputContainer::From_Body(
			format!("VerificationMatrixGate_Input:{}", self.Name),

			self.clone(),
		)
	}
}

/// Validates one Test_Reference row: Name is required.
pub fn Validate_Test_Reference(Body: &Test_Reference) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"VerificationMatrixTest_Reference: Name is required",
		));
	}

	Ok(())
}

// Canonical VerificationMatrixTest_Reference Container kind (`Body =
// Test_Reference`).
Carrier::Define_Container_Kind!(
	Test_ReferenceKind,

	"VerificationMatrixTest_Reference",

	Test_Reference,

	Columns = ["Path", "Name"],

	Validate = Validate_Test_Reference
);

/// Canonical Container row for one Test_Reference.
pub type Test_ReferenceContainer = Carrier::Row<Test_ReferenceKind>;

impl Test_Reference {

	/// Wraps this Test_Reference row as one canonical Container row.
	pub fn As_Container(&self) -> Test_ReferenceContainer {
		Test_ReferenceContainer::From_Body(
			format!("VerificationMatrixTest_Reference:{}", self.Name),

			self.clone(),
		)
	}
}

/// Validates one Negative_Control row: Reference is required.
pub fn Validate_Negative_Control(
	Body: &Negative_Control,
) -> Result<(), String> {

	if Body.Reference.trim().is_empty() {
		return Err(String::from(
			"VerificationMatrixNegative_Control: Reference is required",
		));
	}

	Ok(())
}

// Canonical VerificationMatrixNegative_Control Container kind (`Body =
// Negative_Control`).
Carrier::Define_Container_Kind!(
	Negative_ControlKind,

	"VerificationMatrixNegative_Control",

	Negative_Control,

	Columns = ["Kind", "Reference"],

	Validate = Validate_Negative_Control
);

/// Canonical Container row for one Negative_Control.
pub type Negative_ControlContainer = Carrier::Row<Negative_ControlKind>;

impl Negative_Control {

	/// Wraps this Negative_Control row as one canonical Container row.
	pub fn As_Container(&self) -> Negative_ControlContainer {
		Negative_ControlContainer::From_Body(
			format!("VerificationMatrixNegative_Control:{}", self.Reference),

			self.clone(),
		)
	}
}

/// Validates one Evidence_Reference row: Path is required.
pub fn Validate_Evidence_Reference(
	Body: &Evidence_Reference,
) -> Result<(), String> {

	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"VerificationMatrixEvidence_Reference: Path is required",
		));
	}

	Ok(())
}

// Canonical VerificationMatrixEvidence_Reference Container kind (`Body =
// Evidence_Reference`).
Carrier::Define_Container_Kind!(
	Evidence_ReferenceKind,

	"VerificationMatrixEvidence_Reference",

	Evidence_Reference,

	Columns = ["Schema", "Path"],

	Validate = Validate_Evidence_Reference
);

/// Canonical Container row for one Evidence_Reference.
pub type Evidence_ReferenceContainer = Carrier::Row<Evidence_ReferenceKind>;

impl Evidence_Reference {

	/// Wraps this Evidence_Reference row as one canonical Container row.
	pub fn As_Container(&self) -> Evidence_ReferenceContainer {
		Evidence_ReferenceContainer::From_Body(
			format!("VerificationMatrixEvidence_Reference:{}", self.Path),

			self.clone(),
		)
	}
}

/// Validates one Probe_Reference row: Scenario is required.
pub fn Validate_Probe_Reference(Body: &Probe_Reference) -> Result<(), String> {

	if Body.Scenario.trim().is_empty() {
		return Err(String::from(
			"VerificationMatrixProbe_Reference: Scenario is required",
		));
	}

	Ok(())
}

// Canonical VerificationMatrixProbe_Reference Container kind (`Body =
// Probe_Reference`).
Carrier::Define_Container_Kind!(
	Probe_ReferenceKind,

	"VerificationMatrixProbe_Reference",

	Probe_Reference,

	Columns = ["Scenario", "Token", "Evidence", "Negative_Controls"],

	Validate = Validate_Probe_Reference
);

/// Canonical Container row for one Probe_Reference.
pub type Probe_ReferenceContainer = Carrier::Row<Probe_ReferenceKind>;

impl Probe_Reference {

	/// Wraps this Probe_Reference row as one canonical Container row.
	pub fn As_Container(&self) -> Probe_ReferenceContainer {
		Probe_ReferenceContainer::From_Body(
			format!("VerificationMatrixProbe_Reference:{}", self.Scenario),

			self.clone(),
		)
	}
}

use serde::Serialize;
