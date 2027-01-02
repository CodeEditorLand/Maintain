//! # Format::Kind::Tests: negative controls for the pass declaration invariants

use super::{
	FormatKindEnum,
	Pass::{Pairing, Row},
	Validate,
};

fn Declared() -> Vec<Row> { super::Pass::Rows.to_vec() }

#[test]
fn Pass_Validate_Accepts_Authored_Declaration() {
	assert!(
		Validate::Fn(super::Pass::Rows).is_ok(),
		"the authored pass declaration validates"
	);
}

#[test]
fn Pass_Validate_Refuses_Duplicate_Pass() {
	let mut Changed = Declared();

	Changed.push(Changed[0]);

	assert!(
		Validate::Fn(&Changed).is_err(),
		"a pass declared twice is refused"
	);
}

#[test]
fn Pass_Validate_Refuses_Repeated_Show_Order() {
	let mut Changed = Declared();

	let Rank = Changed[1].Show_Order;

	Changed[0].Show_Order = Rank;

	assert!(
		Validate::Fn(&Changed).is_err(),
		"a repeated show order is refused"
	);
}

#[test]
fn Pass_Validate_Refuses_Show_Order_Outside_The_Row_Count() {
	let mut Changed = Declared();

	let Rank = Changed.len() as u8;

	Changed[0].Show_Order = Rank;

	assert!(
		Validate::Fn(&Changed).is_err(),
		"a show order outside the row count is refused"
	);
}

#[test]
fn Pass_Validate_Refuses_Empty_Name() {
	let mut Changed = Declared();

	Changed[0].Name = "";

	assert!(
		Validate::Fn(&Changed).is_err(),
		"an empty pass name is refused"
	);
}

#[test]
fn Pass_Validate_Refuses_Native_Phase_Without_A_Rule() {
	let mut Changed = Declared();

	Changed[0].Native_Phase = 1;

	assert!(
		Validate::Fn(&Changed).is_err(),
		"a native phase without a native rule is refused"
	);
}

#[test]
fn Pass_Validate_Refuses_Row_Without_Dispatch() {
	let mut Changed = Declared();

	for Row in Changed.iter_mut() {
		if Row.Kind == FormatKindEnum::Python {
			Row.External = None;
		}
	}

	assert!(
		Validate::Fn(&Changed).is_err(),
		"a pass with no rule, program or walk pairing is refused"
	);
}

#[test]
fn Pass_Validate_Refuses_Empty_Beside_Extensions() {
	let mut Changed = Declared();

	for Row in Changed.iter_mut() {
		if Row.Kind == FormatKindEnum::Markdown {
			Row.Pairing = Pairing::Beside(&[]);
		}
	}

	assert!(
		Validate::Fn(&Changed).is_err(),
		"a beside pairing with no extension is refused"
	);
}
