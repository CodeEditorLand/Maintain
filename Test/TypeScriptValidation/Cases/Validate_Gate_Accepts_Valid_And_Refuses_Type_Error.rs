//! # Test::TypeScriptValidation::Cases::Validate_Gate_Accepts_Valid_And_Refuses_Type_Error: `Validate::Gate::Fn` accepts a well-typed script and refuses a type error with the structured `TS` diagnostic code, label and position.

#[test]
fn Validate_Gate_Accepts_Valid_And_Refuses_Type_Error() {

	let At = Path::new("Element/Generated/TypeScriptValidation.ts");

	Gate("Valid", "export const Value: number = 1;\n", At)
		.expect("a well-typed script passes the gate");

	let Error =
		Gate("Invalid", "export const Value: number = \"not a number\";\n", At)
			.expect_err("a type mismatch is refused");

	assert!(
		Error.contains("Invalid: tsrs type-check failed"),

		"the refusal names the label: {Error}"
	);

	assert!(
		Error.contains("TS2322"),

		"the refusal carries the structured tsrs code: {Error}"
	);

	assert!(
		Error.contains(":1:"),

		"the refusal carries the one-based position: {Error}"
	);

	let Missing = Gate("Missing", "export const Value: Missing = 1;\n", At)
		.expect_err("an unknown type name is refused");

	assert!(
		Missing.contains("TS2304"),

		"the refusal carries the unknown-name diagnostic: {Missing}"
	);
}

use std::path::Path;

use Syntactic::TypeScript::Validate::Gate::Fn as Gate;
