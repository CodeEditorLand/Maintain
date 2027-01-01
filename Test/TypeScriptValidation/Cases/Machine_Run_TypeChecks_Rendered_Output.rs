//! # Test::TypeScriptValidation::Cases::Machine_Run_TypeChecks_Rendered_Output: `Machine::Entry::Run::Fn` refuses a patch whose rendered initialiser violates its type annotation, not only one that fails to parse.

#[test]
fn Machine_Run_TypeChecks_Rendered_Output() {

	let Error = Run(
		"export const Value: number = 1;\n",

		&[("Value".to_string(), Value::String("not a number".to_string()))],
	)
	.expect_err("the rendered type mismatch is refused");

	assert!(
		Error.contains("TS2322"),

		"Machine::Entry::Run::Fn reports the tsrs diagnostic: {Error}"
	);
}

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::Value::ModelValueEnum as Value,
};
