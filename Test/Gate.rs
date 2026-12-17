//! # Maintain::Test::Gate
//!
//! ## What this is
//!
//! Tests for `Maintain::Gate`: `Gate_Checks_All_Pass` asserts the gate reports
//! a non-empty outcome list and that every outcome passed.
//!
//! ## What it refuses
//!
//! - Nothing at this level: a failing gate or empty list fails the test.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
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
