//! # Test::TypeScript::Cases::Refuses_A_Transition_Out_Of_Order: `Render` before `Validate` is refused.

#[test]
fn Refuses_A_Transition_Out_Of_Order() {

	let mut Each = TypeScriptMachine::Read("export const A = 1;\n").expect("reads");

	let Error = Each.Render().expect_err("Render before Validate refuses");

	assert!(
		Error.contains("Render is not legal"),

		"the refusal names the state: {Error}"
	);
}

use Syntactic::TypeScript::Machine::TypeScriptMachine;
