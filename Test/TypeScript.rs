//! # LibraryMaintain::Test::TypeScript: the TSrc machine and the generation effect
//!
//! ## Contract
//!
//! - `Replaces_Only_The_Generated_Initialiser`: the TSrc machine replaces one
//!   declaration initialiser through OXC and leaves the header and every other
//!   declaration byte-identical.
//! - `Refuses_A_Symbol_Collision`: a patch whose name is already an interface
//!   is refused by `Model::Source::Check`.
//! - `Refuses_A_Schema_Collision`: an array whose object elements disagree on
//!   their key set is refused before rendering.
//! - `Refuses_A_Transition_Out_Of_Order`: `Render` before `Validate` is refused.
//! - `Store_Generation_Machine_Advances_And_Validates_Effect`: the authored
//!   `Generation` rows advance through `Store::Generation::Advance` and the
//!   pure `Effect::Enum` validates a write.
//! - `Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit`: the generic
//!   artifact machine drives a kind through the lifecycle and returns a write
//!   effect.
//! - `MUST` fail loudly on a wrong result; no silent skip (mechanism:
//!   `expect` / `expect_err`).
//!
//! ## Limits
//!
//! - The collision fixtures are in-memory strings; they do not read the
//!   committed ReversePolicy.ts.
//! - The effect test validates the pure value only; the interpreter lives in
//!   the CLI/write stage.
//!
//! Because: the TSrc state machine and the Store generation rows are the
//! generic layer every TypeScript emitter migrates onto.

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

use Syntactic::TypeScript::{Machine, Model::Value};

/// A one-property object row.
fn Row(Key:&str, Text:&str) -> Value {
	Value::Object(vec![(Key.to_string(), Value::String(Text.to_string()))])
}

#[test]
fn Replaces_Only_The_Generated_Initialiser() {
	let Source = "// header\nexport const RouteFacts: ReadonlyArray<{ readonly Key: string }> = [];\n\nexport const Authored = 1;\n";

	let Patches = [("RouteFacts".to_string(), Value::Array(vec![Row("Key", "$a")]))];

	let Output = Machine::Run(Source, &Patches)
		.expect("the section renders through the TSrc machine");

	assert!(Output.contains("// header"), "the header survives");

	assert!(
		Output.contains("\"Key\": \"$a\""),
		"the generated row is rendered: {Output}"
	);

	assert!(
		Output.contains("export const Authored = 1;"),
		"the authored declaration survives"
	);

	assert!(
		!Output.contains("RouteFacts: ReadonlyArray<{ readonly Key: string }> = [];"),
		"the old initialiser is gone"
	);
}

#[test]
fn Refuses_A_Symbol_Collision() {
	let Source = "export interface RouteFacts { readonly Key: string; }\n\nexport const Other = 1;\n";

	let Patches = [("RouteFacts".to_string(), Value::Array(Vec::new()))];

	let Error = Machine::Run(Source, &Patches)
		.expect_err("an interface is not a value declaration");

	assert!(
		Error.contains("symbol collision"),
		"the refusal names the collision: {Error}"
	);
}

#[test]
fn Refuses_A_Schema_Collision() {
	let Source = "export const Rows: readonly unknown[] = [];\n";

	let Patches = [(
		"Rows".to_string(),
		Value::Array(vec![Row("Key", "a"), Row("Other", "b")]),
	)];

	let Error = Machine::Run(Source, &Patches)
		.expect_err("heterogeneous rows refuse");

	assert!(
		Error.contains("changes the object schema"),
		"the refusal names the schema collision: {Error}"
	);
}

#[test]
fn Refuses_A_Transition_Out_Of_Order() {
	let mut Each = Machine::Read("export const A = 1;\n").expect("reads");

	let Error = Each.Render().expect_err("Render before Validate refuses");

	assert!(
		Error.contains("Render is not legal"),
		"the refusal names the state: {Error}"
	);
}

#[test]
fn Round_Trips_Every_Value_Kind() {
	let Source = "export const All = null;\n";

	let Value = Value::Object(vec![
		("Text".to_string(), Value::String("x".to_string())),
		("Count".to_string(), Value::Number(7.0)),
		("Flag".to_string(), Value::Bool(true)),
		("None".to_string(), Value::Null),
		(
			"List".to_string(),
			Value::Array(vec![
				Value::String("a".to_string()),
				Value::Number(1.0),
			]),
		),
	]);

	let Patches = [("All".to_string(), Value)];

	let Output = Machine::Run(Source, &Patches)
		.expect("every value kind round-trips through OXC");

	assert!(
		Output.contains("\"Count\": 7"),
		"the numeric value is rendered: {Output}"
	);
}

#[test]
fn Store_Generation_Machine_Advances_And_Validates_Effect() {
	use LibraryStore::Generation::{Advance, Effect};

	assert_eq!(Advance("Discovered", "Plan").expect("plan"), "Planned");

	assert_eq!(Advance("Compared", "Skip").expect("skip"), "Unchanged");

	let Write = Effect::Enum::Write {
		Path:"Element/Out.ts".to_string(),

		Bytes:b"x".to_vec(),

		Producer:"Test".to_string(),
	};

	assert!(Write.Validate().is_ok());

	assert_eq!(Write.Text(), "Write");

	assert_eq!(Write.Path(), Some("Element/Out.ts"));
}

/// A minimal artifact kind that echoes its model into a comment.
struct Echo;

impl LibraryStore::Generation::Artifact::Kind for Echo {
	type Input = String;

	type Plan = String;

	fn Plan(&self, Input:&String) -> Result<String, String> { Ok(Input.clone()) }

	fn Model(&self, Plan:&String) -> Result<String, String> {
		Ok(format!("model:{Plan}"))
	}

	fn Render(
		&self,
		_Plan:&String,
		Model:&str,
		_Current:&str,
	) -> Result<String, String> {
		Ok(format!("// {Model}\n"))
	}

	fn Verify(&self, _Plan:&String, _Text:&str) -> Result<(), String> { Ok(()) }

	fn Target(&self, Plan:&String) -> String { Plan.clone() }

	fn Producer(&self) -> &'static str { "Echo" }
}

#[test]
fn Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit() {
	use LibraryStore::Generation::{Artifact, Effect};

	let mut Each = Artifact::Machine::New(Echo, "");

	Each.Plan(&"Out.ts".to_string()).expect("plan");

	Each.Model().expect("model");

	Each.Render().expect("render");

	Each.Verify().expect("verify");

	assert!(Each.Changed, "the rendered text differs from the current");

	let Intent = Each.Commit(false).expect("commit");

	match Intent {
		Effect::Enum::Write { Path, .. } => {
			assert_eq!(Path, "Out.ts");
		},

		_ => panic!("a changed non-dry run commits a Write effect"),
	}

	Each.Verify_Write().expect("verified");

	assert_eq!(Each.State, "Verified");
}
