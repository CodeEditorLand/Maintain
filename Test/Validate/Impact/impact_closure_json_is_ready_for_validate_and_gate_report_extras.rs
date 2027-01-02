//! # Test::Validate::Impact::impact_closure_json_is_ready_for_validate_and_gate_report_extras: Impact closure JSON is ready for validate and gate report extras.

/// Impact closure JSON is ready for validate and gate report extras.
#[test]
fn impact_closure_json_is_ready_for_validate_and_gate_report_extras() {
	let Request = Select::Request {
		Affected: vec![String::from(
			"Element/Maintain/Configuration/Source/Validate/Check/Boundary_Tokens.rs",
		)],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("plan");

	let Closure =
		LibraryMaintain::Validate::Impact::Closure_From_Plan(&Root(), &Plan)
			.expect("impact closure from plan");

	assert_eq!(Closure["schema"], "Land.ImpactClosure/1");

	assert!(Closure["fact_families"].is_array(), "{Closure}");

	assert!(Closure["reasons"].is_array(), "{Closure}");

	let Full = LibraryMaintain::Validate::Impact::Closure_JSON(
		&Root(),
		&Select::Request::default(),
	)
	.expect("full impact closure");

	assert_eq!(Full["schema"], "Land.ImpactClosure/1");

	assert!(Full["fact_families"].is_array(), "{Full}");

	assert!(Full["reasons"].is_array(), "{Full}");
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
