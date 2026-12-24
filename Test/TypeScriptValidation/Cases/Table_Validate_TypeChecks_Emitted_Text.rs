//! # Test::TypeScriptValidation::Cases::Table_Validate_TypeChecks_Emitted_Text: `Codegen::Engine::Table::Validate` refuses a type error in emitted text and accepts valid emitted text.

use LibraryMaintain::Codegen::Engine::Table;

#[test]
fn Fn() {
	let Error = Table::Validate::Fn(
		"InvalidTable",
		"export const Value: number = \"not a number\";\n",
	)
	.expect_err("a type error in emitted text is refused");

	assert!(
		Error.to_string().contains("TS2322"),
		"Table::Validate reports the tsrs diagnostic: {Error}"
	);

	let Valid =
		Table::Validate::Fn("ValidTable", "export const Value: number = 1;\n")
			.expect("well-typed emitted text validates");

	assert_eq!(
		Valid, "export const Value: number = 1;\n",
		"valid text is returned unchanged"
	);
}
