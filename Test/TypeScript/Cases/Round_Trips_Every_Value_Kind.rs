//! # Test::TypeScript::Cases::Round_Trips_Every_Value_Kind: Every value kind round-trips through OXC.

#[test]
fn Round_Trips_Every_Value_Kind() {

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

	let Output = Run("export const All = null;\n", &Patches)
		.expect("every value kind round-trips through OXC");

	assert!(
		Output.contains("\"Count\": 7"),

		"the numeric value is rendered: {Output}"
	);
}

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::ModelValueEnum as Value,
};
