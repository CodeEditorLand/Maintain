//! # Test::TypeScriptValidation::Cases::Table_Validate_TypeChecks_Emitted_Text: `Generator::Codegen::Engine::Table::Validate` refuses a type error in emitted text and accepts valid emitted text.

#[test]
fn Table_Validate_TypeChecks_Emitted_Text() {

	let Error = Table::Validate::Fn(
		"InvalidTable",

		"export const Value: number = \"not a number\";\n",
	)
	.expect_err("a type error in emitted text is refused");

	assert!(
		Error.to_string().contains("TS2322"),

		"Table::Validate reports the tsrs diagnostic: {Error}"
	);

	assert_eq!(
		Table::Validate::Fn("ValidTable", "export const Value: number = 1;\n")
			.expect("well-typed emitted text validates"),

		"export const Value: number = 1;\n",

		"valid text is returned unchanged"
	);
}

use ::Generator::Codegen::Engine::Table;
