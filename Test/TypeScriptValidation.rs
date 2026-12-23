//! # LibraryMaintain::Test::TypeScriptValidation: the tsrs type-check gate
//!
//! ## Contract
//!
//! - `Validate_Gate_Accepts_Valid_And_Refuses_Type_Error`: `Validate::Gate`
//!   accepts a well-typed script and refuses a type error with the structured
//!   `TS` diagnostic code, label and position.
//! - `Machine_Run_TypeChecks_Rendered_Output`: `Machine::Run` refuses a patch
//!   whose rendered initialiser violates its type annotation, not only one that
//!   fails to parse.
//! - `Machine_Module_TypeChecks_Rendered_Module`: `Machine::Module` refuses a
//!   typed declaration whose value does not satisfy its annotation.
//! - `Table_Validate_TypeChecks_Emitted_Text`: `Codegen::Table::Validate`
//!   refuses a type error in emitted text and accepts valid emitted text.
//! - `Artifact_Verify_Uses_Tsrs_Gate`: the Store `Artifact::Machine` Verify
//!   state fails a TypeScript artifact through the same tsrs gate.
//! - `MUST` fail loudly on a wrong result; no silent skip (mechanism: `expect`
//!   / `expect_err`).
//!
//! ## Limits
//!
//! - Fixtures are in-memory strings; the tests do not read or write generated
//!   files.
//! - The valid and invalid fixtures cover a type mismatch (`TS2322`) and an
//!   unknown-name error (`TS2304`); they do not enumerate every diagnostic.
//!
//! Because: generated TypeScript must be type-checked by tsrs at the same gate
//! that writes it, so a type error fails generation instead of reaching a
//! parser-only pass.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use LibraryMaintain::Codegen::Table;
use Syntactic::TypeScript::{
	Machine,
	Model::{Kind, Module, Patch, Section, Value},
	Validate,
};

#[test]
fn Validate_Gate_Accepts_Valid_And_Refuses_Type_Error() {
	let At = Path::new("Element/Generated/TypeScriptValidation.ts");

	Validate::Gate("Valid", "export const Value: number = 1;\n", At)
		.expect("a well-typed script passes the gate");

	let Error = Validate::Gate(
		"Invalid",
		"export const Value: number = \"not a number\";\n",
		At,
	)
	.expect_err("a type mismatch is refused");

	assert!(
		Error.contains("Invalid: tsrs type-check failed"),
		"the refusal names the label: {Error}"
	);

	assert!(
		Error.contains("TS2322"),
		"the refusal carries the structured tsrs code: {Error}"
	);

	assert!(
		Error.contains(":1:"),
		"the refusal carries the one-based position: {Error}"
	);

	let Missing =
		Validate::Gate("Missing", "export const Value: Missing = 1;\n", At)
			.expect_err("an unknown type name is refused");

	assert!(
		Missing.contains("TS2304"),
		"the refusal carries the unknown-name diagnostic: {Missing}"
	);
}

#[test]
fn Machine_Run_TypeChecks_Rendered_Output() {
	let Error = Machine::Run(
		"export const Value: number = 1;\n",
		&[("Value".to_string(), Value::String("not a number".to_string()))],
	)
	.expect_err("the rendered type mismatch is refused");

	assert!(
		Error.contains("TS2322"),
		"Machine::Run reports the tsrs diagnostic: {Error}"
	);
}

#[test]
fn Machine_Module_TypeChecks_Rendered_Module() {
	let Bad = Module {
		Sections:vec![Section::Declaration(Patch {
			Name:"Bad".to_string(),

			Value:Value::String("not a number".to_string()),

			Kind:Kind::Const,

			Export:true,

			Doc:None,

			Type:Some("number".to_string()),

			Members:Vec::new(),
		})],
	};

	let Error = Machine::Module(&Bad)
		.expect_err("the rendered module type mismatch is refused");

	assert!(
		Error.contains("TS2322"),
		"Machine::Module reports the tsrs diagnostic: {Error}"
	);

	let Good = Module {
		Sections:vec![Section::Declaration(Patch {
			Name:"Good".to_string(),

			Value:Value::Number(1.0),

			Kind:Kind::Const,

			Export:true,

			Doc:None,

			Type:Some("number".to_string()),

			Members:Vec::new(),
		})],
	};

	Machine::Module(&Good).expect("a well-typed module renders");
}

#[test]
fn Table_Validate_TypeChecks_Emitted_Text() {
	let Error = Table::Validate(
		"InvalidTable",
		"export const Value: number = \"not a number\";\n",
	)
	.expect_err("a type error in emitted text is refused");

	assert!(
		Error.to_string().contains("TS2322"),
		"Table::Validate reports the tsrs diagnostic: {Error}"
	);

	let Valid =
		Table::Validate("ValidTable", "export const Value: number = 1;\n")
			.expect("well-typed emitted text validates");

	assert_eq!(
		Valid, "export const Value: number = 1;\n",
		"valid text is returned unchanged"
	);
}

/// A minimal artifact kind whose Verify state runs the shared tsrs gate.
struct Checked;

impl Store::Generation::Artifact::Kind for Checked {
	type Input = (String, String);

	type Plan = (String, String);

	fn Plan(&self, Input:&Self::Input) -> Result<Self::Plan, String> {
		Ok(Input.clone())
	}

	fn Model(&self, Plan:&Self::Plan) -> Result<String, String> {
		Ok(Plan.1.clone())
	}

	fn Render(
		&self,
		_Plan:&Self::Plan,
		Model:&str,
		_Current:&str,
	) -> Result<String, String> {
		Ok(Model.to_string())
	}

	fn Verify(&self, Plan:&Self::Plan, Text:&str) -> Result<(), String> {
		Validate::Gate("Artifact", Text, Path::new(&Plan.0))
	}

	fn Target(&self, Plan:&Self::Plan) -> String { Plan.0.clone() }

	fn Producer(&self) -> &'static str { "Checked" }
}

#[test]
fn Artifact_Verify_Uses_Tsrs_Gate() {
	use Store::Generation::Artifact;

	let At = "Element/Generated/ArtifactCheck.ts".to_string();

	let mut Valid = Artifact::Machine::New(Checked, "");

	Valid
		.Plan(&(At.clone(), "export const Value: number = 1;\n".to_string()))
		.expect("plan");

	Valid.Model().expect("model");

	Valid.Render().expect("render");

	Valid.Verify().expect("well-typed artifact verifies");

	let mut Invalid = Artifact::Machine::New(Checked, "");

	Invalid
		.Plan(&(
			At,
			"export const Value: number = \"not a number\";\n".to_string(),
		))
		.expect("plan");

	Invalid.Model().expect("model");

	Invalid.Render().expect("render");

	let Error = Invalid
		.Verify()
		.expect_err("the artifact Verify state refuses a tsrs error");

	assert!(
		Error.contains("TS2322"),
		"the artifact gate reports the tsrs diagnostic: {Error}"
	);
}
