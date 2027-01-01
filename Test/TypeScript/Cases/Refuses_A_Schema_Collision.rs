//! # Test::TypeScript::Cases::Refuses_A_Schema_Collision: An array whose object elements disagree on their key set is refused before rendering.

#[test]
fn Refuses_A_Schema_Collision() {

	let Patches = [(
		"Rows".to_string(),

		Value::Array(vec![Row("Key", "a"), Row("Other", "b")]),
	)];

	let Error = Run("export const Rows: readonly unknown[] = [];\n", &Patches)
		.expect_err("heterogeneous rows refuse");

	assert!(
		Error.contains("changes the object schema"),

		"the refusal names the schema collision: {Error}"
	);
}

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::ModelValueEnum as Value,
};

use crate::Support::Row::Fn as Row;
