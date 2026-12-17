//! Tests for `Maintain::Gate`.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

use Maintain::Gate;

#[test]
fn Gate_Checks_All_Pass() {
	let Outcomes = Gate::Fn();

	assert!(!Outcomes.is_empty());

	for Each in &Outcomes {
		assert!(Each.Passed, "gate {} failed: {}", Each.Name, Each.Detail);
	}
}
