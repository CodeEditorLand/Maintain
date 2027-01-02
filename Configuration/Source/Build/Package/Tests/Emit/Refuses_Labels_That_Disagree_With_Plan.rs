//! # Build::Package::Tests::Emit::Refuses_Labels_That_Disagree_With_Plan: emit refuses manifest labels that disagree with the resolved plan

/// Emit refuses manifest labels that disagree with the resolved plan.
#[test]
fn Refuses_Labels_That_Disagree_With_Plan() {
	let (Temp, Input_Facts, _Manifest) = Fixture("refuse");

	let Plan =
		crate::Build::Resolution::Plan::Fn::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	let mut Wrong_Variant = Input_Facts.clone();

	Wrong_Variant.Variant = String::from("Wrong");

	assert!(
		Emit::Build_Manifest::Fn(
			&Wrong_Variant,
			&Plan,
			"2026-12-28T18:00:00+02:00"
		)
		.is_err()
	);

	let mut Wrong_Source = Input_Facts.clone();

	Wrong_Source.Source = String::from("Rest");

	assert!(
		Emit::Build_Manifest::Fn(&Wrong_Source, &Plan, "2026-12-28T18:00:00+02:00")
			.is_err()
	);

	let mut Wrong_Target = Input_Facts.clone();

	Wrong_Target.Target = String::from("release");

	assert!(
		Emit::Build_Manifest::Fn(&Wrong_Target, &Plan, "2026-12-28T18:00:00+02:00")
			.is_err()
	);

	let mut Wrong_Flavor = Input_Facts;

	Wrong_Flavor.Flavor = String::from("Reactor");

	assert!(
		Emit::Build_Manifest::Fn(&Wrong_Flavor, &Plan, "2026-12-28T18:00:00+02:00")
			.is_err()
	);

	let _ = Temp;
}

use crate::Build::Package::Emit;
use crate::Build::Package::Tests::Support::Scratch::Root::Fn as Root;
use crate::Build::Package::Tests::Support::Source::Fixture::Fn as Fixture;
