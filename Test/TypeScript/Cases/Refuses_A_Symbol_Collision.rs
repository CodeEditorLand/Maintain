//! # Test::TypeScript::Cases::Refuses_A_Symbol_Collision: A patch whose name is already an interface is refused by `Model::Source::Check::Fn`.

#[test]
fn Refuses_A_Symbol_Collision() {

	let Patches = [("RouteFacts".to_string(), Value::Array(Vec::new()))];

	let Error = Run("export interface RouteFacts { readonly Key: string; }\n\nexport const Other = 1;\n", &Patches)
		.expect_err("an interface is not a value declaration");

	assert!(
		Error.contains("symbol collision"),

		"the refusal names the collision: {Error}"
	);
}

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::ModelValueEnum as Value,
};
