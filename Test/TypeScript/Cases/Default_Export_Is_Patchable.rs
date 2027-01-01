//! # Test::TypeScript::Cases::Default_Export_Is_Patchable: The `export default` declaration named `default` is patched at its OXC span.

#[test]
fn Default_Export_Is_Patchable() {

	let Patches = [(
		"default".to_string(),

		Value::Object(vec![
			("A".to_string(), Value::String("a".to_string())),

			("B".to_string(), Value::String("b".to_string())),
		]),
	)];

	let Output = Run("// header\nexport default 0;\n", &Patches)
		.expect("the default export patches");

	assert!(Output.contains("// header"), "the header survives");

	assert!(
		Output
			.contains("export default {\n\t\"A\": \"a\",\n\t\"B\": \"b\"\n};"),

		"the object is rendered: {Output}"
	);
}

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::ModelValueEnum as Value,
};
