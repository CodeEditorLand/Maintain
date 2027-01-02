//! # VerificationMatrix::Gate: matrix coverage and reference gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`:
//!   - derives the matrix through `Evaluate::Derive` over
//!     `crate::VerificationMatrix::Rows` (the authored invariant rows plus the
//!     procedurally generated coverage row of every registered validator and
//!     derivation gate) and fails every `InvariantWithoutCheck`,
//!     `ProbeWithoutNegativeControl` and `DuplicateRowID` finding, plus any
//!     `Model::Validate_Matrix` schema violation;
//!   - fails a structural gate reference that is not a registered
//!     `Registry::Validators::Fn` row or a named `Gate::Fn` /
//!     `Gate::Derivation::Fn` row;
//!   - fails a unit-test or vitest anchor whose file or function/title is
//!     missing;
//!   - fails a packaged probe whose scenario is not a built-in scenario, whose
//!     TOML lacks the declared token, or whose evidence is missing;
//!   - fails a negative-control scenario without an `Expect = "fail"` step or a
//!     missing negative-control test anchor;
//!   - fails when any registered validator or derivation gate is not mapped by
//!     a matrix row (the generated rows cover every registered row by
//!     construction; this check fails if generation ever drops one);
//!   - resolves a named `Gate::Fn` gate through `Gate::Checks::Find` and its
//!     declared inputs through the canonical `Gate::Checks::Inputs` owner (the
//!     leaf `Registry::Gate_Inputs` declaration or the check row's own
//!     declaration), fails when any validator, derivation gate or named gate
//!     has no explicit input declaration, when an owner or digest input names
//!     an unregistered owner or unknown ledger selector, or when a named gate
//!     input declaration is repeated or unreferenced;
//!   - fails when any built-in scenario other than the selftest and the
//!     negative control is not mapped as a packaged probe, or when
//!     `runner-negative-control` is not referenced.
//! - `MUST` be read-only: it reads source, definitions and artifacts, never
//!   writes, builds, launches or runs a packaged probe.
//!
//! ## Limits
//!
//! - Lexical anchor checks, not execution: a test anchor is a function name or
//!   vitest title that must exist in its file.
//! - Packaged evidence paths are output templates containing `<`; they are
//!   checked by schema and naming convention, not by launching the probe.

/// Run the verification matrix gate against the tree.
pub fn Check(Root: &Path) -> Result<(), String> {
	let Matrix =
		Evaluate::Derive(crate::VerificationMatrix::Rows(), Registry::Gaps());

	let mut Errors: Vec<String> = Matrix
		.Findings
		.iter()
		.map(|Finding| {
			format!(
				"{}: row `{}`: {}",
				Finding.Kind.Label(),
				Finding.Row,
				Finding.Detail
			)
		})
		.collect();

	if let Err(Why) = Validate_Matrix(&Matrix) {
		Errors.push(Why);
	}

	for Row in &Matrix.Rows {
		Validate_Row(Root, Row, &mut Errors);
	}

	Validate_Validator_Coverage(&Matrix, &mut Errors);

	Validate_Derivation_Gate_Coverage(&Matrix, &mut Errors);

	Validate_Scenario_Coverage(&Matrix, &mut Errors);

	Validate_Input_Declarations(&Matrix, &mut Errors);

	if Errors.is_empty() { Ok(()) } else { Err(Errors.join("\n")) }
}

fn Validate_Row(Root: &Path, Row: &Row, Errors: &mut Vec<String>) {
	for Gate in Row.Structural_Gates {
		Validate_Gate(Gate, Errors);
	}

	for Test in Row.Unit_Tests {
		Validate_Unit_Test(Root, Test, Errors);
	}

	for Test in Row.Vitest_Tests {
		Validate_Vitest_Test(Root, Test, Errors);
	}

	for Evidence in Row.Evidence {
		Validate_Evidence(Root, Evidence, Errors);
	}

	for Probe in Row.Packaged_Probes {
		Validate_Probe(Root, Row.ID, Probe, Errors);
	}

	for Control in Row.Negative_Controls {
		Validate_Control(Root, Row.ID, Control, Errors);
	}
}

fn Validate_Gate(Gate: &Gate_Reference, Errors: &mut Vec<String>) {
	match Gate.Kind {
		Gate_Kind::Validator => {
			if !crate::Registry::Validators::Fn()
				.iter()
				.any(|Each| Each.Name == Gate.Name)
			{
				Errors.push(format!(
					"validator `{}` referenced by the matrix is not registered",
					Gate.Name
				));
			}
		},

		Gate_Kind::Gate => {
			let Registered = crate::Registry::Derivation::Gates::Fn()
				.iter()
				.any(|Each| Each.Name == Gate.Name)
				|| crate::Gate::Checks::Find(Gate.Name).is_some();

			if !Registered {
				Errors.push(format!(
					"gate `{}` referenced by the matrix is not a named Gate::Fn or Gate::Derivation::Fn row",

					Gate.Name
				));
			}
		},
	}
}

fn Validate_Unit_Test(
	Root: &Path,

	Test: &Test_Reference,

	Errors: &mut Vec<String>,
) {
	match Hosted::Scan::File::Text(&Root.join(Test.Path)) {
		Ok(Text) => {
			if !Text.contains(&format!("fn {}(", Test.Name)) {
				Errors.push(format!(
					"unit test anchor `{}#{}` is not present in the file",
					Test.Path, Test.Name
				));
			}
		},

		Err(_) => {
			Errors.push(format!("unit test file `{}` is missing", Test.Path));
		},
	}
}

fn Validate_Vitest_Test(
	Root: &Path,

	Test: &Test_Reference,

	Errors: &mut Vec<String>,
) {
	match Hosted::Scan::File::Text(&Root.join(Test.Path)) {
		Ok(Text) => {
			if !Text.contains(Test.Name) {
				Errors.push(format!(
					"vitest test anchor `{}#{}` is not present in the file",
					Test.Path, Test.Name
				));
			}
		},

		Err(_) => {
			Errors.push(format!("vitest test file `{}` is missing", Test.Path));
		},
	}
}

fn Validate_Evidence(
	Root: &Path,

	Evidence: &Evidence_Reference,

	Errors: &mut Vec<String>,
) {
	if Evidence.Schema.is_empty() {
		Errors
			.push(format!("evidence `{}` has an empty schema", Evidence.Path));
	}

	if !Evidence.Path.contains('<') && !Root.join(Evidence.Path).exists() {
		Errors
			.push(format!("evidence artifact `{}` is missing", Evidence.Path));
	}
}

use std::path::Path;

use ::VerificationMatrix::{
	Evaluate,
	Model::{
		Control_Kind,
		Evidence_Reference,
		Gate_Kind,
		Gate_Reference,
		Matrix,
		Negative_Control,
		Probe_Reference,
		Row,
		Test_Reference,
		Validate_Matrix,
	},
	Registry,
};

fn Validate_Probe(
	Root: &Path,

	Row_ID: &str,

	Probe: &Probe_Reference,

	Errors: &mut Vec<String>,
) {
	let Definition = ::Scenario::Builtin::Find(Probe.Scenario);

	match &Definition {
		Some(Value) => {
			if Value.Steps.is_empty() {
				Errors.push(format!(
					"probe scenario `{}` on row `{}` has no steps",
					Probe.Scenario, Row_ID
				));
			}
		},

		None => {
			Errors.push(format!(
				"probe scenario `{}` on row `{}` is not a built-in scenario",
				Probe.Scenario, Row_ID
			));
		},
	}

	if Definition.is_some() {
		match ::Scenario::Builtin::Text(Probe.Scenario) {
			Some(Text) => {
				if !Text.contains(Probe.Token) {
					Errors.push(format!(
						"probe scenario `{}` on row `{}` does not contain token `{}`",
						Probe.Scenario, Row_ID, Probe.Token
					));
				}
			},

			None => {
				Errors.push(format!(
					"probe scenario `{}` on row `{}` has no embedded TOML text",
					Probe.Scenario, Row_ID
				));
			},
		}
	}

	for Evidence in Probe.Evidence {
		Validate_Evidence(Root, Evidence, Errors);
	}

	if Probe.Negative_Controls.is_empty() {
		Errors.push(format!(
			"probe `{}` on row `{}` has no negative control",
			Probe.Scenario, Row_ID
		));
	}

	for Control in Probe.Negative_Controls {
		Validate_Control(Root, Row_ID, Control, Errors);
	}
}

fn Validate_Control(
	Root: &Path,

	Row_ID: &str,

	Control: &Negative_Control,

	Errors: &mut Vec<String>,
) {
	match Control.Kind {
		Control_Kind::Scenario => {
			match ::Scenario::Builtin::Find(Control.Reference) {
				Some(Definition) => {
					if !Definition
						.Steps
						.iter()
						.any(|Step| Step.Expect.as_deref() == Some("fail"))
					{
						Errors.push(format!(
							"negative-control scenario `{}` on row `{}` has no Expect=fail step",
							Control.Reference, Row_ID
						));
					}
				},

				None => {
					Errors.push(format!(
						"negative-control scenario `{}` on row `{}` is not a built-in scenario",
						Control.Reference, Row_ID
					));
				},
			}
		},

		Control_Kind::Unit_Test => {
			Validate_Test_Reference(Root, Row_ID, Control, Errors, true);
		},

		Control_Kind::Vitest_Test => {
			Validate_Test_Reference(Root, Row_ID, Control, Errors, false);
		},
	}
}

fn Validate_Test_Reference(
	Root: &Path,

	Row_ID: &str,

	Control: &Negative_Control,

	Errors: &mut Vec<String>,

	Unit: bool,
) {
	let Some((Path, Name)) = Control.Reference.split_once('#') else {
		Errors.push(format!(
			"negative-control anchor `{}` on row `{}` is not `<path>#<name>`",
			Control.Reference, Row_ID
		));

		return;
	};

	let Reference = Test_Reference { Path, Name };

	match Unit {
		true => Validate_Unit_Test(Root, &Reference, Errors),

		false => Validate_Vitest_Test(Root, &Reference, Errors),
	}
}

pub(super) fn Validate_Validator_Coverage(
	Matrix: &Matrix,

	Errors: &mut Vec<String>,
) {
	let Mapped: BBTreeSet<&str> = Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Structural_Gates.iter())
		.filter(|Gate| Gate.Kind == Gate_Kind::Validator)
		.map(|Gate| Gate.Name)
		.collect();

	for Validator in crate::Registry::Validators::Fn() {
		if !Mapped.contains(Validator.Name) {
			Errors.push(format!(
				"registered validator `{}` is not mapped by any verification matrix row",
				Validator.Name
			));
		}
	}
}

pub(super) fn Validate_Derivation_Gate_Coverage(
	Matrix: &Matrix,

	Errors: &mut Vec<String>,
) {
	let Mapped: BBTreeSet<&str> = Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Structural_Gates.iter())
		.filter(|Gate| Gate.Kind == Gate_Kind::Gate)
		.map(|Gate| Gate.Name)
		.collect();

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		if !Mapped.contains(Gate.Name) {
			Errors.push(format!(
				"registered derivation gate `{}` is not mapped by any verification matrix row",

				Gate.Name
			));
		}
	}
}

fn Validate_Scenario_Coverage(Matrix: &Matrix, Errors: &mut Vec<String>) {
	let Probed: BBTreeSet<&str> = Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Packaged_Probes.iter())
		.map(|Probe| Probe.Scenario)
		.collect();

	for ID in ::Scenario::Builtin::Identifiers() {
		if ID == "runner-selftest" || ID == "runner-negative-control" {
			continue;
		}

		if !Probed.contains(ID) {
			Errors.push(format!(
				"built-in scenario `{ID}` is not mapped as a packaged probe"
			));
		}
	}

	if !Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Packaged_Probes.iter())
		.flat_map(|Probe| Probe.Negative_Controls.iter())
		.any(|Control| {
			Control.Kind == Control_Kind::Scenario
				&& Control.Reference == "runner-negative-control"
		}) {
		Errors.push(String::from(
			"the runner-negative-control scenario is not referenced by any probe",
		));
	}
}

fn Validate_Input_Declarations(Matrix: &Matrix, Errors: &mut Vec<String>) {
	let Owners: Vec<&str> =
		::GeneratorRegistry::Owner::Owners::Fn().iter().map(|Each| Each.Name).collect();

	let Validators: Vec<&str> = crate::Registry::Validators::Fn()
		.iter()
		.map(|Each| Each.Name)
		.collect();

	let Derivation_Gates: Vec<&str> = crate::Registry::Derivation::Gates::Fn()
		.iter()
		.map(|Each| Each.Name)
		.collect();

	let mut Selectors: BBTreeSet<&str> = BBTreeSet::new();

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		for Each in Row.Inputs.iter().chain(Row.Outputs.iter()) {
			Selectors.insert(*Each);
		}
	}

	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		for Each in Row.Ledger.Inputs.iter().chain(Row.Ledger.Outputs.iter()) {
			Selectors.insert(*Each);
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		for Each in Row.Ledger.Inputs.iter().chain(Row.Ledger.Outputs.iter()) {
			Selectors.insert(*Each);
		}
	}

	for Validator in crate::Registry::Validators::Fn() {
		if Validator.Inputs.is_empty() {
			Errors.push(format!(
				"validator `{}` declares no inputs",
				Validator.Name
			));
		}

		Validate_Declared_Inputs(
			"validator",
			Validator.Name,
			Validator.Inputs,
			&Owners,
			&Selectors,
			Errors,
		);
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		if Gate.Inputs.is_empty() {
			Errors.push(format!(
				"derivation gate `{}` declares no inputs",
				Gate.Name
			));
		}

		Validate_Declared_Inputs(
			"derivation gate",
			Gate.Name,
			Gate.Inputs,
			&Owners,
			&Selectors,
			Errors,
		);
	}

	let mut Named: BBTreeSet<&str> = BBTreeSet::new();

	for Row in &Matrix.Rows {
		for Gate in Row.Structural_Gates {
			if Gate.Kind == Gate_Kind::Gate
				&& !Validators.contains(&Gate.Name)
				&& !Derivation_Gates.contains(&Gate.Name)
			{
				Named.insert(Gate.Name);
			}
		}
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		if !Row.Gate.is_empty()
			&& !Validators.contains(&Row.Gate)
			&& !Derivation_Gates.contains(&Row.Gate)
		{
			Named.insert(Row.Gate);
		}
	}

	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		let Gate = Row.Ledger.Gate;

		if !Gate.is_empty()
			&& !Validators.contains(&Gate)
			&& !Derivation_Gates.contains(&Gate)
		{
			Named.insert(Gate);
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		let Gate = Row.Ledger.Gate;

		if !Gate.is_empty()
			&& !Validators.contains(&Gate)
			&& !Derivation_Gates.contains(&Gate)
		{
			Named.insert(Gate);
		}
	}

	let mut Declared: BBTreeSet<&str> = BBTreeSet::new();

	for Gate in Registry::Gate_Inputs() {
		if Gate.Name.is_empty() || !Declared.insert(Gate.Name) {
			Errors.push(format!(
				"named gate input declaration `{}` is empty or repeated",
				Gate.Name
			));
		}

		if Gate.Inputs.is_empty() {
			Errors
				.push(format!("named gate `{}` declares no inputs", Gate.Name));
		}

		Validate_Declared_Inputs(
			"named gate",
			Gate.Name,
			Gate.Inputs,
			&Owners,
			&Selectors,
			Errors,
		);
	}

	for Name in &Named {
		if Declared.contains(Name) {
			continue;
		}

		let Inputs = crate::Gate::Checks::Inputs(Name);

		if Inputs.is_empty() {
			Errors
				.push(format!("named gate `{Name}` has no input declaration"));

			continue;
		}

		Validate_Declared_Inputs(
			"named gate",
			Name,
			Inputs,
			&Owners,
			&Selectors,
			Errors,
		);
	}

	for Name in &Declared {
		if !Named.contains(Name) {
			Errors.push(format!(
				"named gate `{Name}` input declaration is not referenced by any matrix row or ledger gate"
			));
		}
	}
}

fn Validate_Declared_Inputs(
	Label: &str,

	Name: &str,

	Inputs: &[Input_Declaration],

	Owners: &[&str],

	Selectors: &BBTreeSet<&str>,

	Errors: &mut Vec<String>,
) {
	for Input in Inputs {
		if Input.Value.trim().is_empty() {
			Errors
				.push(format!("{Label} `{Name}` has an empty declared input"));

			continue;
		}

		match Input.Kind {
			Input_Kind::File => {
				if Input.Value.contains(' ')
					|| Input.Value.contains("::")
					|| Input.Value.contains('#')
				{
					Errors.push(format!(
						"{Label} `{Name}` declared file input `{}` is not a path, directory or glob",

						Input.Value
					));
				}
			},

			Input_Kind::Owner => {
				if !Owners.iter().any(|Each| *Each == Input.Value) {
					Errors.push(format!(
						"{Label} `{Name}` declared owner input `{}` is not a registered owner",
						Input.Value
					));
				}
			},

			Input_Kind::Digest => {
				if !Selectors.contains(Input.Value) {
					Errors.push(format!(
						"{Label} `{Name}` declared digest input `{}` is not a ledger input or output selector",

						Input.Value
					));
				}
			},
		}
	}
}

use bbtree::unsync::BBTreeSet;
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
use ::GeneratorRegistry::Input::Input_Kind::Enum as Input_Kind;
