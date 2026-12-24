//! # Test::TypeScript::Cases::Refuses_A_Symbol_Collision: A patch whose name is already an interface is refused by `Model::Source::Struct::Check`.

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::Enum as Value,
};

#[test]
fn Fn() {
	let Source = "export interface RouteFacts { readonly Key: string; }\n\nexport const Other = 1;\n";

	let Patches = [("RouteFacts".to_string(), Value::Array(Vec::new()))];

	let Error = Run(Source, &Patches)
		.expect_err("an interface is not a value declaration");

	assert!(
		Error.contains("symbol collision"),
		"the refusal names the collision: {Error}"
	);
}
