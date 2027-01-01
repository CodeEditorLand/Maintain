//! # Test::TypeScript::Cases::Replaces_Only_The_Generated_Initialiser: The TypeScript machine replaces one declaration initialiser through OXC and leaves the header and every other declaration byte-identical.

#[test]
fn Replaces_Only_The_Generated_Initialiser() {

	let Patches =
		[("RouteFacts".to_string(), Value::Array(vec![Row("Key", "$a")]))];

	let Output = Run("// header\nexport const RouteFacts: ReadonlyArray<{ readonly Key: string }> = [];\n\nexport const Authored = 1;\n", &Patches)
		.expect("the section renders through the TypeScript machine");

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
		!Output.contains(
			"RouteFacts: ReadonlyArray<{ readonly Key: string }> = [];"
		),

		"the old initialiser is gone"
	);
}

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::ModelValueEnum as Value,
};

use crate::Support::Row::Fn as Row;
