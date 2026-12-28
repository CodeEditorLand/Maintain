//! # VerificationMatrix::Gate: matrix coverage and reference gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`:
//!   - derives the matrix through `Evaluate::Derive` and fails every
//!     `InvariantWithoutCheck`, `ProbeWithoutNegativeControl` and
//!     `DuplicateRowID` finding;
//!   - fails a structural gate reference that is not a registered
//!     `Validate::Registry::Validators` row or a named `Gate::Fn` /
//!     `Gate::Derivation::Fn` row;
//!   - fails a unit-test or vitest anchor whose file or function/title is
//!     missing;
//!   - fails a packaged probe whose scenario is not a built-in scenario, whose
//!     TOML lacks the declared token, or whose evidence is missing;
//!   - fails a negative-control scenario without an `Expect = "fail"` step or a
//!     missing negative-control test anchor;
//!   - fails when any registered validator is not mapped by a matrix row;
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
pub fn Check(Root:&Path) -> Result<(), String> {

	let Matrix = Evaluate::Derive(Registry::Rows(), Registry::Gaps());

	let mut Errors:Vec<String> = Matrix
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

	for Row in &Matrix.Rows {
		Validate_Row(Root, Row, &mut Errors);
	}

	Validate_Validator_Coverage(&Matrix, &mut Errors);

	Validate_Scenario_Coverage(&Matrix, &mut Errors);

	if Errors.is_empty() { Ok(()) } else { Err(Errors.join("\n")) }
}

fn Validate_Row(Root:&Path, Row:&Row, Errors:&mut Vec<String>) {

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

fn Validate_Gate(Gate:&Gate_Reference, Errors:&mut Vec<String>) {

	match Gate.Kind {
		Gate_Kind::Validator => {
			if !crate::Registry::Validators()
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
			let Needle = format!("\"{}\"", Gate.Name);

			let Named = include_str!("../Gate.rs").contains(&Needle)

				|| include_str!("../Gate/Derivation.rs").contains(&Needle);

			if !Named {
				Errors.push(format!(
					"gate `{}` referenced by the matrix is not a named Gate::Fn or Gate::Derivation::Fn row",

					Gate.Name
				));
			}
		},
	}
}

fn Validate_Unit_Test(
	Root:&Path,

	Test:&Test_Reference,

	Errors:&mut Vec<String>,
) {

	match std::fs::read_to_string(Root.join(Test.Path)) {
		Ok(Text) => {
			let Needle = format!("fn {}(", Test.Name);

			if !Text.contains(&Needle) {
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
	Root:&Path,

	Test:&Test_Reference,

	Errors:&mut Vec<String>,
) {

	match std::fs::read_to_string(Root.join(Test.Path)) {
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
	Root:&Path,

	Evidence:&Evidence_Reference,

	Errors:&mut Vec<String>,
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

use std::{collections::BTreeSet, path::Path};

use super::{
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
	},
	Registry,
};

fn Validate_Probe(
	Root:&Path,

	Row_ID:&str,

	Probe:&Probe_Reference,

	Errors:&mut Vec<String>,
) {

	let Definition = crate::Test::Scenario::Builtin::Find(Probe.Scenario);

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
		match crate::Test::Scenario::Builtin::Text(Probe.Scenario) {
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
	Root:&Path,

	Row_ID:&str,

	Control:&Negative_Control,

	Errors:&mut Vec<String>,
) {

	match Control.Kind {
		Control_Kind::Scenario => {
			match crate::Test::Scenario::Builtin::Find(Control.Reference) {
				Some(Definition) => {
					let Has_Failing_Step = Definition
						.Steps
						.iter()
						.any(|Step| Step.Expect.as_deref() == Some("fail"));

					if !Has_Failing_Step {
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
	Root:&Path,

	Row_ID:&str,

	Control:&Negative_Control,

	Errors:&mut Vec<String>,

	Unit:bool,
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

fn Validate_Validator_Coverage(Matrix:&Matrix, Errors:&mut Vec<String>) {

	let Mapped:BTreeSet<&str> = Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Structural_Gates.iter())
		.filter(|Gate| Gate.Kind == Gate_Kind::Validator)
		.map(|Gate| Gate.Name)
		.collect();

	for Validator in crate::Registry::Validators() {
		if !Mapped.contains(Validator.Name) {
			Errors.push(format!(
				"registered validator `{}` is not mapped by any verification matrix row",

				Validator.Name
			));
		}
	}
}

fn Validate_Scenario_Coverage(Matrix:&Matrix, Errors:&mut Vec<String>) {

	let Probed:BTreeSet<&str> = Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Packaged_Probes.iter())
		.map(|Probe| Probe.Scenario)
		.collect();

	for ID in crate::Test::Scenario::Builtin::Identifiers() {
		if ID == "runner-selftest" || ID == "runner-negative-control" {
			continue;
		}

		if !Probed.contains(ID) {
			Errors.push(format!(
				"built-in scenario `{ID}` is not mapped as a packaged probe"
			));
		}
	}

	let Has_Negative_Control = Matrix
		.Rows
		.iter()
		.flat_map(|Row| Row.Packaged_Probes.iter())
		.flat_map(|Probe| Probe.Negative_Controls.iter())
		.any(|Control| {
			Control.Kind == Control_Kind::Scenario
				&& Control.Reference == "runner-negative-control"
		});

	if !Has_Negative_Control {
		Errors.push(String::from(
			"the runner-negative-control scenario is not referenced by any probe",
		));
	}
}
